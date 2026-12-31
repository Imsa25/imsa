use aidoku::{
    Home, HomeComponent, HomeComponentValue, HomeLayout, Listing, ListingProvider, alloc::vec,
};

fn selected<'a>(filters: &'a [FilterValue], key: &str) -> &'a str {
    filters
        .iter()
        .find_map(|f| match f {
            FilterValue::Select { id, value } if id == key => Some(value.as_str()),
            _ => None,
        })
        .unwrap_or("")
}

// Only send parameters understood by this site's catalogue.
fn params(filters: &[FilterValue], keys: &[&str]) -> String {
    let mut result = String::new();
    for &key in keys {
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
impl Home for Reader {
    fn get_home(&self) -> Result<HomeLayout> {
        let mut components = Vec::new();
        let mut local = None;
        for &(order, name) in shelves() {
            let listing = Listing {
                id: if order.is_empty() { "catalogue" } else { order }.into(),
                name: name.into(),
                ..Default::default()
            };
            let mut rows = if let Some(items) = local.take() {
                items
            } else {
                let Ok(page) = self.get_manga_list(listing.clone(), 1) else {
                    continue;
                };
                page.entries
            };
            if rows.is_empty() {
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
