fn madara_home(source: &impl Impl, params: &Params) -> aidoku::Result<aidoku::HomeLayout> {
    use aidoku::{HomeComponent, HomeComponentValue, HomeLayout, Listing, alloc::Vec};
    let mut components = Vec::new();
    for (id, name) in [
        ("latest", "Dernières sorties"),
        ("views", "Les plus lus"),
        ("new-manga", "Nouvelles séries"),
        ("rating", "Meilleures notes"),
    ] {
        let listing = Listing {
            id: id.into(),
            name: name.into(),
            ..Default::default()
        };
        let page = match source.get_manga_list(params, listing.clone(), 1) {
            Ok(page) if !page.entries.is_empty() => page,
            _ => continue,
        };
        let entries = page.entries.into_iter().take(12).map(Into::into).collect();
        components.push(HomeComponent {
            title: Some(name.into()),
            subtitle: None,
            value: if matches!(id, "views" | "rating") {
                HomeComponentValue::MangaList {
                    entries,
                    listing: Some(listing),
                    ranking: true,
                    page_size: Some(3),
                }
            } else {
                HomeComponentValue::Scroller {
                    entries,
                    listing: Some(listing),
                }
            },
        });
    }
    if components.is_empty() {
        let page = source.get_search_manga_list(params, None, 1, Vec::new())?;
        if page.entries.is_empty() {
            bail!("Catalogue indisponible")
        }
        let entries = page.entries.into_iter().take(12).map(Into::into).collect();
        components.push(HomeComponent {
            title: Some("Catalogue".into()),
            subtitle: None,
            value: HomeComponentValue::Scroller {
                entries,
                listing: None,
            },
        });
    }
    Ok(HomeLayout { components })
}
