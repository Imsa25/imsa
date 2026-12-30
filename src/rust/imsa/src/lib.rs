#![no_std]
use aidoku::{
    error::Result,
    helpers::uri::encode_uri,
    prelude::*,
    std::{net::Request, String, Vec},
    Chapter, Filter, Manga, MangaPageResult, Page,
};

const BASE_URL: &str = "https://mangaskai.com";

#[get_manga_list]
fn get_manga_list(filters: Vec<Filter>, page: i32) -> Result<MangaPageResult> {
    let mut query = String::new();
    for filter in filters {
        if filter.kind == aidoku::FilterType::Title {
            query = filter.value.as_string()?.read();
        }
    }

    let url = if query.is_empty() {
        format!("{}/manga?page={}", BASE_URL, page)
    } else {
        format!("{}/search?q={}&page={}", BASE_URL, encode_uri(query), page)
    };

    let html = Request::get(&url).html()?;
    let mut entries = Vec::new();

    for item in html.select(".manga-item").array() {
        let el = item.as_node()?;
        let a = el.select("a");
        let id = a.attr("href").read();
        let title = a.attr("title").read();
        let cover = el.select("img").attr("src").read();

        entries.push(Manga {
            id,
            cover,
            title,
            ..Default::default()
        });
    }

    Ok(MangaPageResult {
        manga: entries,
        has_more: true,
    })
}

#[get_manga_details]
fn get_manga_details(id: String) -> Result<Manga> {
    let url = format!("{}{}", BASE_URL, id);
    let html = Request::get(&url).html()?;

    let title = html.select("h1").text().read();
    let cover = html.select(".cover img").attr("src").read();
    let description = html.select(".description").text().read();

    Ok(Manga {
        id,
        cover,
        title,
        description,
        url,
        ..Default::default()
    })
}

#[get_chapter_list]
fn get_chapter_list(id: String) -> Result<Vec<Chapter>> {
    let url = format!("{}{}", BASE_URL, id);
    let html = Request::get(&url).html()?;
    let mut chapters = Vec::new();

    for el in html.select(".chapter-list a").array() {
        let node = el.as_node()?;
        let ch_id = node.attr("href").read();
        let title = node.text().read();

        chapters.push(Chapter {
            id: ch_id.clone(),
            title,
            url: format!("{}{}", BASE_URL, ch_id),
            ..Default::default()
        });
    }

    Ok(chapters)
}

#[get_page_list]
fn get_page_list(_manga_id: String, chapter_id: String) -> Result<Vec<Page>> {
    let url = format!("{}{}", BASE_URL, chapter_id);
    let html = Request::get(&url).html()?;
    let mut pages = Vec::new();

    for (i, el) in html.select(".reader img").array().enumerate() {
        let img = el.as_node()?;
        let src = img.attr("data-src").read();
        let url = if src.is_empty() {
            img.attr("src").read()
        } else {
            src
        };

        pages.push(Page {
            index: i as i32,
            url,
            ..Default::default()
        });
    }

    Ok(pages)
}
