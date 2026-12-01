//! Shelf and tile home components for ranked, updated, artwork-led and linked content.

use super::{
    HomeComponentValue, HomeLayout, Link, LinkValue, Listing, MediaEntry, MediaKind, anime::Anime,
    manga::Manga, novel::Novel,
};
use crate::catalog::{
    MAX_ABS_DATE, MAX_ACCENT, MAX_BADGE_RANK, MAX_CHIP_RATING, MAX_SHELF_TEXT_BYTES,
    MAX_SHELF_UPDATE_NUMBER, MAX_SHELF_UPDATE_TITLE_BYTES, MAX_SHELF_UPDATES, MAX_URL_BYTES,
    is_web_url,
};
use serde::{Deserialize, Deserializer, Serialize};
use serde_repr::Serialize_repr;

/// A shelf presentation mode whose integer representation is its stable wire value.
#[derive(Serialize_repr, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(i32)]
#[non_exhaustive]
pub enum ShelfStyle {
    #[default]
    Posters = 0,
    Ranked = 1,
    Updates = 2,
    Wide = 3,
}

impl<'de> Deserialize<'de> for ShelfStyle {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match i32::deserialize(deserializer)? {
            1 => Self::Ranked,
            2 => Self::Updates,
            3 => Self::Wide,
            _ => Self::Posters,
        })
    }
}

/// A shelf of media entries with optional per-entry decoration and a See All target.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Shelf {
    pub style: ShelfStyle,
    pub items: Vec<ShelfItem>,
    pub listing: Option<Listing>,
}

impl Shelf {
    /// Creates a shelf in the supplied display order.
    pub fn new(style: ShelfStyle, items: Vec<ShelfItem>) -> Self {
        Self {
            style,
            items,
            listing: None,
        }
    }

    /// Sets its See All target.
    pub fn listing(mut self, listing: Listing) -> Self {
        self.listing = Some(listing);
        self
    }
}

/// A media entry and optional display-only fields.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ShelfItem {
    pub entry: MediaEntry,
    pub rank: Option<i32>,
    pub rating: Option<f64>,
    /// Recent chapters or episodes, newest first; at most `MAX_SHELF_UPDATES`.
    pub updates: Vec<ShelfUpdate>,
    pub banner: Option<String>,
    pub caption: Option<String>,
}

impl ShelfItem {
    /// Creates an item that opens the supplied entry unchanged.
    pub fn new(entry: MediaEntry) -> Self {
        Self {
            entry,
            rank: None,
            rating: None,
            updates: Vec::new(),
            banner: None,
            caption: None,
        }
    }

    /// Sets a rank from 1 to 999; invalid decorative values are dropped.
    pub fn rank(mut self, rank: i32) -> Self {
        self.rank = (1..=MAX_BADGE_RANK).contains(&rank).then_some(rank);
        self
    }

    /// Sets a rating from 0 to 10; non-finite and out-of-range values are dropped.
    pub fn rating(mut self, rating: f64) -> Self {
        self.rating =
            (rating.is_finite() && (0.0..=MAX_CHIP_RATING).contains(&rating)).then_some(rating);
        self
    }

    /// Appends a recent chapter or episode, newest first. Invalid parts are dropped, an update left with
    /// no number, title or date is dropped, and updates beyond `MAX_SHELF_UPDATES` are ignored.
    pub fn update(mut self, update: ShelfUpdate) -> Self {
        if self.updates.len() < MAX_SHELF_UPDATES
            && let Some(update) = update.sanitized()
        {
            self.updates.push(update);
        }
        self
    }

    /// Sets a web artwork URL; invalid decorative URLs are dropped.
    pub fn banner(mut self, url: impl Into<String>) -> Self {
        let url = url.into();
        self.banner = ((1..=MAX_URL_BYTES).contains(&url.len()) && is_web_url(&url)).then_some(url);
        self
    }

    /// Sets a caption of 1 to 64 UTF-8 bytes; invalid text is dropped.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        let caption = caption.into();
        self.caption = (1..=MAX_SHELF_TEXT_BYTES)
            .contains(&caption.len())
            .then_some(caption);
        self
    }
}

/// A recent chapter or episode displayed alongside a shelf item.
///
/// `locked` marks a unit the reader cannot open without unlocking it on the source, such as a paid or
/// early-access chapter. Hosts show it as locked. Whether locked units appear at all is the plugin's
/// choice, typically a source setting; a plugin that hides them simply leaves them out.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ShelfUpdate {
    pub number: Option<f64>,
    pub title: Option<String>,
    pub date: Option<f64>,
    pub locked: bool,
}

impl ShelfUpdate {
    /// Creates an update with no fields; `ShelfItem::update` drops it unless a valid number, title or
    /// date remains.
    pub fn new() -> Self {
        Self {
            number: None,
            title: None,
            date: None,
            locked: false,
        }
    }

    /// Sets a finite number from 0 through 1,000,000; invalid decorative values are dropped.
    pub fn number(mut self, number: f64) -> Self {
        self.number = (number.is_finite() && (0.0..=MAX_SHELF_UPDATE_NUMBER).contains(&number))
            .then_some(number);
        self
    }

    /// Sets a title of 1 to 256 UTF-8 bytes; invalid decorative text is dropped.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        let title = title.into();
        self.title = (1..=MAX_SHELF_UPDATE_TITLE_BYTES)
            .contains(&title.len())
            .then_some(title);
        self
    }

    /// Sets a finite timestamp within the shared absolute date bound; invalid values are dropped.
    pub fn date(mut self, date: f64) -> Self {
        self.date = (date.is_finite() && date.abs() <= MAX_ABS_DATE).then_some(date);
        self
    }

    /// Marks the unit as locked on the source.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    fn sanitized(self) -> Option<Self> {
        let number = self
            .number
            .filter(|v| v.is_finite() && (0.0..=MAX_SHELF_UPDATE_NUMBER).contains(v));
        let title = self
            .title
            .filter(|v| (1..=MAX_SHELF_UPDATE_TITLE_BYTES).contains(&v.len()));
        let date = self
            .date
            .filter(|v| v.is_finite() && v.abs() <= MAX_ABS_DATE);
        (number.is_some() || title.is_some() || date.is_some()).then_some(Self {
            number,
            title,
            date,
            locked: self.locked,
        })
    }
}

impl Default for ShelfUpdate {
    fn default() -> Self {
        Self::new()
    }
}

/// A tappable home tile.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Tile {
    pub title: String,
    pub value: LinkValue,
    pub image: Option<String>,
    pub accent: Option<u32>,
}

impl Tile {
    /// Creates a tile with a required title and destination.
    pub fn new(title: impl Into<String>, value: LinkValue) -> Self {
        Self {
            title: title.into(),
            value,
            image: None,
            accent: None,
        }
    }

    /// Sets an image web URL; invalid decorative URLs are dropped.
    pub fn image(mut self, url: impl Into<String>) -> Self {
        let url = url.into();
        self.image = ((1..=MAX_URL_BYTES).contains(&url.len()) && is_web_url(&url)).then_some(url);
        self
    }

    /// Sets a 24-bit RGB accent; out-of-range decorative colors are dropped.
    pub fn accent(mut self, accent: u32) -> Self {
        self.accent = (accent <= MAX_ACCENT).then_some(accent);
        self
    }
}

impl HomeLayout {
    /// Lowers unsupported shelf and tile features while preserving component headings and entry data.
    pub(crate) fn downgraded_shelves(self, host: super::featured::HomeFeatures) -> Self {
        let components = self
            .components
            .into_iter()
            .filter_map(|component| {
                let value = match component.value {
                    HomeComponentValue::Shelf(shelf)
                        if !host.contains(super::featured::HomeFeatures::SHELVES) =>
                    {
                        lower_shelf(shelf)?
                    }
                    HomeComponentValue::Tiles(tiles)
                        if !host.contains(super::featured::HomeFeatures::SHELVES) =>
                    {
                        if tiles.is_empty() {
                            return None;
                        }
                        HomeComponentValue::Links(
                            tiles
                                .into_iter()
                                .map(|tile| Link {
                                    title: tile.title,
                                    value: Some(tile.value),
                                })
                                .collect(),
                        )
                    }
                    value => value,
                };
                Some(super::HomeComponent { value, ..component })
            })
            .collect();
        Self { components }
    }
}

fn lower_shelf(shelf: Shelf) -> Option<HomeComponentValue> {
    if shelf.items.is_empty() {
        return None;
    }
    let entries: Vec<MediaEntry> = shelf.items.into_iter().map(|item| item.entry).collect();
    if shelf.style == ShelfStyle::Ranked {
        let kind = entries.first()?.kind();
        return Some(if entries.iter().any(|entry| entry.kind() != kind) {
            HomeComponentValue::MediaList(true, None, entries, shelf.listing)
        } else {
            match kind {
                MediaKind::Manga => HomeComponentValue::MangaList(
                    true,
                    None,
                    entries
                        .into_iter()
                        .filter_map(|e| {
                            if let MediaEntry::Manga(v) = e {
                                Some(v)
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<Manga>>(),
                    shelf.listing,
                ),
                MediaKind::Anime => HomeComponentValue::AnimeList(
                    true,
                    None,
                    entries
                        .into_iter()
                        .filter_map(|e| {
                            if let MediaEntry::Anime(v) = e {
                                Some(v)
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<Anime>>(),
                    shelf.listing,
                ),
                MediaKind::Novel => HomeComponentValue::NovelList(
                    true,
                    None,
                    entries
                        .into_iter()
                        .filter_map(|e| {
                            if let MediaEntry::Novel(v) = e {
                                Some(v)
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<Novel>>(),
                    shelf.listing,
                ),
            }
        });
    }
    let kind = entries.first()?.kind();
    Some(if entries.iter().any(|entry| entry.kind() != kind) {
        HomeComponentValue::MediaScroller(entries, shelf.listing)
    } else {
        match kind {
            MediaKind::Manga => HomeComponentValue::Scroller(
                entries
                    .into_iter()
                    .filter_map(|e| {
                        if let MediaEntry::Manga(v) = e {
                            Some(v)
                        } else {
                            None
                        }
                    })
                    .collect(),
                shelf.listing,
            ),
            MediaKind::Anime => HomeComponentValue::AnimeScroller(
                entries
                    .into_iter()
                    .filter_map(|e| {
                        if let MediaEntry::Anime(v) = e {
                            Some(v)
                        } else {
                            None
                        }
                    })
                    .collect(),
                shelf.listing,
            ),
            MediaKind::Novel => HomeComponentValue::NovelScroller(
                entries
                    .into_iter()
                    .filter_map(|e| {
                        if let MediaEntry::Novel(v) = e {
                            Some(v)
                        } else {
                            None
                        }
                    })
                    .collect(),
                shelf.listing,
            ),
        }
    })
}
