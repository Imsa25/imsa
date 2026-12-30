"""Contrôle local des deux listes et du contenu de chaque paquet Aidoku."""
import json
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).resolve().parent
ids = set()
domains = set()
for filename in ("index.min.json", "tests.min.json"):
    data = json.loads((root / filename).read_text())
    for source in data["sources"]:
        name = source["id"]
        assert name not in ids, name
        ids.add(name)
        host = source["baseURL"].rstrip("/").lower()
        assert host not in domains, host
        domains.add(host)
        with ZipFile(root / source["downloadURL"]) as archive:
            assert archive.testzip() is None, name
            assert archive.read("Payload/main.wasm").startswith(b"\0asm\1\0\0\0"), name
            assert archive.read("Payload/icon.png") == (root / source["iconURL"]).read_bytes(), name
            info = json.loads(archive.read("Payload/source.json"))["info"]
            assert info["url"] == source["baseURL"], name
            for key in ("id", "name", "languages", "version", "contentRating", "minAppVersion"):
                assert info[key] == source[key], (name, key)
    print(data["name"], len(data["sources"]))
