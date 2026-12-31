#![no_std]
use aidoku::{Source, prelude::*};
use madara::{Impl, Madara, Params};

const BASE_URL: &str = "https://pantheon-scan.com";

struct FrenchMadara;

include!("../../../shared/madara_home.rs");
impl Impl for FrenchMadara {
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
