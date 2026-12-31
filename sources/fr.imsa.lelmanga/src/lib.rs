#![no_std]
#[path = "../../../shared/v3.rs"]
mod v3;
use aidoku::{Source, prelude::*};
use mangathemesia::{Impl, MangaThemesia, Params};

const BASE_URL: &str = "https://www.lelmanga.com";

struct Lelmanga;

struct Original;
impl Impl for Original {
    fn new() -> Self {
        Self
    }
    fn params(&self) -> Params {
        Lelmanga.params()
    }
}

impl Impl for Lelmanga {
    fn get_manga_update(
        &self,
        params: &Params,
        manga: aidoku::Manga,
        details: bool,
        load: bool,
    ) -> aidoku::Result<aidoku::Manga> {
        let mut m = Original.get_manga_update(params, manga, details, load)?;
        if load && let Some(chapters) = &mut m.chapters {
            v3::clean(chapters);
        }
        Ok(m)
    }

    fn get_home(&self, params: &Params) -> aidoku::Result<aidoku::HomeLayout> {
        use aidoku::{
            FilterValue, HomeComponent, HomeComponentValue, HomeLayout,
            alloc::{Vec, vec},
        };
        let mut layout = Original.get_home(params).unwrap_or(HomeLayout {
            components: Vec::new(),
        });
        for section in &mut layout.components {
            if section.title.as_deref() == Some("Popular Today") {
                section.title = Some("Populaires aujourd’hui".into());
            }
        }
        for (order, title) in [
            ("popular", "Les plus lus"),
            ("latest", "Nouvelles séries"),
            ("completed", "Séries terminées"),
        ] {
            let filters = vec![FilterValue::Select {
                id: if order == "completed" {
                    "status"
                } else {
                    "order"
                }
                .into(),
                value: order.into(),
            }];
            let Ok(page) = self.get_search_manga_list(params, None, 1, filters) else {
                continue;
            };
            if page.entries.is_empty() {
                continue;
            }
            let entries = page.entries.into_iter().take(12).map(Into::into).collect();
            let value = if order == "popular" {
                HomeComponentValue::MangaList {
                    ranking: true,
                    page_size: Some(3),
                    entries,
                    listing: None,
                }
            } else {
                HomeComponentValue::Scroller {
                    entries,
                    listing: None,
                }
            };
            layout.components.push(HomeComponent {
                title: Some(title.into()),
                subtitle: None,
                value,
            });
        }
        if layout.components.is_empty() {
            bail!("Accueil indisponible")
        }
        Ok(layout)
    }

    fn new() -> Self {
        Self
    }

    fn params(&self) -> Params {
        Params {
            base_url: BASE_URL.into(),
            series_artist_selector: ".imptdt:contains(Artiste) i".into(),
            date_format: "d MMMM yyyy".into(),
            date_locale: "fr_FR".into(),
            ..Default::default()
        }
    }
}

register_source!(
    MangaThemesia<Lelmanga>,
    Home,
    ImageRequestProvider,
    DeepLinkHandler
);
