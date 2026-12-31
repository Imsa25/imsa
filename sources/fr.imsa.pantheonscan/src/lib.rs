#![no_std]
#[path = "../../../shared/v3.rs"]
mod v3;
use aidoku::{Source, prelude::*};
use madara::{Impl, Madara, Params};

const BASE_URL: &str = "https://pantheon-scan.com";

struct FrenchMadara;

include!("../../../shared/madara_home.rs");
struct Original;
impl Impl for Original {
    fn new() -> Self {
        Self
    }
    fn params(&self) -> Params {
        FrenchMadara.params()
    }
}
impl Impl for FrenchMadara {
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
        madara_home(self, params)
    }

    fn new() -> Self {
        Self
    }

    fn params(&self) -> Params {
        Params {
            base_url: BASE_URL.into(),
            use_new_chapter_endpoint: true,
            datetime_format: "d MMMM yyyy".into(),
            details_status_selector: "div.summary-heading:contains(Statut) + div, div.summary-heading:contains(Status) + div".into(),
            datetime_locale: "fr_FR".into(),
            ..Default::default()
        }
    }
}

register_source!(
    Madara<FrenchMadara>,
    Home,
    ListingProvider,
    DeepLinkHandler,
    MigrationHandler,
    ImageRequestProvider
);
