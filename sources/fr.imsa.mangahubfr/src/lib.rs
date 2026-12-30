#![no_std]
use aidoku::{Source, prelude::*};
use madara::{Impl, Madara, Params};

const BASE_URL: &str = "https://mangahub.fr";

struct FrenchMadara;

impl Impl for FrenchMadara {
    fn new() -> Self {
        Self
    }

    fn params(&self) -> Params {
        Params {
            base_url: BASE_URL.into(),
            use_new_chapter_endpoint: true,
            datetime_format: "d MMMM yyyy".into(),
            datetime_locale: "fr_FR".into(),
            chapter_selector: "li.wp-manga-chapter:not(.vip-permission)".into(),
            ..Default::default()
        }
    }
}

register_source!(
    Madara<FrenchMadara>,
    DeepLinkHandler,
    MigrationHandler,
    ImageRequestProvider
);
