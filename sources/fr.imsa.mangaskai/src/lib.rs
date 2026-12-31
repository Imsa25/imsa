#![no_std]
#[path = "../../../shared/v3.rs"]
mod v3;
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
    v3::read(|| Ok(Request::get(format!("{SITE}/wp/{path}"))?.header("Referer", referer)))?
        .get_json_owned()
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
        filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        let data = fetch("oeuvres", "https://mangaskai.com/catalogue")?;
        catalogue(&data, query, page, &filters)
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
        if chapters && let Some(rows) = manga.chapters.as_mut() {
            v3::clean(rows);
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

use aidoku::{
    DynamicFilters, Filter, Home, HomeComponent, HomeComponentValue, HomeLayout, Listing,
    ListingProvider, MultiSelectFilter, SelectFilter, alloc::vec,
};
const NEW: &str = "Dernières sorties";
const POP: &str = "Populaires cette semaine";
const BEST: &str = "Les mieux notés";
fn catalogue(
    data: &Value,
    query: Option<String>,
    page: i32,
    filters: &[FilterValue],
) -> Result<MangaPageResult> {
    let types = array(&data["types"])?;
    let base = data["base"]
        .as_str()
        .unwrap_or("https://mangaskai.com/i/w/");
    let query = normalize(query.as_deref().unwrap_or(""));
    let select = |name: &str| {
        filters
            .iter()
            .find_map(|f| match f {
                FilterValue::Select { id, value } | FilterValue::Text { id, value }
                    if id == name =>
                {
                    Some(value.as_str())
                }
                _ => None,
            })
            .unwrap_or("")
    };
    let genres = array(&data["genres"])?;
    let mut required = Vec::new();
    let mut forbidden = Vec::new();
    for f in filters {
        if let FilterValue::MultiSelect {
            id,
            included,
            excluded,
        } = f
        {
            if id != "genres" {
                continue;
            }
            for (i, g) in genres.iter().enumerate() {
                let Some(name) = g[0].as_str() else { continue };
                if included.iter().any(|v| v == name) {
                    required.push(i as u64);
                }
                if excluded.iter().any(|v| v == name) {
                    forbidden.push(i as u64);
                }
            }
        }
    }
    let format = select("type").to_lowercase();
    let rating = select("rating").parse::<f64>().unwrap_or(0.0);
    let count = select("count").parse::<u64>().unwrap_or(0);
    let maximum = select("max").parse::<u64>().unwrap_or(u64::MAX);
    let similar = normalize(select("similar").trim());
    let seed = if similar.is_empty() {
        None
    } else {
        let series = array(&data["s"])?;
        let find = |exact: bool| {
            series.iter().find(|r| {
                [1, 13].iter().any(|i| {
                    r[*i].as_str().is_some_and(|s| {
                        if exact {
                            normalize(s) == similar
                        } else {
                            normalize(s).contains(&similar)
                        }
                    })
                })
            })
        };
        Some(
            find(true)
                .or_else(|| find(false))
                .ok_or(error!("Titre de référence introuvable"))?,
        )
    };
    let score = |r: &Value| {
        seed.and_then(|refrow| refrow[6].as_array())
            .map_or(0, |tags| {
                r[6].as_array()
                    .map_or(0, |ids| ids.iter().filter(|id| tags.contains(id)).count())
            })
    };
    // The catalogue is a positional array. Filter before sorting by update time.
    let mut rows: Vec<_> = array(&data["s"])?
        .iter()
        .filter(|r| {
            let kind = r[5]
                .as_u64()
                .and_then(|i| types.get(i as usize))
                .and_then(Value::as_str);
            if let Some(reference) = seed
                && (reference[2] == r[2] || score(r) == 0)
            {
                return false;
            }
            if r[11].as_u64().unwrap_or_default() > maximum {
                return false;
            }
            if select("sort") == "Séries terminées" && r[10] != 1 {
                return false;
            }
            if !matches!(kind, Some("manga" | "manhwa" | "manhua")) {
                return false;
            }
            if !format.is_empty() && format != "tous" && kind != Some(format.as_str()) {
                return false;
            }
            if r[9].as_f64().unwrap_or_default() < rating
                || r[11].as_u64().unwrap_or_default() < count
            {
                return false;
            }
            match select("status") {
                "Terminés" if r[10].as_i64() != Some(1) => return false,
                "En cours" if r[10].as_i64() != Some(0) => return false,
                _ => {}
            }
            let has = |id: &u64| {
                r[6].as_array()
                    .is_some_and(|ids| ids.iter().any(|v| v.as_u64() == Some(*id)))
            };
            if !required.iter().all(has) || forbidden.iter().any(has) {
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
    use core::cmp::Reverse;
    match select("sort") {
        POP => rows.sort_by_key(|r| Reverse((r[7].as_u64(), r[8].as_u64()))),
        BEST => rows.sort_by(|a, b| {
            b[9].as_f64()
                .partial_cmp(&a[9].as_f64())
                .unwrap_or(core::cmp::Ordering::Equal)
                .then_with(|| b[8].as_u64().cmp(&a[8].as_u64()))
        }),
        "A à Z" => rows.sort_by_cached_key(|r| normalize(r[1].as_str().unwrap_or(""))),
        _ => rows.sort_by_key(|r| Reverse(r[12].as_i64())),
    }
    if seed.is_some() {
        rows.sort_by_cached_key(|row| Reverse(score(row)));
    }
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
                cover: image(&r[3], base).or_else(|| image(&r[4], base)),
                status: match r[10].as_i64() {
                    Some(1) => MangaStatus::Completed,
                    Some(0) => MangaStatus::Ongoing,
                    _ => MangaStatus::Unknown,
                },
                tags: r[6].as_array().map(|ids| {
                    ids.iter()
                        .filter_map(|x| {
                            Some(String::from(genres.get(x.as_u64()? as usize)?[0].as_str()?))
                        })
                        .collect()
                }),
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

fn sort(value: &str) -> FilterValue {
    FilterValue::Select {
        id: "sort".into(),
        value: value.into(),
    }
}
impl ListingProvider for Kai {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        self.get_search_manga_list(None, page, vec![sort(&listing.id)])
    }
}
impl Home for Kai {
    fn get_home(&self) -> Result<HomeLayout> {
        // Share one catalogue response across all shelves.
        let data = fetch("oeuvres", "https://mangaskai.com/catalogue")?;
        let mut components = Vec::new();
        for name in [NEW, POP, BEST, "Séries terminées"] {
            let listing = Some(Listing {
                id: name.into(),
                name: name.into(),
                ..Default::default()
            });
            let entries = catalogue(&data, None, 1, &[sort(name)])?.entries;
            if name == NEW {
                let all = array(&data["s"])?;
                let pairs: Vec<_> = entries
                    .iter()
                    .take(12)
                    .filter_map(|manga| {
                        let r = all
                            .iter()
                            .find(|r| r[2].as_str() == Some(manga.key.as_str()))?;
                        let c = &r[15];
                        let slug = c[1].as_str()?;
                        let title = c[0].as_str()?;
                        let chapter = Chapter {
                            key: slug.into(),
                            url: Some(format!("{SITE}/manga/{}/{slug}/", manga.key)),
                            title: Some(title.into()),
                            chapter_number: title
                                .split_whitespace()
                                .last()?
                                .replace(',', ".")
                                .parse()
                                .ok(),
                            date_uploaded: c[2].as_i64(),
                            ..Default::default()
                        };
                        Some(aidoku::MangaWithChapter {
                            manga: manga.clone(),
                            chapter,
                        })
                    })
                    .collect();
                if !pairs.is_empty() {
                    components.push(HomeComponent {
                        title: Some(name.into()),
                        subtitle: None,
                        value: HomeComponentValue::MangaChapterList {
                            entries: pairs,
                            listing,
                            page_size: Some(3),
                        },
                    });
                    continue;
                }
            }
            let entries = entries.into_iter().take(12).map(Into::into).collect();
            let value = if name == POP {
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
impl DynamicFilters for Kai {
    fn get_dynamic_filters(&self) -> Result<Vec<Filter>> {
        let data = fetch("oeuvres", "https://mangaskai.com/catalogue")?;
        let mut names: Vec<_> = array(&data["genres"])?
            .iter()
            .filter_map(|g| g[0].as_str())
            .collect();
        names.sort_by_cached_key(|n| normalize(n));
        names.dedup();
        fn select(id: &'static str, title: &'static str, options: &[&'static str]) -> Filter {
            SelectFilter {
                id: id.into(),
                title: Some(title.into()),
                options: options.iter().map(|&s| s.into()).collect(),
                ..Default::default()
            }
            .into()
        }
        Ok(vec![
            select("sort", "Trier par", &[NEW, POP, BEST, "A à Z"]),
            aidoku::TextFilter {
                id: "similar".into(),
                title: Some("Similaire à".into()),
                placeholder: Some("Titre de référence".into()),
                ..Default::default()
            }
            .into(),
            select(
                "max",
                "Maximum de chapitres",
                &["Sans limite", "10", "25", "50", "100", "150", "200"],
            ),
            select("type", "Type", &["Tous", "Manga", "Manhwa", "Manhua"]),
            select("status", "Statut", &["Tous", "En cours", "Terminés"]),
            select(
                "count",
                "Nombre minimum de chapitres",
                &["0", "10", "25", "50", "100", "150", "200"],
            ),
            select(
                "rating",
                "Note minimale sur 5",
                &["0", "3", "3.5", "4", "4.5"],
            ),
            MultiSelectFilter {
                id: "genres".into(),
                title: Some("Genres".into()),
                is_genre: true,
                can_exclude: true,
                uses_tag_style: true,
                options: names.into_iter().map(|s| String::from(s).into()).collect(),
                ..Default::default()
            }
            .into(),
        ])
    }
}
register_source!(
    Kai,
    ImageRequestProvider,
    Home,
    ListingProvider,
    DynamicFilters
);
