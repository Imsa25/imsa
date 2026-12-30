use aidoku::{
    AidokuError, Chapter, FilterValue, ImageRequestProvider, Manga, MangaPageResult, Page,
    PageContent, PageContext, Result, Source,
    alloc::{String, Vec},
    helpers::uri::encode_uri_component,
    imports::{
        html::{Document, Element},
        net::Request,
    },
    prelude::*,
};
use serde_json::Value;

struct Reader;
fn missing() -> AidokuError {
    AidokuError::Message("Contenu indisponible sur ce site".into())
}
fn fetch(url: &str) -> Result<Request> {
    if !url.starts_with(&format!("{SITE}/")) {
        return Err(missing());
    }
    Ok(Request::get(url)?
        .header("Referer", &format!("{SITE}/"))
        .header("Accept-Language", "fr-FR"))
}
fn html(url: &str) -> Result<Document> {
    Ok(fetch(url)?.html()?)
}
fn img(el: Element) -> Option<String> {
    el.attr("abs:data-src")
        .filter(|s| !s.is_empty())
        .or_else(|| el.attr("abs:src"))
}
fn chapter(key: String, title: String) -> Chapter {
    let number = title
        .split_whitespace()
        .find_map(|s| s.replace(',', ".").parse::<f32>().ok());
    Chapter {
        url: Some(key.clone()),
        key,
        title: Some(title),
        chapter_number: number,
        ..Default::default()
    }
}
fn links(d: &Document, selector: &str) -> Result<Vec<Chapter>> {
    Ok(d.select(selector)
        .ok_or_else(missing)?
        .filter_map(|a| {
            let title = a
                .select_first(".chapter-number,[data-ch-num]")
                .and_then(|e| e.text())
                .or_else(|| a.text())?;
            Some(chapter(a.attr("abs:href")?, title))
        })
        .collect())
}
// Next.js embeds JSON arrays in escaped script strings. Only read data, never evaluate scripts.
fn arrays(s: &str, field: &str) -> Vec<Vec<Value>> {
    let s = s.replace(r#"\""#, "\"").replace(r#"\/"#, "/");
    s.split(&format!("\"{field}\":"))
        .skip(1)
        .filter_map(|v| {
            if !v.starts_with('[') {
                return None;
            }
            serde_json::Deserializer::from_str(v)
                .into_iter::<Vec<Value>>()
                .next()?
                .ok()
        })
        .collect()
}
fn astral(query: &str, page: i32) -> Result<MangaPageResult> {
    let mut url = format!("{SITE}/api/mangas?page={page}&pageSize=12");
    if !query.is_empty() {
        url.push_str(&format!("&query={query}"))
    }
    let data: Value = fetch(&url)?.json_owned()?;
    let entries = data["mangas"]
        .as_array()
        .ok_or_else(missing)?
        .iter()
        .filter_map(|v| {
            let key = format!("{SITE}/manga/{}", v["urlId"].as_str()?);
            Some(Manga {
                url: Some(key.clone()),
                key,
                title: v["title"].as_str()?.into(),
                description: v["description"].as_str().map(Into::into),
                cover: v["cover"]["image"]["link"].as_str().map(|x| {
                    format!(
                        "https://cdn.astral-manga.fr/{}",
                        x.trim_start_matches("s3:").replace(' ', "%20")
                    )
                }),
                ..Default::default()
            })
        })
        .collect();
    Ok(MangaPageResult {
        entries,
        has_next_page: data["total"].as_i64().unwrap_or(0) > i64::from(page) * 12,
    })
}
fn anime_chapters(title: &str) -> Result<Vec<Chapter>> {
    let name = encode_uri_component(title.trim());
    let data: Value = fetch(&format!(
        "{SITE}/s2/scans/get_nb_chap_et_img.php?oeuvre={name}"
    ))?
    .json_owned()?;
    let mut rows: Vec<_> = data
        .as_object()
        .ok_or_else(missing)?
        .iter()
        .filter_map(|(id, n)| {
            let i = id.parse::<u32>().ok()?;
            n.as_u64().filter(|n| *n > 0 && *n <= 2000)?;
            Some((
                i,
                Chapter {
                    key: format!("{name}/{i}"),
                    chapter_number: Some(i as f32),

                    ..Default::default()
                },
            ))
        })
        .collect();
    rows.sort_by_key(|r| core::cmp::Reverse(r.0));
    Ok(rows.into_iter().map(|r| r.1).collect())
}
impl Source for Reader {
    fn new() -> Self {
        Self
    }
    fn get_search_manga_list(
        &self,
        query: Option<String>,
        page: i32,
        _: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        let q = query.unwrap_or_default().trim().to_lowercase();
        let enc = encode_uri_component(&q);
        let (path, selector, title, next) = match KIND {
            "astralmanga" => return astral(&enc, page),
            "animesama" => (
                format!(
                    "/catalogue?type%5B%5D=Scans&page={page}{}",
                    if q.is_empty() {
                        String::new()
                    } else {
                        format!("&search={enc}")
                    }
                ),
                "#list_catalog a.as-carte-lien",
                ".as-carte-titre",
                "#list_pagination .pagi-actuelle + a",
            ),
            "yureiscan" => ("/manga_list".into(), "a.manga-card", "h2", ""),
            "mangakawaii" => (
                if q.is_empty() {
                    format!("/mangas?page={page}")
                } else {
                    format!("/recherche?q={enc}&page={page}")
                },
                "a.mk-card[href*='/manga/']",
                "p.mk-display",
                "nav[aria-label=Pagination] a[rel=next]",
            ),
            "crunchyscan" => (
                format!("/catalogue?q={enc}&page={page}"),
                "a[data-card-slug]",
                "h3",
                "a[rel=next]",
            ),
            _ => return Err(missing()),
        };
        let d = html(&format!("{SITE}{path}"))?;
        let entries: Vec<_> = d
            .select(selector)
            .ok_or_else(missing)?
            .filter_map(|a| {
                let key = a.attr("abs:href")?;
                let title = a
                    .select_first(title)
                    .and_then(|e| e.text())
                    .or_else(|| a.select_first("img")?.attr("alt"))?;
                if KIND == "yureiscan" && !title.to_lowercase().contains(&q) {
                    return None;
                }
                Some(Manga {
                    url: Some(key.clone()),
                    key,
                    title,
                    cover: a.select_first("img").and_then(img),
                    ..Default::default()
                })
            })
            .collect();
        if q.is_empty() && entries.is_empty() && page == 1 {
            return Err(missing());
        }
        Ok(MangaPageResult {
            entries,
            has_next_page: !next.is_empty()
                && (d.select_first(next).is_some()
                    || d.select_first(format!("a[href*='page={}']", page + 1))
                        .is_some()),
        })
    }
    fn get_manga_update(&self, mut manga: Manga, details: bool, chapters: bool) -> Result<Manga> {
        let d = html(&manga.key)?;
        if details {
            if let Some(t) = d.select_first("h1").and_then(|e| e.text()) {
                manga.title = t
            }
            manga.description = d
                .select_first(".synopsis-section p,#synopsisText,[x-ref=desc]")
                .and_then(|e| e.text())
                .or(manga.description);
            manga.tags = d
                .select(".genre-tag,.genre-pill,a[href*=genres]")
                .map(|els| els.filter_map(|e| e.text()).collect());
        }
        if chapters {
            let list = match KIND {
                "yureiscan" => links(&d, "a.chapter-card")?,
                "crunchyscan" => links(&d, "a[data-chapter-slug]")?,
                "animesama" => anime_chapters(
                    &d.select_first("#titreOeuvre")
                        .and_then(|e| e.own_text())
                        .ok_or_else(missing)?,
                )?,
                "astralmanga" => {
                    let mut rows = arrays(
                        &d.select_first("html")
                            .and_then(|e| e.html())
                            .ok_or_else(missing)?,
                        "chapters",
                    )
                    .into_iter()
                    .find(|a| a.first().is_some_and(|x| x["orderId"].is_number()))
                    .ok_or_else(missing)?;
                    rows.sort_by(|a, b| {
                        b["orderId"]
                            .as_f64()
                            .partial_cmp(&a["orderId"].as_f64())
                            .unwrap_or(core::cmp::Ordering::Equal)
                    });
                    rows.iter()
                        .filter_map(|x| {
                            Some(chapter(
                                format!("{}/chapter/{}", manga.key, x["id"].as_str()?),
                                format!("Chapitre {}", x["orderId"]),
                            ))
                        })
                        .collect()
                }
                "mangakawaii" => {
                    let mut rows = links(&d, ".ch-row a.ch-num")?;
                    let endpoint = d
                        .select_first("[data-url*=chapitres]")
                        .and_then(|e| e.attr("abs:data-url"))
                        .unwrap_or_else(|| format!("{}/chapitres", manga.key));
                    for p in (if rows.is_empty() { 1 } else { 2 })..=100 {
                        let more = html(&format!("{endpoint}?page={p}"))?;
                        let batch = links(&more, ".ch-row a.ch-num")?;
                        if batch.is_empty()
                            || rows.last().map(|c| &c.key) == batch.last().map(|c| &c.key)
                        {
                            break;
                        }
                        let last = batch.len() < 50;
                        rows.extend(batch);
                        if last {
                            break;
                        }
                    }
                    rows
                }
                _ => return Err(missing()),
            };
            if list.is_empty() {
                return Err(missing());
            }
            manga.chapters = Some(list);
        }
        Ok(manga)
    }
    fn get_page_list(&self, _: Manga, c: Chapter) -> Result<Vec<Page>> {
        let urls: Vec<String> = match KIND {
            "crunchyscan" => {
                let base = c.key.rsplit_once('/').ok_or_else(missing)?.0;
                let first = html(&format!("{base}/1"))?;
                let history = first
                    .select_first("script#reader-history")
                    .and_then(|e| e.data())
                    .ok_or_else(missing)?;
                let data: Value = serde_json::from_str(&history).map_err(|_| missing())?;
                let n = data["pages"]
                    .as_u64()
                    .filter(|n| *n <= 2000)
                    .ok_or_else(missing)?;
                (1..=n).map(|i| format!("{base}/{i}#imsa-page")).collect()
            }

            "animesama" => (1..={
                let (name, id) = c.key.rsplit_once('/').ok_or_else(missing)?;
                let data: Value = fetch(&format!(
                    "{SITE}/s2/scans/get_nb_chap_et_img.php?oeuvre={name}"
                ))?
                .json_owned()?;
                data[id]
                    .as_u64()
                    .filter(|n| *n <= 2000)
                    .ok_or_else(missing)?
            })
                .map(|i| format!("{SITE}/s2/scans/{}/{i}.jpg", c.key))
                .collect(),
            "astralmanga" => {
                let mut rows = arrays(&fetch(&c.key)?.string()?, "images")
                    .into_iter()
                    .find(|a| {
                        a.first()
                            .and_then(|v| v["link"].as_str())
                            .is_some_and(|v| v.starts_with("https://"))
                    })
                    .ok_or_else(missing)?;
                rows.sort_by_key(|x| x["orderId"].as_i64());
                rows.iter()
                    .filter_map(|x| x["link"].as_str().map(Into::into))
                    .collect()
            }
            "yureiscan" => html(&c.key)?
                .select("#pagesContainer img.page-image")
                .ok_or_else(missing)?
                .filter_map(img)
                .collect(),
            "mangakawaii" => {
                let d = html(&c.key)?;
                let state = d
                    .select_first("[x-data*=imgs]")
                    .and_then(|e| e.attr("x-data"))
                    .unwrap_or_default();
                let state = state
                    .replace(r"\\", r"\")
                    .replace(r"\u0022", "\"")
                    .replace(r"\u0026", "&")
                    .replace(r"\/", "/");
                let mut urls = Vec::new();
                if let Some((_, tail)) = state.split_once("imgs")
                    && let Some((_, tail)) = tail.split_once('[')
                    && let Some((data, _)) = tail.split_once(']')
                    && let Ok(items) = serde_json::from_str::<Vec<String>>(&format!("[{data}]"))
                {
                    for item in items {
                        if item.starts_with("https://")
                            && !item.contains("__mk_trap__")
                            && !urls.contains(&item)
                        {
                            urls.push(item)
                        }
                    }
                }
                if urls.is_empty() {
                    urls = d
                        .select("img[id^=pg-]")
                        .ok_or_else(missing)?
                        .filter_map(img)
                        .collect()
                }
                urls
            }
            _ => return Err(missing()),
        };
        if urls.is_empty() {
            return Err(missing());
        }
        Ok(urls
            .into_iter()
            .map(|u| Page {
                content: PageContent::url(u),
                ..Default::default()
            })
            .collect())
    }
}
impl ImageRequestProvider for Reader {
    fn get_image_request(&self, url: String, _: Option<PageContext>) -> Result<Request> {
        if KIND == "crunchyscan"
            && let Some(reader) = url.strip_suffix("#imsa-page")
        {
            let src = html(reader)?
                .select_first("img[data-page-img]")
                .and_then(img)
                .ok_or_else(missing)?;
            return Ok(Request::get(src)?.header("Referer", reader));
        }
        Ok(Request::get(url)?.header("Referer", &format!("{SITE}/")))
    }
}
register_source!(Reader, ImageRequestProvider);
