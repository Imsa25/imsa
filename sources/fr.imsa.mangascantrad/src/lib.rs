#![no_std]
use aidoku::{
    Chapter, Manga, Page, PageContent, Result, Source, alloc::Vec, imports::net::Request,
    prelude::*,
};
use madara::{Impl, Madara, Params};

const BASE_URL: &str = "https://manga-scantrad.com";

struct MangaScantrad;

include!("../../../shared/madara_home.rs");
impl Impl for MangaScantrad {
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
    fn get_page_list(&self, params: &Params, _: Manga, c: Chapter) -> Result<Vec<Page>> {
        let url = format!("{}{}{}", BASE_URL, c.key, params.chapter_url_suffix);
        let d = Request::get(url)?.header("Referer", BASE_URL).html()?;
        let pages: Vec<_> = d
            .select(".reading-content img[data-mst-reader-src], .reading-content .page-break img")
            .ok_or(error!("Lecteur introuvable"))?
            .filter_map(|img| {
                let url = ["abs:data-mst-reader-src", "abs:data-src", "abs:src"]
                    .iter()
                    .find_map(|k| img.attr(k).filter(|v| v.starts_with("https://")))?;
                Some(Page {
                    content: PageContent::url(url),
                    ..Default::default()
                })
            })
            .collect();
        if pages.is_empty() {
            bail!("Chapitre indisponible")
        }
        Ok(pages)
    }
}

register_source!(
    Madara<MangaScantrad>,
    Home,
    ListingProvider,
    DeepLinkHandler,
    MigrationHandler,
    ImageRequestProvider
);
