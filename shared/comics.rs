include!("common.rs");
fn image(e: Element) -> Option<String> {
    [
        "data-src",
        "data-lazy-src",
        "data-cfsrc",
        "data-manga-src",
        "src",
    ]
    .iter()
    .find_map(|attr| e.attr(attr).and_then(|s| absolute(&s)))
}
fn list(q: &str, p: i32, filters: &[FilterValue]) -> Result<MangaPageResult> {
    let enc = encode_uri_component(q);
    let order = selected(filters, "sort");
    let latest = order == "latest" && q.is_empty();
    let (mut path, card, anchor, title) = match KIND {
        "chaostrad" => (
            "/comics".into(),
            ".series-row",
            "a.btn-pill--series",
            "a.btn-pill--series",
        ),
        "furyosquad" => (
            "/mangas".into(),
            "#fs-tous .fs-card-body",
            ".fs-card-img-container a",
            ".fs-comic-title a",
        ),
        "scanvf" if latest => (
            format!("/latest-release?page={p}"),
            "div.manga-item",
            ".manga-heading a",
            ".manga-heading a",
        ),
        "lelscanvf" if latest => (
            format!("/?page={p}"),
            "section.ls-section:has(#ls-latest-title) .ls-card",
            "a.ls-cover",
            ".ls-title",
        ),
        "scanvf" => (
            format!("/manga-list?page={p}"),
            "div.media",
            ".media-heading a",
            ".media-heading a",
        ),
        "lelscanvf" => (
            format!("/manga?page={p}&title={enc}"),
            "div#card-real",
            "a",
            ".ls-title,.text-sm",
        ),
        "blackarmy" => (
            format!(
                "/radar/{}?r_search={enc}",
                if p > 1 {
                    format!("page/{p}/")
                } else {
                    String::new()
                }
            ),
            ".radar-card",
            "a.radar-cover-wrap",
            ".radar-manga-title",
        ),
        "solarisscans" => (
            format!("/manga/?q={enc}&catalog_page={p}"),
            ".sd-results .sd-work",
            ".sd-work__link",
            ".sd-work__content h3",
        ),
        "dassouscan" => (
            format!("/catalogue?q={enc}&page={p}"),
            "article.ap-rel",
            "a.ap-rel__title",
            "a.ap-rel__title",
        ),
        _ => return Err(missing()),
    };
    if KIND == "scanvf" && !q.is_empty() {
        let data: Value = fetch(&format!("/search?query={enc}"))?.json_owned()?;
        let items = data["suggestions"]
            .as_array()
            .or_else(|| data.as_array())
            .ok_or_else(missing)?;
        let entries = items
            .iter()
            .filter_map(|x| {
                let slug = x["data"].as_str()?;
                let key = absolute(slug)?;
                Some(Manga {
                    key: key.clone(),
                    url: Some(key),
                    title: x["value"].as_str()?.into(),
                    cover: absolute(&format!("/uploads/manga/{slug}/cover/cover_250x350.jpg")),
                    ..Default::default()
                })
            })
            .collect();
        return Ok(MangaPageResult {
            entries,
            has_next_page: false,
        });
    }
    match KIND {
        "scanvf" if !latest => path.push_str(&params(filters, &["cat"])),
        "lelscanvf" if !latest => path.push_str(&params(filters, &["genre[]", "type", "status"])),
        "dassouscan" => path.push_str(&params(filters, &["tri", "genre", "type", "status"])),
        _ => {}
    }
    let d = html(&path)?;
    let mut dates = Vec::new();
    let mut entries = Vec::new();
    for el in d.select(card).ok_or_else(missing)? {
        let Some(key) = el.select_first(anchor).and_then(|a| a.attr("abs:href")) else {
            continue;
        };
        let Some(name) = el
            .attr("data-title")
            .filter(|s| !s.is_empty())
            .or_else(|| text(&el, title))
        else {
            continue;
        };
        if matches!(KIND, "chaostrad" | "furyosquad")
            && !name.to_lowercase().contains(&q.to_lowercase())
        {
            continue;
        }
        if entries.iter().any(|m: &Manga| m.key == key) {
            continue;
        }
        if KIND == "chaostrad" {
            dates.push(
                el.attr("data-date")
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or_default(),
            );
        }
        let cover = if KIND == "scanvf" && latest {
            let slug = key.trim_end_matches('/').rsplit('/').next().unwrap_or("");
            absolute(&format!("/uploads/manga/{slug}/cover/cover_250x350.jpg"))
        } else {
            el.select_first("img").and_then(image)
        };
        entries.push(Manga {
            key: key.clone(),
            url: Some(key),
            title: name,
            cover,
            ..Default::default()
        })
    }
    if KIND == "chaostrad" && matches!(order, "recent" | "oldest") {
        let mut dated: Vec<_> = dates.into_iter().zip(entries).collect();
        dated.sort_by_key(|x| x.0);
        if order == "recent" {
            dated.reverse();
        }
        entries = dated.into_iter().map(|(_, m)| m).collect();
    }
    if matches!(KIND, "chaostrad" | "furyosquad") {
        by_title(&mut entries, order);
    }
    if entries.is_empty() && q.is_empty() && p == 1 && filters.is_empty() {
        return Err(missing());
    }
    let next = d
        .select_first(format!(
            "a[href*='page={}'],.radar-pagination a.next,.pagination a[rel=next]",
            p + 1
        ))
        .is_some();
    Ok(MangaPageResult {
        entries,
        has_next_page: next && !matches!(KIND, "chaostrad" | "furyosquad"),
    })
}
fn chapters(d: &Document) -> Result<Vec<Chapter>> {
    let sel = match KIND {
        "chaostrad" => "a.sl-card",
        "dassouscan" => {
            ".dsc-manga-chapter-block:not(:has(.dsc-ch-hl__access--premium)) a.dsc-manga-chapter-block__title-link:not(.is-locked)"
        }
        "lelscanvf" => "#chapters-list > a[href]",
        "scanvf" => "ul.chapters li:not(.btn) a[href]",
        "blackarmy" => "a.chapter-card:not(:has(.chapter-vip-badge))",
        "solarisscans" => "article.sw-chapter:not(.is-premium) a.sw-chapter__link",
        "furyosquad" => ".fs-chapter-list .element .title a",
        _ => return Err(missing()),
    };
    Ok(d.select(sel).ok_or_else(missing)?.filter_map(|a|{
 if a.has_class("is-locked") || a.has_class("locked") || a.attr("aria-disabled").as_deref()==Some("true") || a.select_first(".chapter-vip-badge,.fa-lock,.is-locked").is_some(){return None}
 let key=a.attr("abs:href")?;
 if !key.starts_with(SITE)||key.contains("/inscription/"){return None}
 let label=text(&a,".sl-card__number,.chapter-card-title,.sw-chapter__number,#item-title,.chapter-title").or_else(||if KIND=="lelscanvf"{text(&a,"span")}else{None}).or_else(||a.attr("title")).or_else(||a.text())?;
 let mut c=chapter(key,label);
 if KIND=="dassouscan" {
  c.date_uploaded=a.parent().and_then(|p|p.select_first("time[datetime]").or_else(||p.parent()?.select_first("time[datetime]")))
    .and_then(|t|t.attr("datetime")).and_then(|s|aidoku::imports::std::parse_date(s,"yyyy-MM-dd'T'HH:mm:ssXXX"));
 }
 Some(c)
 }).collect())
}
impl Source for Reader {
    fn new() -> Self {
        Self
    }
    fn get_search_manga_list(
        &self,
        q: Option<String>,
        p: i32,
        filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        list(q.unwrap_or_default().trim(), p, &filters)
    }
    fn get_manga_update(&self, mut m: Manga, details: bool, load: bool) -> Result<Manga> {
        let d = html(&m.key)?;
        if details {
            if let Some(cover) = d
                .select_first("meta[property='og:image']")
                .and_then(|e| e.attr("content"))
                .filter(|s| s.starts_with("https://") && !s.contains("logo"))
            {
                m.cover = Some(cover);
            }
            m.description=d.select_first(".sl-hero__desc,.dsc-mf__synopsis-text,#synopsis-content,.fs-comic-description,.sw-about__description,.well p,meta[property='og:description']").and_then(|a|a.attr("content").or_else(||a.text())).or(m.description);
        }
        if !load {
            return Ok(m);
        }
        let mut rows = chapters(&d)?;
        if KIND == "chaostrad"
            && rows.is_empty()
            && d.select_first(".page-container[data-src]").is_some()
        {
            rows.push(chapter(m.key.clone(), "One-shot".into()))
        }
        if KIND == "solarisscans"
            && let Some(start) = d
                .select_first("[data-next-chapters]")
                .and_then(|e| e.attr("data-next-chapters")?.parse::<u32>().ok())
            && let Some(work) = d
                .select_first("[data-work-id]")
                .and_then(|e| e.attr("data-work-id")?.parse::<u64>().ok())
        {
            for page in start..=100 {
                let data: Value = fetch(&format!(
                    "/wp-json/solaris/v2/works/{work}/chapters/render?q=&order=desc&page={page}"
                ))?
                .json_owned()?;
                let part = aidoku::imports::html::Html::parse_fragment_with_url(
                    data["html"].as_str().ok_or_else(missing)?,
                    SITE,
                )?;
                for c in chapters(&part)? {
                    if !rows.iter().any(|r| r.key == c.key) {
                        rows.push(c)
                    }
                }
                if u64::from(page) >= data["pages"].as_u64().unwrap_or_default() {
                    break;
                }
            }
        }
        if KIND == "lelscanvf" {
            let mut next = d.select_first("ul.pagination li:last-child a[href]");
            for _ in 0..100 {
                let Some(url) = next.and_then(|a| a.attr("abs:href")) else {
                    break;
                };
                let Ok(more) = html(&url) else {
                    if rows.is_empty() {
                        return Err(missing());
                    }
                    break;
                };
                let len = rows.len();
                for c in chapters(&more)? {
                    if !rows.iter().any(|x| x.key == c.key) {
                        rows.push(c)
                    }
                }
                if len == rows.len() {
                    break;
                }
                next = more.select_first("ul.pagination li:last-child a[href]");
            }
        }
        finish(m, rows)
    }
    fn get_page_list(&self, _: Manga, c: Chapter) -> Result<Vec<Page>> {
        if KIND == "blackarmy" {
            return black_army_pages(&c.key);
        }
        let sel = match KIND {
            "chaostrad" => ".page-container[data-src]",
            "dassouscan" => "#dsc-chapter-reader-content .dsc-chapter-strip-img",
            "scanvf" => "#all img.img-responsive",
            "lelscanvf" => "#chapter-container > img",
            "furyosquad" => ".fs-read img[id]",
            "solarisscans" => ".sr-page img",
            _ => return Err(missing()),
        };
        pages(
            html(&c.key)?
                .select(sel)
                .ok_or_else(missing)?
                .filter_map(image)
                .collect(),
        )
    }
}

fn black_army_pages(key: &str) -> Result<Vec<Page>> {
    let id = key
        .split_once("?p=")
        .and_then(|(_, v)| v.split('&').next()?.parse::<u64>().ok())
        .ok_or_else(missing)?;
    // The short permalink redirects to the chapter. Use that page as the form's origin.
    let page = fetch(key)?.header("Cache-Control", "no-cache").send()?;
    let referer = page
        .get_url()
        .filter(|u| u.starts_with(&format!("{SITE}/")))
        .unwrap_or_else(|| key.into());
    let raw = page.get_string()?;
    let token = raw.split_once("check_chapter")
        .and_then(|(_,s)|s.split_once("nonce"))
        .and_then(|(_,s)|s.split_once(','))
        .and_then(|(_,s)|s.trim().split(['\'', '"']).nth(1))
        .filter(|s|!s.is_empty() && s.chars().all(|c|c.is_ascii_alphanumeric() || c=='_' || c=='-'))
        .ok_or_else(||AidokuError::Message("Black Army — formulaire de lecture introuvable. Ouvre le chapitre dans la WebView pour vérifier sa disponibilité.".into()))?;
    let response = Request::post(format!("{SITE}/wp-admin/admin-ajax.php"))?
        .header("Referer", &referer)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "action=check_chapter&chapitre_id={id}&nonce={}",
            encode_uri_component(token)
        ))
        .send()?;
    let status = response.status_code();
    if status != 200 {
        return Err(AidokuError::Message(format!(
            "Black Army — lecteur indisponible (HTTP {status}, chapitre {id})."
        )));
    }
    let reader: Value = response.get_json_owned().map_err(|_| {
        AidokuError::Message(format!(
            "Black Army — réponse illisible pour le chapitre {id}."
        ))
    })?;
    if reader["data"]["locked"] == true {
        return Err(AidokuError::Message(
            "Black Army — ce chapitre est verrouillé sur le site.".into(),
        ));
    }
    let images = reader["data"]["images"]
        .as_array()
        .filter(|xs| !xs.is_empty() && reader["success"] != false)
        .ok_or_else(|| {
            AidokuError::Message(format!(
                "Black Army — aucune image disponible pour le chapitre {id}."
            ))
        })?;
    pages(
        images
            .iter()
            .map(|s| s.as_str().map(Into::into).ok_or_else(missing))
            .collect::<Result<Vec<String>>>()?,
    )
}
