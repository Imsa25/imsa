include!("common.rs");
use aidoku::MangaStatus;
const CATALOG: &str = "https://cdn.teamscanr.fr/catalog.json";
const DIRECT: &str = "https://img.teamscanr.fr/chapters/";

fn scanr() -> Result<Value> {
    Ok(Request::get(CATALOG)?
        .header("Referer", SITE)
        .json_owned()?)
}

// Keep only chapter lists published on the team's own chapter CDN.
fn direct(c: &Value) -> Option<&str> {
    c["groups"]
        .as_object()?
        .values()
        .filter_map(Value::as_str)
        .find(|url| url.starts_with(DIRECT) && url.ends_with(".json"))
}
fn timestamp(c: &Value) -> i64 {
    c["last_updated"]
        .as_str()
        .and_then(|v| v.parse().ok())
        .or_else(|| c["last_updated"].as_i64())
        .unwrap_or_default()
}
fn info(slug: &str, s: &Value) -> Option<Manga> {
    let key = format!("{SITE}/{slug}");
    Some(Manga {
        url: Some(key.clone()),
        key,
        title: s["title"].as_str()?.into(),
        cover: s["cover"].as_str().and_then(absolute),
        description: s["description"].as_str().map(Into::into),
        tags: s["tags"].as_array().map(|tags| {
            tags.iter()
                .filter_map(|t| t.as_str().map(String::from))
                .collect()
        }),
        authors: s["author"]
            .as_str()
            .filter(|x| !x.is_empty())
            .map(|x| vec![x.into()]),
        artists: s["artist"]
            .as_str()
            .filter(|x| !x.is_empty())
            .map(|x| vec![x.into()]),
        status: if s["completed"] == true || s["os"] == true {
            MangaStatus::Completed
        } else {
            MangaStatus::Unknown
        },
        ..Default::default()
    })
}
impl Source for Reader {
    fn new() -> Self {
        Self
    }
    fn get_search_manga_list(
        &self,
        q: Option<String>,
        _: i32,
        filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        let query = q.unwrap_or_default().trim().to_lowercase();
        let mut rows: Vec<(i64, Manga)> = Vec::new();
        if KIND == "scanr" {
            let data = scanr()?;
            let min = selected(&filters, "count")
                .parse::<usize>()
                .unwrap_or_default();
            for (slug, s) in data["series"].as_object().ok_or_else(missing)? {
                if s["konami"] == true {
                    continue;
                }
                let Some(chapters) = s["chapters"].as_object() else {
                    continue;
                };
                let available = chapters.values().filter(|c| direct(c).is_some());
                if available.clone().count() < min {
                    continue;
                }
                if let Some(date) = available.map(timestamp).max()
                    && let Some(m) = info(slug, s)
                {
                    rows.push((date, m))
                }
            }
        } else {
            let data: Value = fetch("/api/mangas.php")?.json_owned()?;
            for s in data["mangas"].as_array().ok_or_else(missing)? {
                let Some(key) = s["url"].as_str().and_then(absolute) else {
                    continue;
                };
                let Some(title) = s["name"].as_str() else {
                    continue;
                };
                rows.push((
                    s["date"].as_i64().unwrap_or_default(),
                    Manga {
                        url: Some(key.clone()),
                        key,
                        title: title.into(),
                        cover: s["cover"].as_str().and_then(absolute),
                        ..Default::default()
                    },
                ));
            }
        }
        rows.sort_by_key(|r| core::cmp::Reverse(r.0));
        let mut entries: Vec<_> = rows
            .into_iter()
            .map(|(_, m)| m)
            .filter(|m| m.title.to_lowercase().contains(&query))
            .collect();
        by_title(&mut entries, selected(&filters, "sort"));
        Ok(MangaPageResult {
            entries,
            has_next_page: false,
        })
    }
    fn get_manga_update(&self, mut m: Manga, details: bool, load: bool) -> Result<Manga> {
        let mut rows = Vec::new();
        if KIND == "scanr" {
            let slug = m
                .key
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .ok_or_else(missing)?;
            let data = scanr()?;
            let s = &data["series"][slug];
            if s["konami"] == true {
                return Err(missing());
            }
            if details {
                m = info(slug, s).ok_or_else(missing)?;
            }
            if load {
                for (number, c) in s["chapters"].as_object().ok_or_else(missing)? {
                    let Some(key) = direct(c) else { continue };
                    let date = timestamp(c);
                    rows.push(Chapter {
                        key: key.into(),
                        url: Some(format!("{}/{}", m.key, number.replace('.', "-"))),
                        chapter_number: number.parse().ok(),
                        volume_number: c["volume"].as_str().and_then(|x| x.parse().ok()),
                        title: c["title"]
                            .as_str()
                            .filter(|x| !x.is_empty())
                            .map(Into::into),
                        date_uploaded: (date > 0).then_some(date),
                        ..Default::default()
                    });
                }
            }
        } else {
            let doc = html(&m.key)?;
            if details {
                if let Some(title) = doc.select_first("h1").and_then(|e| e.text()) {
                    m.title = title;
                }
                m.description = doc
                    .select_first("meta[name=description]")
                    .and_then(|e| e.attr("content"));
                if let Some(cover) = doc
                    .select_first(".hero-cover img")
                    .and_then(|e| e.attr("abs:src"))
                {
                    m.cover = Some(cover);
                }
                m.url = Some(m.key.clone());
            }
            if load {
                for el in doc.select("li.chap").ok_or_else(missing)? {
                    let Some(key) = el.select_first("a").and_then(|e| e.attr("abs:href")) else {
                        continue;
                    };
                    let Some(label) = text(&el, ".chap-num") else {
                        continue;
                    };
                    rows.push(chapter(key, label));
                }
            }
        }
        if load { finish(m, rows) } else { Ok(m) }
    }
    fn get_page_list(&self, _: Manga, c: Chapter) -> Result<Vec<Page>> {
        if KIND == "scanr" {
            if !c.key.starts_with(DIRECT) {
                return Err(missing());
            }
            let urls: Vec<String> = Request::get(c.key)?.header("Referer", SITE).json_owned()?;
            if !urls.iter().all(|u| u.starts_with(DIRECT)) {
                return Err(missing());
            }
            return pages(urls);
        }
        let raw = html(&c.key)?
            .select_first("#reader-data")
            .and_then(|el| el.data())
            .ok_or_else(missing)?;
        let data: Value = serde_json::from_str(&raw)?;
        let urls = data["pages"]
            .as_array()
            .ok_or_else(missing)?
            .iter()
            .map(|v| v["src"].as_str().map(String::from).ok_or_else(missing))
            .collect::<Result<Vec<_>>>()?;
        pages(urls)
    }
}
