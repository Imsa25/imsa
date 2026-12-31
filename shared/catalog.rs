include!("common.rs");
use aidoku::alloc::string::ToString;
fn json(path: &str) -> Result<Value> {
    v3::read(|| fetch(path))?.get_json_owned()
}
fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}
// Lit les tableaux JSON des pages Next.js, y compris les références différées d'Aniverse.
fn embedded(raw: &str, field: &str, required: &str) -> Result<Vec<Value>> {
    let s = raw.replace(r#"\""#, "\"").replace(r"\/", "/");
    let marker = format!("\"{field}\":");
    for part in s.split(&marker).skip(1) {
        let data = if let Some(token) = part.strip_prefix("\"$@") {
            let id = token.split('"').next().unwrap_or("");
            if id.is_empty() || !id.chars().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            let Some((_, tail)) = s.split_once(&format!("{id}:[")) else {
                continue;
            };
            &s[s.len() - tail.len() - 1..]
        } else {
            part
        };
        if !data.starts_with('[') {
            continue;
        }
        if let Some(Ok(items)) = serde_json::Deserializer::from_str(data)
            .into_iter::<Vec<Value>>()
            .next()
            && items.first().is_some_and(|x| !x[required].is_null())
        {
            return Ok(items);
        }
    }
    Err(missing())
}
fn listing(q: &str, p: i32, filters: &[FilterValue]) -> Result<MangaPageResult> {
    let enc = encode_uri_component(q);
    let order = selected(filters, "sort");
    let home = selected(filters, "home") == "1";
    let options = if KIND == "aniverse" {
        params(filters, &["sort", "kind", "status", "genres", "type"])
    } else {
        String::new()
    };
    let search = KIND == "aniverse" && (!q.is_empty() || !options.is_empty());
    if KIND == "poseidonscans" && q.is_empty() && order == "latest" {
        let data = json(&format!("/api/manga/lastchapters?limit=16&page={p}"))?;
        let entries = data["data"]
            .as_array()
            .ok_or_else(missing)?
            .iter()
            .filter_map(|row| {
                let slug = row["slug"].as_str()?;
                let key = format!("{SITE}/serie/{slug}");
                Some(Manga {
                    chapters: latest(row, &key, home),
                    url: Some(key.clone()),
                    key,
                    title: row["title"].as_str()?.into(),
                    cover: absolute(&format!("/api/covers/{slug}.webp")),
                    ..Default::default()
                })
            })
            .collect();
        return Ok(MangaPageResult {
            entries,
            has_next_page: i64::from(p) * 16 < data["total"].as_i64().unwrap_or(0),
        });
    }
    let mut entries: Vec<Manga> = Vec::new();
    if matches!(KIND, "toonaki" | "poseidonscans" | "manganova") {
        let (path, selector, title) = match KIND {
            "toonaki" => (
                format!("/fr/search?q={enc}"),
                "a[href^='/fr/']:has(img[src*='/webtoons/'])",
                "",
            ),
            "poseidonscans" => (
                format!("/series?page={p}&search={enc}"),
                "div.grid a.block.group",
                "h2",
            ),
            _ => ("/catalogue".into(), "a.catalogue_item", ".cit_title"),
        };
        let d = html(&path)?;
        for a in d.select(selector).ok_or_else(missing)? {
            let Some(key) = a.attr("abs:href") else {
                continue;
            };
            let name = if title.is_empty() {
                a.select_first("img").and_then(|i| i.attr("alt"))
            } else {
                text(&a, title)
            };
            let Some(title) = name else { continue };
            if KIND == "manganova" && !title.to_lowercase().contains(&q.to_lowercase()) {
                continue;
            }
            if entries.iter().any(|m| m.key == key) {
                continue;
            }
            let cover = if KIND == "poseidonscans" {
                absolute(&format!(
                    "/api/covers/{}.webp",
                    key.rsplit('/').next().unwrap_or("")
                ))
            } else {
                a.select_first("img").and_then(|i| i.attr("abs:src"))
            };
            entries.push(Manga {
                key: key.clone(),
                url: Some(key),
                title,
                cover,
                description: text(&a, ".ci_description"),
                ..Default::default()
            });
        }
        if KIND == "manganova" {
            by_title(&mut entries, order);
        }
        let has_next_page = KIND == "poseidonscans"
            && d.select_first(format!("a[href*='page={}']", p + 1))
                .is_some();
        if entries.is_empty() && q.is_empty() {
            return Err(missing());
        }
        return Ok(MangaPageResult {
            entries,
            has_next_page,
        });
    }
    let (mut path, field, prefix) = match KIND {
        "banchanscan" => ("/api/home-data".into(), "webtoons", "/webtoon/"),
        "aniverse" if !search => (format!("/api/manga?page={p}"), "items", "/manga/"),
        "aniverse" => (
            format!("/api/anime/search?media=manga&q={enc}&page={p}&pageSize=40"),
            "data",
            "/manga/",
        ),
        "toonkr" if q.is_empty() => (
            format!("/api/public/browse?page={p}&sort=popular"),
            "items",
            "/manhwa/",
        ),
        "toonkr" => (format!("/api/public/search?q={enc}"), "items", "/manhwa/"),
        "ortegascans" => (
            format!("/api/series?limit=18&page={p}&search={enc}"),
            "data",
            "/serie/",
        ),
        _ => (
            format!(
                "/api/series?page={p}&limit=36&sort={}&search={enc}",
                if order.is_empty() {
                    "popularity"
                } else {
                    order
                }
            ),
            "data",
            "/serie/",
        ),
    };
    if search {
        path.push_str(&options);
    }
    if KIND == "blossomscans" {
        path.push_str(&params(filters, &["genres", "status"]));
    }
    let j = json(&path)?;
    let items = j[field].as_array().ok_or_else(missing)?;
    let mut rows: Vec<_> = items.iter().collect();
    if KIND == "banchanscan" {
        if order == "updated" {
            rows.sort_by(|a, b| b["updated_at"].as_str().cmp(&a["updated_at"].as_str()));
        } else if order == "views" {
            let views = j["dailyTopViews"].as_array().ok_or_else(missing)?;
            let count = |row: &&Value| {
                views
                    .iter()
                    .find(|x| x["webtoon_id"] == row["id"])
                    .and_then(|x| scalar(&x["view_count"]))
                    .and_then(|x| x.parse::<u64>().ok())
                    .unwrap_or_default()
            };
            rows.retain(|row| count(row) > 0);
            rows.sort_by_cached_key(|row| core::cmp::Reverse(count(row)));
        }
    }
    for item in rows {
        let Some(title) = item["title"].as_str() else {
            continue;
        };
        if KIND == "banchanscan"
            && (!title.to_lowercase().contains(&q.to_lowercase())
                || !j["publishedWebtoonIds"]
                    .as_array()
                    .is_some_and(|ids| ids.contains(&item["id"])))
        {
            continue;
        }
        let Some(slug) = item[if KIND == "banchanscan" { "id" } else { "slug" }].as_str() else {
            continue;
        };
        let cover = if KIND == "ortegascans" {
            absolute(&format!("/api/covers/{slug}.webp"))
        } else {
            ["cover", "image", "cover_url"]
                .iter()
                .find_map(|k| item[*k].as_str().and_then(absolute))
        };
        let key = format!("{SITE}{prefix}{slug}");
        entries.push(Manga {
            url: if KIND == "banchanscan" {
                None
            } else {
                Some(key.clone())
            },
            chapters: latest(item, &key, home),
            authors: item["author"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|s| vec![s.into()]),
            tags: item["genres"].as_array().map(|a| {
                a.iter()
                    .filter_map(|g| g["name"].as_str().or_else(|| g.as_str()).map(String::from))
                    .collect()
            }),
            status: match item["status"].as_str() {
                Some("completed" | "Finished") => aidoku::MangaStatus::Completed,
                Some("ongoing" | "Ongoing") => aidoku::MangaStatus::Ongoing,
                _ => aidoku::MangaStatus::Unknown,
            },
            key,
            title: title.into(),
            cover,
            description: item["synopsis"]
                .as_str()
                .or_else(|| item["description"].as_str())
                .map(Into::into),
            ..Default::default()
        })
    }
    if KIND == "banchanscan" {
        by_title(&mut entries, order);
    }
    let more = match KIND {
        "banchanscan" => false,
        "aniverse" if !search => j["hasNextPage"] == true,
        "ortegascans" => j["hasMore"] == true,
        "toonkr" if !q.is_empty() => false,
        "aniverse" | "toonkr" => {
            i64::from(p) * j["pageSize"].as_i64().unwrap_or(40) < j["total"].as_i64().unwrap_or(0)
        }
        _ => i64::from(p) < j["pagination"]["totalPages"].as_i64().unwrap_or(0),
    };
    Ok(MangaPageResult {
        entries,
        has_next_page: more,
    })
}
fn blossom(slug: &str) -> Result<Value> {
    json(&format!("/api/series/{slug}"))
}
fn published(x: &Value) -> Option<i64> {
    ["publishedAt", "published_at", "createdAt", "updatedAt"]
        .iter()
        .find_map(|k| {
            let s = x[*k].as_str()?;
            if !s.ends_with('Z') {
                return None;
            }
            aidoku::imports::std::parse_date(
                s,
                if s.contains('.') {
                    "yyyy-MM-dd'T'HH:mm:ss.SSSX"
                } else {
                    "yyyy-MM-dd'T'HH:mm:ssX"
                },
            )
        })
}
fn latest(item: &Value, base: &str, home: bool) -> Option<Vec<Chapter>> {
    if !home {
        return None;
    }
    let field = if KIND == "aniverse" {
        "latestChapters"
    } else {
        "chapters"
    };
    let x = item[field]
        .as_array()?
        .iter()
        .find(|c| free(c) && (c["number"].is_number() || c["number"].is_string()))?;
    let number = scalar(&x["number"])?;
    let n = number.strip_suffix(".0").unwrap_or(&number);
    let key = match KIND {
        "aniverse" => format!(
            "{SITE}/read/{}/{}",
            item["slug"].as_str()?,
            x["id"].as_str()?
        ),
        "blossomscans" => format!("{base}/chapitre/{n}"),
        "poseidonscans" => format!("{base}/chapter/{n}"),
        _ => return None,
    };
    let mut c = chapter(key, format!("Chapitre {n}"));
    c.date_uploaded = published(x);
    Some(vec![c])
}
fn free(x: &Value) -> bool {
    x["isLocked"] != true
        && x["locked"] != true
        && x["isPaid"] != true
        && x["isPremium"] != true
        && x["premiumUntil"].is_null()
        && x["officialLockedAt"].is_null()
        && x["visible"] != false
}
impl Source for Reader {
    fn new() -> Self {
        Self
    }
    fn get_search_manga_list(
        &self,
        q: Option<String>,
        p: i32,
        filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        listing(q.unwrap_or_default().trim(), p, &filters)
    }
    fn get_manga_update(&self, mut m: Manga, details: bool, load: bool) -> Result<Manga> {
        let slug = m
            .key
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .ok_or_else(missing)?;
        let mut rows = Vec::new();
        if !load && matches!(KIND, "banchanscan" | "manganova") {
            return Ok(m);
        }
        if KIND == "manganova" {
            let d = html(&m.key)?;
            if !load {
                return Ok(m);
            }
            for a in d
                .select("a[href^='/lecture-en-ligne/']")
                .ok_or_else(missing)?
            {
                if let Some(key) = a.attr("abs:href")
                    && key.contains(&format!("/{slug}/chapitre/"))
                    && !rows.iter().any(|c: &Chapter| c.key == key)
                {
                    let label = format!("Chapitre {}", key.rsplit('/').next().unwrap_or(""));
                    rows.push(chapter(key, label))
                }
            }
            return finish(m, rows);
        }
        let items=match KIND{
 "toonkr"=>{
 if details{let j=json(&format!("/api/public/series/{slug}"))?;m.description=j["description"].as_str().map(Into::into)}
 if !load{return Ok(m)}
 json(&format!("/api/public/series/{slug}/chapters"))?.as_array().cloned().ok_or_else(missing)?
 },
 "banchanscan"=>json(&format!("/api/data/chapters?select=id,chapter_number&webtoon_id=eq.{slug}&status=eq.published"))?.as_array().cloned().ok_or_else(missing)?,
 "blossomscans"|"noblescans"=>{
 let mut j=blossom(slug)?;
 m.description=j["synopsis"].as_str().map(Into::into).or(m.description);
 if !load{return Ok(m)}
 j["chapters"].as_array_mut().map(core::mem::take).ok_or_else(missing)?
 },
 _=>{
 let raw=v3::read(||fetch(&m.key))?.get_string()?;
 if details&&let Ok(d)=aidoku::imports::html::Html::parse(&raw){
 m.description=d.select_first("meta[name=description]").and_then(|a|a.attr("content")).or(m.description);
 }
 if !load{return Ok(m)}
 embedded(&raw,"chapters",if KIND=="toonaki"{"chapterNum"}else{"number"})?
 }
 };
        if !load {
            return Ok(m);
        }
        for x in items.iter().filter(|x| free(x)) {
            let Some(num) = scalar(&x["number"])
                .or_else(|| scalar(&x["chapterNum"]))
                .or_else(|| scalar(&x["chapter_number"]))
                .or_else(|| scalar(&x["id"]))
            else {
                continue;
            };
            let num = num.strip_suffix(".0").unwrap_or(&num);
            let key = match KIND {
                "toonkr" => format!("{SITE}/lire/{}", scalar(&x["id"]).ok_or_else(missing)?),
                "banchanscan" => format!(
                    "{SITE}/api/data/chapter_pages?select=image_url,sort_order&chapter_id=eq.{}&order=sort_order.asc",
                    scalar(&x["id"]).ok_or_else(missing)?
                ),
                "aniverse" => format!(
                    "{SITE}/read/{slug}/{}",
                    scalar(&x["id"]).ok_or_else(missing)?
                ),
                "toonaki" => format!("{}/{}", m.key, if num == "0" { "0-0" } else { num }),
                "blossomscans" | "noblescans" => format!("{}/chapitre/{num}", m.key),
                _ => format!("{}/chapter/{num}", m.key),
            };
            let mut c = chapter(key, format!("Chapitre {num}"));
            c.date_uploaded = published(x);
            if let Some(title) = x["title"].as_str().filter(|s| !s.trim().is_empty()) {
                c.title = Some(title.into());
            }
            if KIND == "banchanscan" {
                c.url = None
            }
            rows.push(c)
        }
        finish(m, rows)
    }
    fn get_page_list(&self, m: Manga, c: Chapter) -> Result<Vec<Page>> {
        let urls = match KIND {
            "blossomscans" | "noblescans" => {
                let j = blossom(m.key.rsplit('/').next().ok_or_else(missing)?)?;
                let n = c.key.rsplit('/').next().ok_or_else(missing)?;
                let x = j["chapters"]
                    .as_array()
                    .ok_or_else(missing)?
                    .iter()
                    .find(|x| {
                        free(x)
                            && scalar(&x["number"]).is_some_and(|v| v == n || v == format!("{n}.0"))
                    })
                    .ok_or_else(missing)?;
                serde_json::from_str::<Vec<String>>(x["pages"].as_str().ok_or_else(missing)?)
                    .map_err(|_| missing())?
            }
            "toonkr" | "banchanscan" => {
                let data = if KIND == "toonkr" {
                    let id = c.key.rsplit('/').next().ok_or_else(missing)?;
                    json(&format!("/api/public/chapters/{id}/pages"))?
                } else {
                    json(&c.key)?
                };
                data.as_array()
                    .ok_or_else(missing)?
                    .iter()
                    .filter_map(|x| {
                        x[if KIND == "toonkr" { "url" } else { "image_url" }]
                            .as_str()
                            .map(Into::into)
                    })
                    .collect()
            }
            _ => {
                let raw = v3::read(|| fetch(&c.key))?.get_string()?;
                let (field, key) = match KIND {
                    "toonaki" => ("pages", "imageUrl"),
                    "aniverse" => ("pages", "src"),
                    "manganova" => ("images", "image"),
                    "poseidonscans" => ("images", "originalUrl"),
                    _ => ("images", "url"),
                };
                let items=embedded(&raw,field,key).map_err(|e|if KIND=="toonaki"{AidokuError::Message("Ouvre Toonaki dans la WebView pour te connecter et vérifier l’accès au chapitre.".into())}else{e})?;
                items
                    .iter()
                    .filter_map(|x| x[key].as_str().map(Into::into))
                    .collect()
            }
        };
        pages(urls)
    }
}
