#![no_std]
use aidoku::{PageContext, Result, Source, alloc::String, imports::net::Request, prelude::*};
use madara::{Impl, Madara, Params};

const BASE_URL: &str = "https://toonfr.com";

struct FrenchMadara;

impl Impl for FrenchMadara {
    fn new() -> Self {
        Self
    }

    fn get_image_request(
        &self,
        _: &Params,
        url: String,
        _: Option<PageContext>,
    ) -> Result<Request> {
        let url = url.replacen("http://toonfr.com/", "https://toonfr.com/", 1);
        Ok(Request::get(url)?.header("Referer", "https://toonfr.com/"))
    }

    fn params(&self) -> Params {
        Params {
            base_url: BASE_URL.into(),
            use_new_chapter_endpoint: true,
            datetime_format: "d MMMM yyyy".into(),
            datetime_locale: "fr_FR".into(),
            source_path: "webtoon".into(),
            details_title_selector: ".post-content h3,div.post-title h1".into(),
            details_status_selector: "div.summary-heading:contains(Statut) + div.summary-content"
                .into(),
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
