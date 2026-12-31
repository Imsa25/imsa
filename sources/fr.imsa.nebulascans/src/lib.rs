#![no_std]
#[path = "../../../shared/v3.rs"]
mod v3;
use aidoku::{
    Chapter, FilterValue, Home, HomeComponent, HomeComponentValue, HomeLayout,
    ImageRequestProvider, Listing, ListingProvider, Manga, MangaPageResult, Page, PageContent,
    PageContext, Result, Source,
    alloc::{String, Vec, vec},
    imports::{html::Html, js::WebView, net::Request, std::sleep},
    prelude::*,
};
use serde_json::Value;

const SITE: &str = "https://nebula-scans.com";
struct Nebula;

// Read the public links after the site's own reader has rendered them.
fn rendered(url: &str, script: &str) -> Result<Vec<Value>> {
    if !url.starts_with("https://nebula-scans.com/") {
        bail!("Lien Nebula invalide")
    }
    let view = WebView::new();
    view.load(Request::get(url)?)?;
    for _ in 0..22 {
        if let Ok(s) = view.eval(script)
            && s.starts_with('[')
        {
            let rows: Vec<Value> = serde_json::from_str(&s)?;
            if !rows.is_empty() {
                return Ok(rows);
            }
        }
        sleep(1);
    }
    bail!("Nebula Scans n’a pas fini de charger. Réessaie dans quelques instants.")
}
fn option<'a>(f: &'a [FilterValue], key: &str) -> &'a str {
    f.iter()
        .find_map(|x| match x {
            FilterValue::Select { id, value } if id == key => Some(value.as_str()),
            _ => None,
        })
        .unwrap_or("")
}
fn catalogue() -> Result<Vec<Value>> {
    let mut rows = rendered(
        "https://nebula-scans.com/catalogue",
        include_str!("catalog.js"),
    )?;
    rows.retain(|r| {
        r[3] != "novel"
            && r[0]
                .as_str()
                .is_some_and(|s| s.starts_with("https://nebula-scans.com/serie?slug="))
    });
    Ok(rows)
}
fn results(
    rows: &[Value],
    query: &str,
    order: &str,
    kind: &str,
    count: u64,
    max: u64,
    rating: f64,
) -> Vec<Manga> {
    let mut filtered: Vec<_> = rows
        .iter()
        .filter(|r| {
            (kind.is_empty() || r[3] == kind)
                && r[5].as_u64().unwrap_or_default() >= count
                && r[5].as_u64().unwrap_or_default() <= max
                && r[4].as_f64().unwrap_or_default() >= rating
                && r[1]
                    .as_str()
                    .is_some_and(|s| s.to_lowercase().contains(query))
        })
        .collect();
    if order == "rating" {
        filtered.sort_by(|a, b| {
            b[4].as_f64()
                .partial_cmp(&a[4].as_f64())
                .unwrap_or(core::cmp::Ordering::Equal)
        });
    } else if matches!(order, "az" | "za") {
        filtered.sort_by_cached_key(|r| r[1].as_str().unwrap_or_default().to_lowercase());
        if order == "za" {
            filtered.reverse();
        }
    }
    filtered
        .into_iter()
        .filter_map(|r| {
            let key = String::from(r[0].as_str()?);
            Some(Manga {
                url: Some(key.clone()),
                key,
                title: r[1].as_str()?.into(),
                cover: r[2]
                    .as_str()
                    .filter(|s| s.starts_with("https://"))
                    .map(Into::into),
                ..Default::default()
            })
        })
        .collect()
}
impl Source for Nebula {
    fn new() -> Self {
        Self
    }
    fn get_search_manga_list(
        &self,
        q: Option<String>,
        _: i32,
        filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        let entries = results(
            &catalogue()?,
            &q.unwrap_or_default().trim().to_lowercase(),
            option(&filters, "sort"),
            option(&filters, "type"),
            option(&filters, "count").parse().unwrap_or(0),
            option(&filters, "max").parse().unwrap_or(u64::MAX),
            option(&filters, "rating").parse().unwrap_or_default(),
        );
        Ok(MangaPageResult {
            entries,
            has_next_page: false,
        })
    }
    fn get_manga_update(&self, mut manga: Manga, details: bool, load: bool) -> Result<Manga> {
        if !manga
            .key
            .starts_with("https://nebula-scans.com/serie?slug=")
        {
            bail!("Série invalide")
        }
        let body = v3::read(|| Ok(Request::get(&manga.key)?))?.get_string()?;
        let section = body
            .split_once("<noscript>")
            .and_then(|(_, s)| s.split_once("</noscript>"))
            .ok_or(error!("Fiche Nebula indisponible"))?
            .0;
        let doc = Html::parse_with_url(section, SITE)?;
        if details {
            if let Some(title) = doc.select_first("h1").and_then(|e| e.text()) {
                manga.title = title;
            }
            manga.description = doc.select_first("p").and_then(|e| e.text());
            if let Some(tags) = doc
                .select_first("p:nth-of-type(2)")
                .and_then(|e| e.text())
                .and_then(|t| {
                    t.strip_prefix("Genres :")
                        .map(|s| s.split(',').map(|x| String::from(x.trim())).collect())
                })
            {
                manga.tags = Some(tags)
            }
            manga.url = Some(manga.key.clone());
        }
        if load {
            // The series page only lists the last 60 chapters. The reader lists the full series.
            let first = doc
                .select_first("a[href^='/lecture?c=']")
                .and_then(|a| a.attr("href"))
                .ok_or(error!("Aucun chapitre disponible"))?;
            let rows = rendered(&format!("{SITE}{first}"), include_str!("chapters.js"))?;
            let mut chapters: Vec<_> = rows
                .into_iter()
                .filter_map(|row| {
                    let key = String::from(
                        row[0]
                            .as_str()?
                            .strip_prefix("https://nebula-scans.com/lecture?c=")?,
                    );
                    let key = format!("{SITE}/lecture?c={key}");
                    let title = row[1].as_str()?;
                    let chapter_number = title
                        .split_whitespace()
                        .nth(1)
                        .and_then(|x| x.replace(',', ".").parse().ok());
                    Some(Chapter {
                        url: Some(key.clone()),
                        key,
                        title: Some(title.into()),
                        chapter_number,
                        ..Default::default()
                    })
                })
                .collect();
            v3::clean(&mut chapters);
            if chapters.is_empty() {
                bail!("Liste des chapitres indisponible")
            }
            manga.chapters = Some(chapters);
        }
        Ok(manga)
    }
    fn get_page_list(&self, _: Manga, c: Chapter) -> Result<Vec<Page>> {
        if !c.key.starts_with("https://nebula-scans.com/lecture?c=") {
            bail!("Chapitre invalide")
        }
        rendered(&c.key, include_str!("pages.js"))?
            .into_iter()
            .map(|row| {
                let url = row
                    .as_str()
                    .filter(|x| x.starts_with("https://"))
                    .ok_or(error!("Image indisponible"))?;
                Ok(Page {
                    content: PageContent::url(String::from(url)),
                    ..Default::default()
                })
            })
            .collect()
    }
}
impl ListingProvider for Nebula {
    fn get_manga_list(&self, l: Listing, p: i32) -> Result<MangaPageResult> {
        self.get_search_manga_list(
            None,
            p,
            vec![FilterValue::Select {
                id: "sort".into(),
                value: l.id,
            }],
        )
    }
}
impl Home for Nebula {
    fn get_home(&self) -> Result<HomeLayout> {
        let rows = catalogue()?;
        let mut components = Vec::new();
        for (id, name) in [
            ("recent", "Mis à jour"),
            ("rating", "Meilleures notes"),
            ("az", "A à Z"),
        ] {
            let entries = results(&rows, "", id, "", 0, u64::MAX, 0.0)
                .into_iter()
                .take(12)
                .map(Into::into)
                .collect();
            let listing = Some(Listing {
                id: id.into(),
                name: name.into(),
                ..Default::default()
            });
            let value = if id == "rating" {
                HomeComponentValue::MangaList {
                    ranking: true,
                    page_size: Some(3),
                    entries,
                    listing,
                }
            } else {
                HomeComponentValue::Scroller { entries, listing }
            };
            components.push(HomeComponent {
                title: Some(name.into()),
                subtitle: None,
                value,
            });
        }
        Ok(HomeLayout { components })
    }
}
impl ImageRequestProvider for Nebula {
    fn get_image_request(&self, url: String, _: Option<PageContext>) -> Result<Request> {
        Ok(Request::get(url)?.header("Referer", "https://nebula-scans.com/"))
    }
}
register_source!(Nebula, Home, ListingProvider, ImageRequestProvider);
