# Shelf and tile home components

The home model adds ranked, poster, update and wide shelves plus tappable tiles. ABI remains 3;
`HomeComponentValue::Shelf` and `Tiles` are postcard variants 18 and 19, appended after existing
variants. `HomeFeatures::SHELVES` is bit 1, independent of `FEATURED` at bit 0. Unknown bits are
retained and ignored. A host that sets the shelf bit receives these values unchanged; a host that
does not gets the legacy lowering described below.

## Models and builders

`Shelf::new(style, items)` creates a shelf. `ShelfStyle` discriminants are `Posters = 0`,
`Ranked = 1`, `Updates = 2`, and `Wide = 3`; an unknown wire discriminant decodes as `Posters`.
The shelf carries a `listing` See All target. `ShelfItem::new(entry)` retains the entry exactly and
supports optional `rank`, `rating`, `banner`, and `caption` decoration, plus up to four recent
`updates`, newest first, each appended with `.update(...)`. `Tile::new(title, value)` requires a
`LinkValue` destination, then optionally accepts `image` and `accent` decoration.

Decorative builder inputs outside their individual bounds are discarded, like the featured
builders. A `ShelfUpdate` is kept only if at least one valid number, title or date remains; empty
updates, and updates beyond the fourth, are dropped. Required fields and collection sizes are still
checked strictly on export, because public fields and deserialization can bypass builders.

`ShelfUpdate::locked` marks a chapter or episode the reader cannot open until it is unlocked on the
source, such as a paid or early-access chapter. Hosts show it as locked. Whether locked units appear
at all is the plugin's choice: a plugin can offer a source setting and leave locked units out of
`updates` when the reader hides them.

## Strict validation

The exact rule order is pinned in [`fixtures/home-shelves-v1.json`](../fixtures/home-shelves-v1.json).
Components are checked in order. A shelf checks its item count (1–50), then each item: validate
its entry, banner byte length, banner URL scheme, caption byte length, rank and rating ranges,
update count (0–4), then each update's number, title length and date, and that it has at least
one meaningful field. After all items, identities must be unique by `(MediaKind, key)`, so equal keys
of different kinds are allowed. A tile group checks its count (1–40), then each title length,
image length and scheme, accent range, and destination. A URL destination must be 1–4,096 bytes and
use `http` or `https`; carried manga and novel destinations receive their ordinary entry checks.
The first violation wins.

All string lengths are UTF-8 bytes. The limits and rule codes are:

| Field | Limit | Rule |
|---|---:|---|
| Shelf items | 1–50 | `count.shelf_items` |
| Updates per item | 0–4 | `count.shelf_updates` |
| Tiles | 1–40 | `count.tiles` |
| Rank | 1–999 | `number.range` |
| Rating | finite 0–10 | `number.range` |
| Update number | finite 0–1,000,000 | `number.range` |
| Update title | 1–256 bytes | `length.text` |
| Update date | finite, absolute value at most `MAX_ABS_DATE` | `number.date` |
| Caption and tile title | 1–64 bytes | `length.text` |
| Banner, image, URL destination | 1–4,096 bytes | `length.url` |
| Banner, image, URL destination scheme | HTTP(S) | `url.scheme` |
| Accent | at most `0xFFFFFF` | `color.range` |
| Repeated shelf identity | unique by kind and key | `duplicate.key` |

Entry fields use the existing catalog rules. Unlike the new ranked shelf style, old list tuple
fields are not reinterpreted by this SDK change.

## Older hosts

The export lowers each unsupported component before validating the resulting home. Titles and
subtitles remain. Shelf item entries and listing targets remain; shelf-only decoration is dropped.
`Ranked` becomes the kind-specific `MangaList`, `AnimeList`, or `NovelList`, or `MediaList` for
mixed kinds, with `ranking = true` and `rows = None`. Other shelf styles become a kind-specific
scroller or `MediaScroller`; `Posters`, `Updates`, and `Wide` all share this legacy form. Empty
shelves are omitted. Tiles become `Links` with every title and required value preserved; image and
accent are dropped. Empty tile groups are omitted. A supported shelf feature retains the original
shelf or tiles value.

`FEATURED` and `SHELVES` are negotiated independently, including when both bits or unknown bits
are present. A host can receive one new component natively while the other is lowered.

## Fixture test

The fixture decode, byte-round-trip, validation and lowering contract is checked by:

```sh
cargo test --test home_shelves_fixtures
```
