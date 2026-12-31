use aidoku::{
    Home, HomeComponent, HomeComponentValue, HomeLayout, Listing, ListingProvider, alloc::vec,
};

fn selected<'a>(filters: &'a [FilterValue], key: &str) -> &'a str {
    filters
        .iter()
        .find_map(|f| match f {
            FilterValue::Select { id, value } | FilterValue::Text { id, value } if id == key => {
                Some(value.as_str())
            }
            _ => None,
        })
        .unwrap_or("")
}

// Only send parameters understood by this site's catalogue.
fn params(filters: &[FilterValue], keys: &[&str]) -> String {
    let mut result = String::new();
    for &key in keys {
        for f in filters {
            if let FilterValue::MultiSelect {
                id,
                included,
                excluded,
            } = f
                && id == key
            {
                if KIND == "blossomscans" && !included.is_empty() {
                    result.push_str(&format!(
                        "&genres={}",
                        encode_uri_component(&included.join(","))
                    ));
                } else {
                    for val in included {
                        result.push_str(&format!(
                            "&{}={}",
                            encode_uri_component(key),
                            encode_uri_component(val)
                        ));
                    }
                }
                let omit = match KIND {
                    "animesama" => "genre_ex%5B%5D",
                    "mangakawaii" => "exclude%5B%5D",
                    _ => "",
                };
                if !omit.is_empty() {
                    for val in excluded {
                        result.push_str(&format!("&{omit}={}", encode_uri_component(val)));
                    }
                }
            }
        }
        let value = selected(filters, key);
        if !value.is_empty() {
            result.push_str(&format!(
                "&{}={}",
                encode_uri_component(key),
                encode_uri_component(value)
            ));
        }
    }
    result
}

fn by_title(items: &mut [Manga], order: &str) {
    if matches!(order, "az" | "za") {
        items.sort_by_cached_key(|m| m.title.to_lowercase());
        if order == "za" {
            items.reverse();
        }
    }
}

const NEW: &str = "Dernières sorties";
const POP: &str = "Les plus lus";
const BEST: &str = "Meilleures notes";
const CAT: &str = "Catalogue";

const DONE: &str = "Séries terminées";
fn completed() -> Option<(&'static str, &'static str)> {
    Some(match KIND {
        "mangakawaii" => ("status[]", "termine"),
        "astralmanga" => ("includedStatuses", "COMPLETED"),
        "aniverse" => ("status", "Finished"),
        "lelscanvf" => ("status", "termin"),
        "dassouscan" | "blossomscans" => ("status", "completed"),
        "yureiscan" => ("status", "Terminé"),
        _ => return None,
    })
}
fn shelves() -> &'static [(&'static str, &'static str)] {
    match KIND {
        "aniverse" => &[("", NEW), ("popularity", "Populaires"), ("rating", BEST)],
        "astralmanga" => &[
            ("note", BEST),
            ("publishDate", "Publications récentes"),
            ("title", "A à Z"),
        ],
        "mangakawaii" => &[("last_updated", NEW), ("views", POP), ("score", BEST)],
        "dassouscan" => &[
            ("updated", "Mis à jour"),
            ("popular", "Populaires"),
            ("rating", BEST),
        ],
        "blossomscans" => &[
            ("recent", NEW),
            ("popularity", "Populaires"),
            ("new", "Nouvelles séries"),
        ],
        "banchanscan" => &[
            ("updated", "Mis à jour"),
            ("views", "Les plus lus aujourd’hui"),
        ],
        "lelscannet" | "scanr" | "chaostrad" => &[("recent", NEW), ("az", "A à Z")],
        "animesama" | "lelscanvf" | "poseidonscans" | "scanvf" | "yureiscan" => {
            &[("latest", NEW), ("", CAT)]
        }
        "manganova" | "furyosquad" => &[("az", "A à Z"), ("za", "Z à A")],
        _ => &[("", CAT)],
    }
}
impl ListingProvider for Reader {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        if listing.id == "completed"
            && let Some((id, v)) = completed()
        {
            return self.get_search_manga_list(
                None,
                page,
                vec![FilterValue::Select {
                    id: id.into(),
                    value: v.into(),
                }],
            );
        }
        let value = if listing.id == "catalogue" {
            String::new()
        } else {
            listing.id
        };
        self.get_search_manga_list(
            None,
            page,
            vec![FilterValue::Select {
                id: if KIND == "dassouscan" { "tri" } else { "sort" }.into(),
                value,
            }],
        )
    }
}
// All three charts and the latest chapters come from the same document.
fn lel_sections(doc: &Document) -> Vec<HomeComponent> {
    let mut components = Vec::new();
    let series = |a: Element| -> Option<Manga> {
        let key = a.attr("abs:href")?;
        if !key.starts_with(&format!("{SITE}/manga/")) {
            return None;
        }
        let image = a.select_first("img")?;
        Some(Manga {
            title: image.attr("alt")?,
            cover: image.attr("abs:src"),
            url: Some(key.clone()),
            key,
            ..Default::default()
        })
    };
    if let Some(cards) = doc.select("section.ls-section:has(#ls-latest-title) .ls-card") {
        let entries: Vec<_> = cards
            .filter_map(|card| {
                let manga = series(card.select_first("a.ls-cover")?)?;
                let a = card.select_first("a.ls-chip")?;
                let key = a.attr("abs:href")?;
                let num = a.attr("data-n").or_else(|| a.select_first("b")?.text())?;
                Some(aidoku::MangaWithChapter {
                    manga,
                    chapter: chapter(key, format!("Chapitre {num}")),
                })
            })
            .take(12)
            .collect();
        if !entries.is_empty() {
            let listing = Some(Listing {
                id: "latest".into(),
                name: NEW.into(),
                ..Default::default()
            });
            components.push(HomeComponent {
                title: Some(NEW.into()),
                subtitle: None,
                value: HomeComponentValue::MangaChapterList {
                    entries,
                    listing,
                    page_size: Some(3),
                },
            });
        }
    }
    for (days, name) in [
        (1, "Top du jour"),
        (7, "Top de la semaine"),
        (30, "Top du mois"),
    ] {
        if let Some(links) = doc.select(format!(".ls-top a[data-ls-ev=top_series_{days}]")) {
            let entries: Vec<_> = links.filter_map(&series).map(Into::into).take(12).collect();
            if !entries.is_empty() {
                components.push(HomeComponent {
                    title: Some(name.into()),
                    subtitle: None,
                    value: HomeComponentValue::MangaList {
                        entries,
                        ranking: true,
                        page_size: Some(3),
                        listing: None,
                    },
                });
            }
        }
    }
    components
}

impl Home for Reader {
    fn get_home(&self) -> Result<HomeLayout> {
        let mut components = Vec::new();
        let mut local = None;
        let mut sections = shelves().to_vec();
        if KIND == "lelscanvf"
            && let Ok(doc) = html("/?page=1")
        {
            components = lel_sections(&doc);
            if components.iter().any(|c| c.title.as_deref() == Some(NEW)) {
                sections.retain(|(id, _)| *id != "latest");
            }
        }
        if completed().is_some() {
            sections.push(("completed", DONE));
        }
        if KIND == "mangakawaii" {
            sections.push(("created_at", "Nouvelles séries"));
        }
        for (order, name) in sections {
            let listing = Listing {
                id: if order.is_empty() { "catalogue" } else { order }.into(),
                name: name.into(),
                ..Default::default()
            };
            let mut rows = if let Some(items) = local.take() {
                items
            } else {
                let result = if name == NEW
                    && matches!(KIND, "aniverse" | "poseidonscans" | "blossomscans")
                {
                    self.get_search_manga_list(
                        None,
                        1,
                        vec![
                            FilterValue::Select {
                                id: "sort".into(),
                                value: order.into(),
                            },
                            FilterValue::Select {
                                id: "home".into(),
                                value: "1".into(),
                            },
                        ],
                    )
                } else {
                    self.get_manga_list(listing.clone(), 1)
                };
                let Ok(page) = result else {
                    continue;
                };
                page.entries
            };
            if rows.is_empty() {
                continue;
            }
            if name == NEW && rows.iter().any(|m| m.chapters.is_some()) {
                let entries = rows
                    .into_iter()
                    .filter_map(|mut manga| {
                        let chapter = manga.chapters.take()?.into_iter().next()?;
                        Some(aidoku::MangaWithChapter { manga, chapter })
                    })
                    .take(12)
                    .collect();
                components.push(HomeComponent {
                    title: Some(name.into()),
                    subtitle: None,
                    value: HomeComponentValue::MangaChapterList {
                        entries,
                        listing: Some(listing),
                        page_size: Some(3),
                    },
                });
                continue;
            }
            by_title(&mut rows, order);
            if matches!(
                KIND,
                "lelscannet" | "scanr" | "chaostrad" | "manganova" | "furyosquad"
            ) && components.is_empty()
            {
                local = Some(rows.clone());
            }
            let entries = rows.into_iter().take(12).map(Into::into).collect();
            let listing = Some(listing);
            let value = if matches!(
                order,
                "note" | "views" | "score" | "rating" | "popular" | "popularity"
            ) {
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
        if components.is_empty() {
            let page = self.get_search_manga_list(None, 1, Vec::new())?;
            if page.entries.is_empty() {
                return Err(missing());
            }
            let listing = Some(Listing {
                id: "catalogue".into(),
                name: CAT.into(),
                ..Default::default()
            });
            let entries = page.entries.into_iter().take(12).map(Into::into).collect();
            components.push(HomeComponent {
                title: Some(CAT.into()),
                subtitle: None,
                value: HomeComponentValue::Scroller { entries, listing },
            });
        }
        Ok(HomeLayout { components })
    }
}
register_source!(Reader, ImageRequestProvider, Home, ListingProvider);
