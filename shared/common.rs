use aidoku::{
    AidokuError, Chapter, FilterValue, ImageRequestProvider, Manga, MangaPageResult, Page,
    PageContent, PageContext, Result, Source,
    alloc::{String, Vec},
    helpers::uri::encode_uri_component,
    imports::{
        html::{Document, Element},
        net::Request,
    },
    prelude::*,
};
use serde_json::Value;
struct Reader;
fn missing() -> AidokuError {
    AidokuError::Message("Contenu indisponible sur ce site".into())
}
fn absolute(path: &str) -> Option<String> {
    let s = path.trim().replace(' ', "%20");
    if s.starts_with("https://") {
        Some(s)
    } else if s.starts_with("//") {
        Some(format!("https:{s}"))
    } else if s.is_empty() || s.contains(':') {
        None
    } else {
        Some(format!("{SITE}/{}", s.trim_start_matches('/')))
    }
}
fn fetch(path: &str) -> Result<Request> {
    let url = absolute(path)
        .filter(|s| s.starts_with(&format!("{SITE}/")))
        .ok_or_else(missing)?;
    Ok(Request::get(url)?
        .header("Referer", &format!("{SITE}/"))
        .header("Accept-Language", "fr-FR"))
}
fn html(path: &str) -> Result<Document> {
    Ok(v3::read(|| fetch(path))?.get_html()?)
}
fn text(el: &Element, sel: &str) -> Option<String> {
    el.select_first(sel)?.text().filter(|x| !x.is_empty())
}
fn chapter(key: String, label: String) -> Chapter {
    let number = label.split_whitespace().rev().find_map(|s| {
        s.trim_start_matches('#')
            .replace(',', ".")
            .parse::<f32>()
            .ok()
    });
    Chapter {
        url: Some(key.clone()),
        key,
        title: Some(label),
        chapter_number: number,
        ..Default::default()
    }
}
fn finish(mut m: Manga, mut rows: Vec<Chapter>) -> Result<Manga> {
    v3::clean(&mut rows);
    if rows.is_empty() {
        return Err(missing());
    }
    if rows.iter().all(|c| c.chapter_number.is_some()) {
        rows.sort_by(|a, b| {
            b.chapter_number
                .partial_cmp(&a.chapter_number)
                .unwrap_or(core::cmp::Ordering::Equal)
        })
    }
    m.chapters = Some(rows);
    Ok(m)
}
fn pages(urls: Vec<String>) -> Result<Vec<Page>> {
    if urls.is_empty() {
        return Err(missing());
    }
    urls.iter()
        .map(|s| {
            Ok(Page {
                content: PageContent::url(absolute(s).ok_or_else(missing)?),
                ..Default::default()
            })
        })
        .collect()
}
impl ImageRequestProvider for Reader {
    fn get_image_request(&self, url: String, _: Option<PageContext>) -> Result<Request> {
        Ok(Request::get(url)?.header("Referer", &format!("{SITE}/")))
    }
}
mod v3 {
    include!("v3.rs");
}
include!("discovery.rs");
