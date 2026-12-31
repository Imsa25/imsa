"""Contrôle léger du premier catalogue public de chaque source IMSA."""
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from pathlib import Path
import json
import time
from urllib.request import Request, urlopen
from urllib.error import HTTPError, URLError

ROOT = Path(__file__).parent
# Les marqueurs HTML sont propres à chaque catalogue. Un HTTP 200 ne suffit pas.
ROUTES = {
    "animesama": ("/catalogue?type%5B%5D=Scans&page=1", "as-carte-lien"),
    "aniverse": ("/api/manga?page=1", "@items"),
    "astralmanga": ("/api/mangas?page=1&pageSize=12", "@mangas"),
    "banchanscan": ("/api/home-data", "@webtoons"),
    "blossomscans": ("/api/series?page=1&limit=36&sort=recent&search=", "@data"),
    "chaostrad": ("/comics", "series-row"),
    "dassouscan": ("/catalogue?q=&page=1", "ap-rel__title"),
    "furyosquad": ("/mangas", "fs-card-body"),
    "lelmanga": ("/manga/?page=1&order=popular", "bsx"),
    "lelscanvf": ("/manga?page=1&title=", "card-real"),
    "mangascantrad": ("/?s=&post_type=wp-manga&m_orderby=latest", "post-title"),
    "mangakawaii": ("/mangas?page=1", "mk-card"),
    "manganova": ("/catalogue", "catalogue_item"),
    "mangaskai": ("/wp/oeuvres", "@s"),
    "nebulascans": ("/catalogue", "/serie?slug="),
    "pantheonscan": ("/?s=&post_type=wp-manga&m_orderby=latest", "post-title"),
    "poseidonscans": ("/series?page=1&search=", "/serie/"),
    "scanvf": ("/manga-list?page=1", "media-heading"),
    "yureiscan": ("/manga_list", "manga-card"),
}


def check(source):
    route = ROUTES.get(source["id"].split(".")[-1])
    if not route:
        return "Non configuré"
    path, marker = route
    request = Request(source["baseURL"].rstrip("/") + path,
                      headers={"User-Agent": "IMSA/3 (+https://github.com/Imsa25/imsa)"})
    for attempt in range(2):
        try:
            with urlopen(request, timeout=14) as response:
                body = response.read(8 * 1024 * 1024)
            if marker.startswith("@"):
                payload = json.loads(body)
                entries = payload.get(marker[1:]) if isinstance(payload, dict) else None
                if isinstance(entries, list) and entries:
                    return "Accessible"
            elif marker.encode() in body:
                return "Accessible"
            return "Format à vérifier"
        except HTTPError as exc:
            if exc.code in (401, 403, 429, 451):
                return f"Accès limité ({exc.code})"
            if attempt or exc.code < 500:
                return f"Erreur HTTP {exc.code}"
        except (ValueError, UnicodeError):
            return "Format à vérifier"
        except (URLError, OSError, TimeoutError):
            if attempt:
                return "Sans réponse"
        time.sleep(2)


def main():
    sources = json.loads((ROOT / "index.min.json").read_text())["sources"]
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(check, sources))
    now = datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    ok = results.count("Accessible")
    rows = [f"| {s['name']} | v{s['version']} | {state} |"
            for s, state in zip(sources, results)]
    page = ["# IMSA · État des catalogues", "",
            f"**{ok} sur {len(sources)} accessibles** · {now}", "",
            "Ce contrôle vérifie la première page du catalogue depuis le serveur de suivi. "
            "Un accès limité peut fonctionner sur iPhone. Les images et les chapitres ne sont pas testés ici.", "",
            "| Source | Version | Catalogue |", "| --- | --- | --- |", *rows, "",
            "[Historique des contrôles](https://github.com/Imsa25/imsa/commits/main/ETAT.md) · "
            "[Mises à jour](CHANGELOG.md)", ""]
    (ROOT / "ETAT.md").write_text("\n".join(page))
    print("\n".join(rows))


if __name__ == "__main__":
    main()
