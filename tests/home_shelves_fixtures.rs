//! Checks the separately pinned shelf wire fixture and old-host behavior.

use ito_rs::{
    catalog::{self, Rule},
    models::{
        CatalogCompleteness, CatalogScope, Chapter, ChapterCatalog, ContentKind, HomeComponent,
        HomeComponentValue, HomeLayout, Link, LinkValue, Listing, MediaEntry,
        featured::{Featured, FeaturedItem, HomeFeatures},
        manga::{ContentRating, Manga, Status, Viewer},
        novel::{self, Novel},
        shelf::{Shelf, ShelfItem, ShelfStyle, Tile},
    },
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../fixtures/home-shelves-v1.json"))
        .expect("valid shelves fixture JSON")
}

fn bytes(value: &Value) -> Vec<u8> {
    hex::decode(value.as_str().expect("hex string")).expect("valid fixture hex")
}

fn decode_exact<T: Serialize + DeserializeOwned>(wire: &[u8], name: &str) -> T {
    let value: T =
        ito_rs::postcard::from_bytes(wire).unwrap_or_else(|error| panic!("{name}: {error}"));
    assert_eq!(
        ito_rs::postcard::to_allocvec(&value).expect("encode fixture value"),
        wire,
        "{name}"
    );
    value
}

fn verdict(result: Result<(), catalog::Violation>) -> String {
    result.map_or_else(
        |error| format!("violation:{}", error.rule.code()),
        |_| "ok".into(),
    )
}

#[test]
fn fixture_wire_cases_round_trip_and_validate() {
    for case in fixture()["wire"].as_array().expect("wire cases") {
        let name = case["name"].as_str().expect("case name");
        let wire = bytes(&case["hex"]);
        let value: HomeComponentValue =
            ito_rs::postcard::from_bytes(&wire).unwrap_or_else(|error| panic!("{name}: {error}"));
        let canonical = case.get("canonicalHex").map(bytes);
        assert_eq!(
            ito_rs::postcard::to_allocvec(&value).expect("encode fixture value"),
            canonical.as_deref().unwrap_or(&wire),
            "{name}"
        );
        assert_eq!(
            wire[0],
            case["variant"].as_u64().expect("variant") as u8,
            "{name}"
        );
        let layout = HomeLayout {
            components: vec![HomeComponent {
                title: None,
                subtitle: None,
                value,
            }],
        };
        assert_eq!(
            verdict(catalog::validate_home(&layout)),
            case["expect"].as_str().expect("verdict"),
            "{name}"
        );
    }
}

#[test]
fn fixture_codes_are_registered_and_have_first_violation_cases() {
    let fixture = fixture();
    let pinned: Vec<&str> = fixture["wire"]
        .as_array()
        .expect("wire cases")
        .iter()
        .filter_map(|case| case["expect"].as_str()?.strip_prefix("violation:"))
        .collect();
    for code in fixture["codes"].as_array().expect("rule codes") {
        let code = code.as_str().expect("rule code");
        assert!(
            Rule::ALL.iter().any(|rule| rule.code() == code),
            "{code} is registered"
        );
        assert!(pinned.contains(&code), "{code} has a fixture violation");
    }
}

#[test]
fn fixture_downgrades_pin_decoration_loss_and_listing_shape() {
    for case in fixture()["downgrade"].as_array().expect("downgrade cases") {
        let name = case["name"].as_str().expect("case name");
        let input: HomeLayout = decode_exact(&bytes(&case["input"]), name);
        let expected = bytes(&case["output"]);
        let features =
            HomeFeatures::from_bits_retain(case["features"].as_u64().expect("bits") as u32);
        let actual = ito_rs::postcard::to_allocvec(&input.downgraded(features))
            .expect("encode lowered layout");
        assert_eq!(actual, expected, "{name}");
    }
}

fn manga(key: &str) -> Manga {
    Manga {
        key: key.into(),
        title: key.into(),
        authors: None,
        artist: None,
        description: None,
        tags: None,
        cover: None,
        url: None,
        status: Status::Unknown,
        content_rating: ContentRating::Safe,
        nsfw: 0,
        viewer: Viewer::Default,
        chapters: None,
        catalog: None,
    }
}

fn anime(key: &str) -> ito_rs::models::anime::Anime {
    ito_rs::models::anime::Anime {
        key: key.into(),
        title: key.into(),
        studios: None,
        description: None,
        tags: None,
        cover: None,
        url: None,
        status: ito_rs::models::anime::Status::Unknown,
        content_rating: ito_rs::models::anime::ContentRating::Safe,
        nsfw: 0,
        episodes: None,
        seasons: None,
    }
}

#[test]
fn capability_bits_lower_independently_and_unknown_bits_are_ignored() {
    let home = HomeLayout {
        components: vec![
            HomeComponent {
                title: None,
                subtitle: None,
                value: HomeComponentValue::Featured(Featured::new(vec![FeaturedItem::new(
                    MediaEntry::Manga(manga("f")),
                )])),
            },
            HomeComponent {
                title: None,
                subtitle: None,
                value: HomeComponentValue::Tiles(vec![Tile::new(
                    "x",
                    LinkValue::Url("https://a.co".into()),
                )]),
            },
        ],
    };
    for (bits, featured_native, shelves_native) in [
        (0, false, false),
        (1, true, false),
        (2, false, true),
        (3, true, true),
        (0x8000_0000, false, false),
    ] {
        let lowered = home
            .clone()
            .downgraded(HomeFeatures::from_bits_retain(bits));
        assert_eq!(
            matches!(
                &lowered.components[0].value,
                HomeComponentValue::Featured(_)
            ),
            featured_native,
            "bits {bits}"
        );
        assert_eq!(
            matches!(&lowered.components[1].value, HomeComponentValue::Tiles(_)),
            shelves_native,
            "bits {bits}"
        );
    }
}

#[test]
fn builders_discard_invalid_decoration_and_empty_updates() {
    let item = ShelfItem::new(MediaEntry::Manga(manga("m")))
        .rank(0)
        .rating(f64::NAN)
        .banner("file:///bad")
        .caption("")
        .update(
            ito_rs::models::shelf::ShelfUpdate::new()
                .number(f64::INFINITY)
                .title(""),
        );
    assert!(item.rank.is_none());
    assert!(item.rating.is_none());
    assert!(item.banner.is_none());
    assert!(item.caption.is_none());
    assert!(item.updates.is_empty());
    let capped = (0..6).fold(ShelfItem::new(MediaEntry::Manga(manga("m"))), |item, n| {
        item.update(
            ito_rs::models::shelf::ShelfUpdate::new()
                .number(f64::from(6 - n))
                .locked(n == 0),
        )
    });
    assert_eq!(capped.updates.len(), catalog::MAX_SHELF_UPDATES);
    assert_eq!(capped.updates[0].number, Some(6.0));
    assert!(capped.updates[0].locked);
    assert!(!capped.updates[1].locked);
    assert_eq!(capped.updates[3].number, Some(3.0));
    let tile = Tile::new("tile", LinkValue::Url("https://a.co".into()))
        .image("javascript:bad")
        .accent(0x1_000000);
    assert!(tile.image.is_none());
    assert!(tile.accent.is_none());
}

#[test]
fn malformed_public_models_fail_strict_validation() {
    let empty = HomeLayout {
        components: vec![HomeComponent {
            title: None,
            subtitle: None,
            value: HomeComponentValue::Shelf(Shelf::new(ShelfStyle::Ranked, vec![])),
        }],
    };
    assert_eq!(
        verdict(catalog::validate_home(&empty)),
        "violation:count.shelf_items"
    );
    let bad_tile = Tile::new("", LinkValue::Url("file:///x".into())).accent(0x1_000000);
    let bad_tile = HomeLayout {
        components: vec![HomeComponent {
            title: None,
            subtitle: None,
            value: HomeComponentValue::Tiles(vec![bad_tile]),
        }],
    };
    assert_eq!(
        verdict(catalog::validate_home(&bad_tile)),
        "violation:length.text"
    );
    let mut bad_update = ShelfItem::new(MediaEntry::Manga(manga("m")));
    bad_update.updates = vec![ito_rs::models::shelf::ShelfUpdate::new()];
    let invalid = HomeLayout {
        components: vec![HomeComponent {
            title: None,
            subtitle: None,
            value: HomeComponentValue::Shelf(Shelf::new(ShelfStyle::Updates, vec![bad_update])),
        }],
    };
    assert_eq!(
        verdict(catalog::validate_home(&invalid)),
        "violation:number.range"
    );
}

#[test]
fn carried_catalog_errors_survive_tile_lowering_for_every_host_mask() {
    let catalog = Some(ChapterCatalog {
        scope: CatalogScope::Visible,
        completeness: CatalogCompleteness::Complete,
    });
    for (chapters, expected) in [
        (
            Some(vec![
                Chapter::new("same", ContentKind::Text),
                Chapter::new("same", ContentKind::Text),
            ]),
            Rule::DuplicateKey,
        ),
        (
            Some(vec![Chapter {
                chapter: Some(f64::INFINITY),
                ..Chapter::new("chapter", ContentKind::Text)
            }]),
            Rule::NumberRange,
        ),
        (None, Rule::CatalogWithoutChapters),
    ] {
        let mut manga = manga("m");
        manga.chapters = chapters.clone();
        manga.catalog = catalog;
        let novel = Novel {
            key: "n".into(),
            title: "N".into(),
            authors: None,
            artist: None,
            description: None,
            tags: None,
            cover: None,
            url: None,
            status: novel::Status::Unknown,
            content_rating: novel::ContentRating::Safe,
            nsfw: 0,
            chapters,
            catalog,
        };
        for value in [LinkValue::Manga(manga), LinkValue::Novel(novel)] {
            let home = HomeLayout {
                components: vec![HomeComponent {
                    title: None,
                    subtitle: None,
                    value: HomeComponentValue::Tiles(vec![Tile::new("Open", value.clone())]),
                }],
            };
            for bits in 0..=3 {
                let lowered = home
                    .clone()
                    .downgraded(HomeFeatures::from_bits_retain(bits));
                assert_eq!(
                    catalog::validate_home(&lowered).unwrap_err().rule,
                    expected,
                    "host mask {bits}, destination {value:?}"
                );
            }
            let legacy = HomeLayout {
                components: vec![HomeComponent {
                    title: None,
                    subtitle: None,
                    value: HomeComponentValue::Links(vec![Link {
                        title: String::new(),
                        value: Some(value),
                    }]),
                }],
            };
            assert_eq!(catalog::validate_home(&legacy).unwrap_err().rule, expected);
        }
    }
}

#[test]
fn legacy_links_tolerate_absent_values_labels_and_non_web_urls() {
    let home = HomeLayout {
        components: vec![HomeComponent {
            title: None,
            subtitle: None,
            value: HomeComponentValue::Links(vec![
                Link {
                    title: String::new(),
                    value: None,
                },
                Link {
                    title: "x".repeat(catalog::MAX_SHELF_TEXT_BYTES + 1),
                    value: Some(LinkValue::Url("file:///legacy".into())),
                },
                Link {
                    title: String::new(),
                    value: Some(LinkValue::Url(String::new())),
                },
            ]),
        }],
    };
    assert_eq!(verdict(catalog::validate_home(&home)), "ok");
}

#[test]
fn ranked_lowering_preserves_listing_entries_and_drops_decoration() {
    let listing = Listing {
        id: "all".into(),
        name: "All".into(),
        kind: 0,
    };
    let shelf = Shelf::new(
        ShelfStyle::Ranked,
        vec![
            ShelfItem::new(MediaEntry::Manga(manga("same")))
                .rank(1)
                .rating(8.5)
                .update(ito_rs::models::shelf::ShelfUpdate::new().title("Latest"))
                .banner("https://a.co/banner")
                .caption("fresh"),
            ShelfItem::new(MediaEntry::Anime(anime("same"))),
        ],
    )
    .listing(listing);
    let home = HomeLayout {
        components: vec![HomeComponent {
            title: Some("Top".into()),
            subtitle: None,
            value: HomeComponentValue::Shelf(shelf),
        }],
    };
    let lowered = home.downgraded(HomeFeatures::NONE);
    assert!(
        matches!(&lowered.components[0].value, HomeComponentValue::MediaList(true, None, entries, Some(listing)) if entries.len() == 2 && entries[0].key() == "same" && entries[1].key() == "same" && listing.id == "all")
    );
    assert_eq!(lowered.components[0].title.as_deref(), Some("Top"));
    let distinct = HomeLayout {
        components: vec![HomeComponent {
            title: None,
            subtitle: None,
            value: HomeComponentValue::Shelf(Shelf::new(
                ShelfStyle::Posters,
                vec![
                    ShelfItem::new(MediaEntry::Manga(manga("same"))),
                    ShelfItem::new(MediaEntry::Anime(anime("same"))),
                ],
            )),
        }],
    };
    assert_eq!(verdict(catalog::validate_home(&distinct)), "ok");
}

#[test]
fn variants_append_and_unknown_style_decodes_as_posters() {
    assert_eq!(
        ito_rs::postcard::to_allocvec(&HomeComponentValue::Shelf(Shelf::new(
            ShelfStyle::Posters,
            Vec::new()
        )))
        .expect("encode Shelf")[0],
        18
    );
    assert_eq!(
        ito_rs::postcard::to_allocvec(&HomeComponentValue::Tiles(Vec::new()))
            .expect("encode Tiles")[0],
        19
    );
    let fixture = fixture();
    let case = fixture["wire"]
        .as_array()
        .expect("wire cases")
        .iter()
        .find(|case| case["name"] == "shelf.unknown_style")
        .expect("unknown-style fixture");
    let bytes = bytes(&case["hex"]);
    let value: HomeComponentValue =
        ito_rs::postcard::from_bytes(&bytes).expect("unknown style decodes");
    assert!(
        matches!(&value, HomeComponentValue::Shelf(shelf) if shelf.style == ShelfStyle::Posters)
    );
}
