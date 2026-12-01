//! Pins every shelf and tile lowering branch for hosts without `HomeFeatures::SHELVES`.

use ito_rs::{
    catalog,
    models::{
        HomeComponent, HomeComponentValue, HomeLayout, LinkValue, Listing, MediaEntry, anime,
        featured::HomeFeatures,
        manga, novel,
        shelf::{Shelf, ShelfItem, ShelfStyle, ShelfUpdate, Tile},
    },
};

fn manga_entry(key: &str, title: &str) -> manga::Manga {
    manga::Manga {
        key: key.into(),
        title: title.into(),
        authors: None,
        artist: None,
        description: None,
        tags: None,
        cover: None,
        url: None,
        status: manga::Status::Unknown,
        content_rating: manga::ContentRating::Safe,
        nsfw: 0,
        viewer: manga::Viewer::Default,
        chapters: None,
        catalog: None,
    }
}

fn anime_entry(key: &str, title: &str) -> anime::Anime {
    anime::Anime {
        key: key.into(),
        title: title.into(),
        studios: None,
        description: None,
        tags: None,
        cover: None,
        url: None,
        status: anime::Status::Unknown,
        content_rating: anime::ContentRating::Safe,
        nsfw: 0,
        episodes: None,
        seasons: None,
    }
}

fn novel_entry(key: &str, title: &str) -> novel::Novel {
    novel::Novel {
        key: key.into(),
        title: title.into(),
        authors: None,
        artist: None,
        description: None,
        tags: None,
        cover: None,
        url: None,
        status: novel::Status::Unknown,
        content_rating: novel::ContentRating::Safe,
        nsfw: 0,
        chapters: None,
        catalog: None,
    }
}

fn all_listing() -> Listing {
    Listing {
        id: "all".into(),
        name: "All".into(),
        kind: 0,
    }
}

fn listing_row(listing: &Option<Listing>) -> Option<(&str, &str, i32)> {
    listing
        .as_ref()
        .map(|listing| (listing.id.as_str(), listing.name.as_str(), listing.kind))
}

fn media_rows(entries: &[MediaEntry]) -> Vec<(&'static str, &str, &str)> {
    entries
        .iter()
        .map(|entry| match entry {
            MediaEntry::Manga(entry) => ("manga", entry.key.as_str(), entry.title.as_str()),
            MediaEntry::Anime(entry) => ("anime", entry.key.as_str(), entry.title.as_str()),
            MediaEntry::Novel(entry) => ("novel", entry.key.as_str(), entry.title.as_str()),
        })
        .collect()
}

fn link_label(value: &Option<LinkValue>) -> String {
    match value {
        Some(LinkValue::Url(url)) => format!("url:{url}"),
        Some(LinkValue::Manga(entry)) => format!("manga:{}", entry.key),
        Some(LinkValue::Anime(entry)) => format!("anime:{}", entry.key),
        Some(LinkValue::Novel(entry)) => format!("novel:{}", entry.key),
        Some(LinkValue::Listing(listing)) => format!("listing:{}", listing.id),
        Some(_) => panic!("unexpected link value: {value:?}"),
        None => "none".into(),
    }
}

/// Decorates every item so each lowering must drop the decoration without changing the entries.
fn decorated(entry: MediaEntry) -> ShelfItem {
    ShelfItem::new(entry)
        .rank(1)
        .rating(8.5)
        .update(ShelfUpdate::new().number(12.0).title("Chapter 12"))
        .banner("https://example.com/banner.jpg")
        .caption("New")
}

fn shelf(
    style: ShelfStyle,
    entries: Vec<MediaEntry>,
    listing: Option<Listing>,
) -> HomeComponentValue {
    let items = entries.into_iter().map(decorated).collect();
    let shelf = Shelf::new(style, items);
    HomeComponentValue::Shelf(match listing {
        Some(listing) => shelf.listing(listing),
        None => shelf,
    })
}

fn component(title: &str, value: HomeComponentValue) -> HomeComponent {
    HomeComponent {
        title: Some(title.into()),
        subtitle: None,
        value,
    }
}

/// Lowers for a host without shelves and checks the lowered layout is still valid for that host.
fn lower(components: Vec<HomeComponent>) -> Vec<HomeComponent> {
    let lowered = HomeLayout { components }.downgraded(HomeFeatures::NONE);
    assert!(
        catalog::validate_home(&lowered).is_ok(),
        "lowered layout must validate"
    );
    lowered.components
}

#[test]
fn ranked_manga_shelf_lowers_to_manga_list_with_listing() {
    let lowered = lower(vec![component(
        "Top",
        shelf(
            ShelfStyle::Ranked,
            vec![
                MediaEntry::Manga(manga_entry("m1", "Manga One")),
                MediaEntry::Manga(manga_entry("m2", "Manga Two")),
            ],
            Some(all_listing()),
        ),
    )]);
    assert_eq!(lowered.len(), 1);
    assert_eq!(lowered[0].title.as_deref(), Some("Top"));
    match &lowered[0].value {
        HomeComponentValue::MangaList(ranked, count, entries, listing) => {
            assert!(*ranked);
            assert_eq!(*count, None);
            assert_eq!(
                entries
                    .iter()
                    .map(|entry| (entry.key.as_str(), entry.title.as_str()))
                    .collect::<Vec<_>>(),
                [("m1", "Manga One"), ("m2", "Manga Two")]
            );
            assert_eq!(listing_row(listing), Some(("all", "All", 0)));
        }
        other => panic!("expected MangaList, got {other:?}"),
    }
}

#[test]
fn ranked_anime_shelf_lowers_to_anime_list_with_listing() {
    let lowered = lower(vec![component(
        "Top",
        shelf(
            ShelfStyle::Ranked,
            vec![
                MediaEntry::Anime(anime_entry("a1", "Anime One")),
                MediaEntry::Anime(anime_entry("a2", "Anime Two")),
            ],
            Some(all_listing()),
        ),
    )]);
    assert_eq!(lowered[0].title.as_deref(), Some("Top"));
    match &lowered[0].value {
        HomeComponentValue::AnimeList(ranked, count, entries, listing) => {
            assert!(*ranked);
            assert_eq!(*count, None);
            assert_eq!(
                entries
                    .iter()
                    .map(|entry| (entry.key.as_str(), entry.title.as_str()))
                    .collect::<Vec<_>>(),
                [("a1", "Anime One"), ("a2", "Anime Two")]
            );
            assert_eq!(listing_row(listing), Some(("all", "All", 0)));
        }
        other => panic!("expected AnimeList, got {other:?}"),
    }
}

#[test]
fn ranked_novel_shelf_lowers_to_novel_list_with_listing() {
    let lowered = lower(vec![component(
        "Top",
        shelf(
            ShelfStyle::Ranked,
            vec![
                MediaEntry::Novel(novel_entry("n1", "Novel One")),
                MediaEntry::Novel(novel_entry("n2", "Novel Two")),
            ],
            Some(all_listing()),
        ),
    )]);
    assert_eq!(lowered[0].title.as_deref(), Some("Top"));
    match &lowered[0].value {
        HomeComponentValue::NovelList(ranked, count, entries, listing) => {
            assert!(*ranked);
            assert_eq!(*count, None);
            assert_eq!(
                entries
                    .iter()
                    .map(|entry| (entry.key.as_str(), entry.title.as_str()))
                    .collect::<Vec<_>>(),
                [("n1", "Novel One"), ("n2", "Novel Two")]
            );
            assert_eq!(listing_row(listing), Some(("all", "All", 0)));
        }
        other => panic!("expected NovelList, got {other:?}"),
    }
}

#[test]
fn ranked_mixed_kind_shelf_lowers_to_media_list_keeping_order_and_listing() {
    for with_listing in [false, true] {
        let listing = with_listing.then(all_listing);
        let lowered = lower(vec![component(
            "Mixed",
            shelf(
                ShelfStyle::Ranked,
                vec![
                    MediaEntry::Novel(novel_entry("n1", "Novel One")),
                    MediaEntry::Manga(manga_entry("m1", "Manga One")),
                    MediaEntry::Anime(anime_entry("a1", "Anime One")),
                ],
                listing,
            ),
        )]);
        match &lowered[0].value {
            HomeComponentValue::MediaList(ranked, count, entries, actual) => {
                assert!(*ranked, "with_listing={with_listing}");
                assert_eq!(*count, None, "with_listing={with_listing}");
                assert_eq!(
                    media_rows(entries),
                    [
                        ("novel", "n1", "Novel One"),
                        ("manga", "m1", "Manga One"),
                        ("anime", "a1", "Anime One"),
                    ],
                    "with_listing={with_listing}"
                );
                assert_eq!(
                    listing_row(actual),
                    with_listing.then_some(("all", "All", 0)),
                    "with_listing={with_listing}"
                );
            }
            other => panic!("expected MediaList, got {other:?}"),
        }
    }
}

#[test]
fn posters_updates_and_wide_single_manga_shelves_lower_to_scroller() {
    for style in [ShelfStyle::Posters, ShelfStyle::Updates, ShelfStyle::Wide] {
        let lowered = lower(vec![component(
            "Row",
            shelf(
                style,
                vec![
                    MediaEntry::Manga(manga_entry("m1", "Manga One")),
                    MediaEntry::Manga(manga_entry("m2", "Manga Two")),
                ],
                Some(all_listing()),
            ),
        )]);
        assert_eq!(lowered[0].title.as_deref(), Some("Row"));
        match &lowered[0].value {
            HomeComponentValue::Scroller(entries, listing) => {
                assert_eq!(
                    entries
                        .iter()
                        .map(|entry| (entry.key.as_str(), entry.title.as_str()))
                        .collect::<Vec<_>>(),
                    [("m1", "Manga One"), ("m2", "Manga Two")],
                    "{style:?}"
                );
                assert_eq!(listing_row(listing), Some(("all", "All", 0)), "{style:?}");
            }
            other => panic!("{style:?}: expected Scroller, got {other:?}"),
        }
    }
}

#[test]
fn posters_updates_and_wide_single_anime_shelves_lower_to_anime_scroller() {
    for style in [ShelfStyle::Posters, ShelfStyle::Updates, ShelfStyle::Wide] {
        let lowered = lower(vec![component(
            "Row",
            shelf(
                style,
                vec![
                    MediaEntry::Anime(anime_entry("a1", "Anime One")),
                    MediaEntry::Anime(anime_entry("a2", "Anime Two")),
                ],
                Some(all_listing()),
            ),
        )]);
        assert_eq!(lowered[0].title.as_deref(), Some("Row"));
        match &lowered[0].value {
            HomeComponentValue::AnimeScroller(entries, listing) => {
                assert_eq!(
                    entries
                        .iter()
                        .map(|entry| (entry.key.as_str(), entry.title.as_str()))
                        .collect::<Vec<_>>(),
                    [("a1", "Anime One"), ("a2", "Anime Two")],
                    "{style:?}"
                );
                assert_eq!(listing_row(listing), Some(("all", "All", 0)), "{style:?}");
            }
            other => panic!("{style:?}: expected AnimeScroller, got {other:?}"),
        }
    }
}

#[test]
fn posters_updates_and_wide_single_novel_shelves_lower_to_novel_scroller() {
    for style in [ShelfStyle::Posters, ShelfStyle::Updates, ShelfStyle::Wide] {
        let lowered = lower(vec![component(
            "Row",
            shelf(
                style,
                vec![
                    MediaEntry::Novel(novel_entry("n1", "Novel One")),
                    MediaEntry::Novel(novel_entry("n2", "Novel Two")),
                ],
                Some(all_listing()),
            ),
        )]);
        assert_eq!(lowered[0].title.as_deref(), Some("Row"));
        match &lowered[0].value {
            HomeComponentValue::NovelScroller(entries, listing) => {
                assert_eq!(
                    entries
                        .iter()
                        .map(|entry| (entry.key.as_str(), entry.title.as_str()))
                        .collect::<Vec<_>>(),
                    [("n1", "Novel One"), ("n2", "Novel Two")],
                    "{style:?}"
                );
                assert_eq!(listing_row(listing), Some(("all", "All", 0)), "{style:?}");
            }
            other => panic!("{style:?}: expected NovelScroller, got {other:?}"),
        }
    }
}

#[test]
fn posters_updates_and_wide_mixed_kind_shelves_lower_to_media_scroller() {
    for style in [ShelfStyle::Posters, ShelfStyle::Updates, ShelfStyle::Wide] {
        for with_listing in [false, true] {
            let listing = with_listing.then(all_listing);
            let lowered = lower(vec![component(
                "Mixed",
                shelf(
                    style,
                    vec![
                        MediaEntry::Manga(manga_entry("m1", "Manga One")),
                        MediaEntry::Anime(anime_entry("a1", "Anime One")),
                        MediaEntry::Novel(novel_entry("n1", "Novel One")),
                    ],
                    listing,
                ),
            )]);
            match &lowered[0].value {
                HomeComponentValue::MediaScroller(entries, actual) => {
                    assert_eq!(
                        media_rows(entries),
                        [
                            ("manga", "m1", "Manga One"),
                            ("anime", "a1", "Anime One"),
                            ("novel", "n1", "Novel One"),
                        ],
                        "{style:?} with_listing={with_listing}"
                    );
                    assert_eq!(
                        listing_row(actual),
                        with_listing.then_some(("all", "All", 0)),
                        "{style:?} with_listing={with_listing}"
                    );
                }
                other => panic!("{style:?}: expected MediaScroller, got {other:?}"),
            }
        }
    }
}

#[test]
fn tiles_lower_to_links_in_order_with_every_value_kind() {
    let tiles = vec![
        Tile::new("Site", LinkValue::Url("https://example.com/home".into()))
            .image("https://example.com/site.png")
            .accent(0x00ff00),
        Tile::new("Read", LinkValue::Manga(manga_entry("m1", "Manga One"))),
        Tile::new("Watch", LinkValue::Anime(anime_entry("a1", "Anime One"))),
        Tile::new("Novel", LinkValue::Novel(novel_entry("n1", "Novel One"))),
        Tile::new("All", LinkValue::Listing(all_listing())),
    ];
    let lowered = lower(vec![component("Quick", HomeComponentValue::Tiles(tiles))]);
    assert_eq!(lowered.len(), 1);
    assert_eq!(lowered[0].title.as_deref(), Some("Quick"));
    let HomeComponentValue::Links(links) = &lowered[0].value else {
        panic!("expected Links, got {:?}", lowered[0].value)
    };
    let rows: Vec<(&str, String)> = links
        .iter()
        .map(|link| (link.title.as_str(), link_label(&link.value)))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("Site", "url:https://example.com/home".to_string()),
            ("Read", "manga:m1".to_string()),
            ("Watch", "anime:a1".to_string()),
            ("Novel", "novel:n1".to_string()),
            ("All", "listing:all".to_string()),
        ]
    );
}

#[test]
fn empty_shelves_and_tiles_are_dropped_and_other_components_keep_order() {
    let lowered = lower(vec![
        component(
            "Empty posters",
            shelf(ShelfStyle::Posters, Vec::new(), None),
        ),
        component(
            "Empty ranked",
            shelf(ShelfStyle::Ranked, Vec::new(), Some(all_listing())),
        ),
        component("Empty tiles", HomeComponentValue::Tiles(Vec::new())),
        component(
            "Links",
            HomeComponentValue::Tiles(vec![Tile::new(
                "Site",
                LinkValue::Url("https://example.com".into()),
            )]),
        ),
        component(
            "Wide",
            shelf(
                ShelfStyle::Wide,
                vec![MediaEntry::Anime(anime_entry("a1", "Anime One"))],
                None,
            ),
        ),
    ]);
    let titles: Vec<Option<&str>> = lowered
        .iter()
        .map(|component| component.title.as_deref())
        .collect();
    assert_eq!(titles, [Some("Links"), Some("Wide")]);
    match &lowered[0].value {
        HomeComponentValue::Links(links) => {
            assert_eq!(links.len(), 1);
            assert_eq!(links[0].title, "Site");
        }
        other => panic!("expected Links, got {other:?}"),
    }
    match &lowered[1].value {
        HomeComponentValue::AnimeScroller(entries, None) => assert_eq!(
            entries
                .iter()
                .map(|entry| (entry.key.as_str(), entry.title.as_str()))
                .collect::<Vec<_>>(),
            [("a1", "Anime One")]
        ),
        other => panic!("expected AnimeScroller without listing, got {other:?}"),
    }
}

#[test]
fn host_with_shelves_receives_shelves_and_tiles_unchanged() {
    let layout = HomeLayout {
        components: vec![
            component(
                "Ranked",
                shelf(
                    ShelfStyle::Ranked,
                    vec![
                        MediaEntry::Manga(manga_entry("m1", "Manga One")),
                        MediaEntry::Anime(anime_entry("a1", "Anime One")),
                    ],
                    Some(all_listing()),
                ),
            ),
            component(
                "Posters",
                shelf(
                    ShelfStyle::Posters,
                    vec![MediaEntry::Novel(novel_entry("n1", "Novel One"))],
                    None,
                ),
            ),
            component(
                "Tiles",
                HomeComponentValue::Tiles(vec![Tile::new(
                    "Site",
                    LinkValue::Url("https://example.com".into()),
                )]),
            ),
            component("Empty shelf", shelf(ShelfStyle::Posters, Vec::new(), None)),
            component("Empty tiles", HomeComponentValue::Tiles(Vec::new())),
        ],
    };
    let wire = ito_rs::postcard::to_allocvec(&layout).expect("encode layout");
    // Bit 0 is FEATURED and bit 1 is SHELVES: both hosts below advertise shelves.
    for host in [HomeFeatures::SHELVES, HomeFeatures::from_bits_retain(0b11)] {
        let lowered = layout.clone().downgraded(host);
        assert_eq!(lowered.components.len(), 5, "{host:?}");
        assert_eq!(
            ito_rs::postcard::to_allocvec(&lowered).expect("encode lowered layout"),
            wire,
            "{host:?}"
        );
    }
}
