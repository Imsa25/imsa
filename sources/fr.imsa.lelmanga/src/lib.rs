#![no_std]
use aidoku::{Source, prelude::*};
use mangathemesia::{Impl, MangaThemesia, Params};

const BASE_URL: &str = "https://www.lelmanga.com";

struct Lelmanga;

impl Impl for Lelmanga {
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
