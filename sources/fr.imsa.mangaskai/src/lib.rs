#![no_std]
use aidoku::{
    AidokuError, Chapter, FilterValue, Manga, MangaPageResult, MangaStatus, Page, PageContent,
    Result, Source,
    alloc::{String, Vec},
    imports::net::Request,
    prelude::*,
};
use aidoku::{ImageRequestProvider, PageContext};
use serde_json::Value;

const SITE: &str = "https://mangaskai.com";
struct Kai;

fn fetch(path: &str, referer: &str) -> Result<Value> {
    Request::get(format!("{SITE}/wp/{path}"))?
        .header("Referer", referer)
        .json_owned()
}

fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array()
        .ok_or_else(|| AidokuError::Message("Format Mangas Kaï inattendu".into()))
}

fn image(path: &Value, base: &str) -> Option<String> {
    let path = path.as_str().filter(|s| !s.is_empty())?;
    Some(if path.starts_with("https://") {
        path.into()
    } else if path.starts_with('/') {
        format!("{SITE}{path}")
    } else {
        format!("{base}{path}")
    })
}

fn normalize(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'ç' => 'c',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            '’' | '\'' | '-' => ' ',
            _ => c,
        })
        .collect()
}

impl Source for Kai {
    fn new() -> Self {
        Self
    }

    fn get_search_manga_list(
        &self,
        query: Option<String>,
        page: i32,
        _: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        let data = fetch("oeuvres", "https://mangaskai.com/catalogue")?;
        let types = array(&data["types"])?;
        let base = data["base"]
            .as_str()
            .unwrap_or("https://mangaskai.com/i/w/");
        let query = normalize(query.as_deref().unwrap_or(""));
        // The catalogue is a positional array. Filter before sorting by update time.
        let mut rows: Vec<_> = array(&data["s"])?
            .iter()
            .filter(|r| {
                let kind = r[5]
                    .as_u64()
                    .and_then(|i| types.get(i as usize))
                    .and_then(Value::as_str);
                if !matches!(kind, Some("manga" | "manhwa" | "manhua")) {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                let key = normalize(&format!(
                    "{} {}",
                    r[1].as_str().unwrap_or(""),
                    r[13].as_str().unwrap_or("")
                ));
                query.split_whitespace().all(|word| key.contains(word))
            })
            .collect();
        rows.sort_by_key(|r| core::cmp::Reverse(r[12].as_i64()));
        let start = ((page.max(1) - 1) as usize).saturating_mul(36);
        let entries = rows
            .iter()
            .skip(start)
            .take(36)
            .filter_map(|r| {
                let key = r[2].as_str()?;
                Some(Manga {
                    key: key.into(),
                    title: r[1].as_str()?.into(),
                    cover: image(&r[3], base),
                    url: Some(format!("{SITE}/manga/{key}/")),
                    ..Default::default()
                })
            })
            .collect();
        Ok(MangaPageResult {
            entries,
            has_next_page: rows.len() > start.saturating_add(36),
        })
    }

    fn get_manga_update(&self, mut manga: Manga, details: bool, chapters: bool) -> Result<Manga> {
        let key = &manga.key;
        let url = format!("{SITE}/manga/{key}/");
        let data = fetch(&format!("fiche/{key}"), &url)?;
        let s = &data["s"];
        if details {
            manga.title = s["t"]
                .as_str()
                .ok_or_else(|| AidokuError::Message("Fiche indisponible".into()))?
                .into();
            manga.url = Some(url);
            manga.cover = image(&s["couv"], SITE).or(manga.cover);
            manga.description = s["synopsis"].as_str().map(Into::into);
            let names = |v: &Value| {
                v.as_array().map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect::<Vec<_>>()
                })
            };
            manga.authors = names(&s["auteurs"]);
            manga.artists = names(&s["artistes"]);
            manga.tags = s["genres"].as_array().map(|a| {
                a.iter()
                    .filter_map(|g| g["nom"].as_str().map(String::from))
                    .collect()
            });
            manga.status = match s["statut"].as_str() {
                Some("on-going") => MangaStatus::Ongoing,
                Some("end" | "completed") => MangaStatus::Completed,
                _ => MangaStatus::Unknown,
            };
        }
        if chapters {
            manga.chapters = Some(
                array(&s["chapitres"])?
                    .iter()
                    .filter_map(|c| {
                        let slug = c["slug"].as_str()?;
                        let name = c["nom"].as_str().unwrap_or(slug);
                        let number = name
                            .split_whitespace()
                            .last()
                            .and_then(|v| v.replace(',', ".").parse().ok());
                        let title = c["ext"]
                            .as_str()
                            .filter(|t| !t.is_empty())
                            .or_else(|| number.is_none().then_some(name));
                        Some(Chapter {
                            key: slug.into(),
                            title: title.map(Into::into),
                            chapter_number: number,
                            date_uploaded: c["date"].as_i64(),
                            url: Some(format!("{SITE}/manga/{key}/{slug}/")),
                            ..Default::default()
                        })
                    })
                    .collect(),
            );
        }
        Ok(manga)
    }

    fn get_page_list(&self, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        let path = format!("{}/{}", manga.key, chapter.key);
        let data = fetch(
            &format!("chapitre/{path}"),
            &format!("{SITE}/manga/{path}/"),
        )?;
        let pages = array(&data["pages"])?;
        if pages.is_empty() {
            return Err(AidokuError::Message("Aucune page disponible".into()));
        }
        pages
            .iter()
            .map(|p| {
                let url = image(&p["u"], SITE)
                    .ok_or_else(|| AidokuError::Message("Page indisponible".into()))?;
                Ok(Page {
                    content: PageContent::url(url),
                    ..Default::default()
                })
            })
            .collect()
    }
}

impl ImageRequestProvider for Kai {
    fn get_image_request(&self, url: String, _: Option<PageContext>) -> Result<Request> {
        Ok(Request::get(url)?.header("Referer", "https://mangaskai.com/"))
    }
}

register_source!(Kai, ImageRequestProvider);
