//! Plumbing for `export_plugin!`: borrowing host buffers, decoding arguments, dispatching to the
//! provider, packing results. Hosts keep ownership of argument buffers and free returned ones with
//! `dealloc`. The macro only turns pointers into slices; the rest lives here.

use crate::models::{
    Chapter, ChapterEditionsRequest, HomeLayout, LinkValue, MediaEntry, MediaKind, MediaPageResult,
    Page, anime::Video, featured::HomeFeatures,
};
use crate::provider::SourceProvider;
use crate::{Error, Result};
use serde::de::DeserializeOwned;
use std::borrow::Cow;

/// Borrows a host-owned argument buffer; a null pointer or non-positive length is empty.
///
/// # Safety
/// `ptr` must address `len` readable bytes that outlive the returned slice.
#[doc(hidden)]
pub unsafe fn __bytes<'a>(ptr: i32, len: i32) -> &'a [u8] {
    if ptr == 0 || len <= 0 {
        &[]
    } else {
        unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) }
    }
}

#[doc(hidden)]
pub fn __text(bytes: &[u8]) -> Cow<'_, str> {
    String::from_utf8_lossy(bytes)
}

#[doc(hidden)]
pub fn __decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    postcard::from_bytes(bytes).map_err(Error::from)
}

/// Packs raw bytes, such as `handle_image` output. Unsupported returns 0 without a report, so
/// hosts fall back to fetching the image themselves.
#[doc(hidden)]
pub fn __pack_bytes(export: &str, result: Result<Vec<u8>>) -> i64 {
    match result {
        Ok(bytes) => {
            let bytes = bytes.into_boxed_slice();
            let ptr = bytes.as_ptr() as u64;
            let len = bytes.len() as u64;
            let _ = Box::into_raw(bytes);
            ((ptr << 32) | len) as i64
        }
        Err(Error::Unsupported) => 0,
        Err(error) => {
            crate::error::__report_failure(export, &error);
            0
        }
    }
}

/// Encodes a response after checking it against the catalog contract, so a plugin returning an
/// inconsistent chapter list fails with a fixed code instead of reaching the host. `max_bytes`
/// bounds the encoded size where the contract sets one.
#[doc(hidden)]
pub fn __encode_checked<T: serde::Serialize>(
    export: &str,
    result: Result<T>,
    validate: fn(&T) -> std::result::Result<(), crate::catalog::Violation>,
    max_bytes: Option<usize>,
) -> Result<Vec<u8>> {
    let value = result?;
    let invalid = |violation: crate::catalog::Violation| Error::Contract {
        export: export.to_owned(),
        code: violation.rule.code(),
    };
    validate(&value).map_err(invalid)?;
    let bytes = postcard::to_allocvec(&value)?;
    if max_bytes.is_some_and(|max| bytes.len() > max) {
        return Err(invalid(crate::catalog::Violation::new(
            crate::catalog::Rule::ResponseTooLarge,
        )));
    }
    Ok(bytes)
}

/// Packs a `get_home` or `get_home_v2` response. The layout is lowered to what `host` can show
/// before the contract check, so the bytes sent are exactly the bytes validated.
#[doc(hidden)]
pub fn __pack_home(export: &str, result: Result<HomeLayout>, host: HomeFeatures) -> i64 {
    let result = result.map(|home| home.downgraded(host));
    crate::image::__pack_encoded(
        export,
        __encode_checked(export, result, crate::catalog::validate_home, None),
    )
}

/// Packs a `get_listing` or `search` response.
#[doc(hidden)]
pub fn __pack_page(export: &str, result: Result<MediaPageResult>) -> i64 {
    crate::image::__pack_encoded(
        export,
        __encode_checked(export, result, crate::catalog::validate_page_result, None),
    )
}

/// Packs a `get_media_update` response.
#[doc(hidden)]
pub fn __pack_entry(export: &str, result: Result<MediaEntry>) -> i64 {
    crate::image::__pack_encoded(
        export,
        __encode_checked(
            export,
            result,
            crate::catalog::validate_entry,
            Some(crate::catalog::MAX_RESPONSE_BYTES),
        ),
    )
}

/// Packs a `handle_url` response.
#[doc(hidden)]
pub fn __pack_link(export: &str, result: Result<LinkValue>) -> i64 {
    crate::image::__pack_encoded(
        export,
        __encode_checked(
            export,
            result,
            crate::catalog::validate_link,
            Some(crate::catalog::MAX_RESPONSE_BYTES),
        ),
    )
}

/// A host's `MediaKind` argument.
#[doc(hidden)]
pub fn __media_kind(value: i32) -> Result<MediaKind> {
    match value {
        0 => Ok(MediaKind::Manga),
        1 => Ok(MediaKind::Anime),
        2 => Ok(MediaKind::Novel),
        _ => Err(Error::Host(format!("Unknown media kind {value}"))),
    }
}

/// A host's search kind: -1 for every kind the source serves.
#[doc(hidden)]
pub fn __search_kind(value: i32) -> Result<Option<MediaKind>> {
    if value == -1 {
        Ok(None)
    } else {
        __media_kind(value).map(Some)
    }
}

#[doc(hidden)]
pub fn __listing<T: SourceProvider>(listing: &[u8], page: i32) -> Result<MediaPageResult> {
    T::get_listing(__decode(listing)?, page)
}

#[doc(hidden)]
pub fn __search<T: SourceProvider>(
    query: &[u8],
    page: i32,
    kind: i32,
    filters: &[u8],
) -> Result<MediaPageResult> {
    let kind = __search_kind(kind)?;
    let filters = if filters.is_empty() {
        Vec::new()
    } else {
        __decode(filters)?
    };
    T::search(__text(query).as_ref(), page, kind, filters)
}

#[doc(hidden)]
pub fn __media_update<T: SourceProvider>(
    entry: &[u8],
    needs_details: i32,
    needs_units: i32,
) -> Result<MediaEntry> {
    let mut entry: MediaEntry = __decode(entry)?;
    // The host's saved catalog describes a list the plugin is about to replace.
    match &mut entry {
        MediaEntry::Manga(manga) => manga.catalog = None,
        MediaEntry::Novel(novel) => novel.catalog = None,
        MediaEntry::Anime(_) => {}
    }
    T::get_media_update(entry, needs_details != 0, needs_units != 0)
}

#[doc(hidden)]
pub fn __chapter_pages<T: SourceProvider>(entry: &[u8], chapter: &[u8]) -> Result<Vec<Page>> {
    let entry: MediaEntry = __decode(entry)?;
    let chapter: Chapter = __decode(chapter)?;
    T::get_chapter_pages(entry, chapter)
}

#[doc(hidden)]
pub fn __episode_videos<T: SourceProvider>(anime: &[u8], episode: &[u8]) -> Result<Vec<Video>> {
    T::get_episode_videos(__decode(anime)?, __decode(episode)?)
}

#[doc(hidden)]
pub fn __mark_completed<T: SourceProvider>(
    kind: i32,
    media_key: &[u8],
    unit_key: &[u8],
) -> Result<()> {
    T::mark_completed(
        __media_kind(kind)?,
        __text(media_key).as_ref(),
        __text(unit_key).as_ref(),
    )
}

/// Decodes and checks a `get_chapter_editions` request, strips the entry's chapters and catalog,
/// calls the provider and returns the encoded, validated page. A request that breaks the contract
/// never reaches the provider.
#[doc(hidden)]
pub fn __chapter_editions<T: SourceProvider>(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut request: ChapterEditionsRequest = crate::controls::export::__decode_request(bytes)?;
    crate::editions::validate_request(&request)
        .map_err(|_| Error::Host("request.invalid".into()))?;
    match &mut request.entry {
        MediaEntry::Manga(manga) => {
            manga.chapters = None;
            manga.catalog = None;
        }
        MediaEntry::Novel(novel) => {
            novel.chapters = None;
            novel.catalog = None;
        }
        MediaEntry::Anime(_) => {}
    }
    let limit = request.limit;
    let page = T::get_chapter_editions(request)?;
    crate::editions::__encode_page("get_chapter_editions", &page, limit)
}

/// Encodes and packs a bounded versioned platform response.
#[doc(hidden)]
pub fn __platform_pack<T: serde::Serialize + crate::wire::Envelope>(
    export: &str,
    result: Result<T>,
    max: usize,
) -> i64 {
    crate::image::__pack_encoded(
        export,
        result.and_then(|value| crate::wire::encode(export, &value, max)),
    )
}

/// Dispatches a push and rejects duplicate or foreign acknowledgement ids.
#[doc(hidden)]
pub fn __sync_push<T: SourceProvider>(bytes: &[u8]) -> Result<crate::sync::SyncPushResponse> {
    let request: crate::sync::SyncPushRequest =
        crate::wire::decode("sync_push_v1", bytes, crate::wire::MAX_BYTES)?;
    let ids: std::collections::BTreeSet<_> = request.events.iter().map(|event| event.id).collect();
    let response = T::sync_push(request)?;
    if response
        .results
        .iter()
        .any(|result| !ids.contains(&result.id))
    {
        return Err(crate::wire::violation("sync_push_v1", "unknown.id"));
    }
    // Missing ids remain missing: the host assigns error(other) to those rows rather than
    // claiming an acknowledgement which the provider did not give.
    Ok(response)
}

/// Dispatches actions with defense-in-depth confirmation based on current declarations.
#[doc(hidden)]
pub fn __run_action<T: SourceProvider>(bytes: &[u8]) -> Result<crate::actions::ActionResult> {
    use crate::actions::{ActionRisk, ActionTarget, ActionsQuery};
    let request: crate::actions::ActionRequest =
        crate::wire::decode("run_action_v1", bytes, crate::wire::MAX_BYTES)?;
    if !request.confirmed {
        let query = ActionsQuery {
            v: 1,
            target: request.target.clone(),
            in_library: None,
            category_ids: None,
        };
        let mut actions = match T::get_actions(query) {
            Ok(actions) => actions,
            Err(Error::Unsupported) => Vec::new(),
            Err(error) => return Err(error),
        };
        match &request.target {
            ActionTarget::Page { page_id, params }
            | ActionTarget::Row {
                page_id, params, ..
            } if !actions.iter().any(|action| action.id == request.action_id) => {
                let page = T::get_page(crate::pages::PageRequest {
                    v: 1,
                    now_ms: request.now_ms,
                    page_id: page_id.clone(),
                    params: params.clone(),
                    cursor: None,
                    query: None,
                    filters: Default::default(),
                    limit: 100,
                })?;
                match &request.target {
                    ActionTarget::Row { row_id, .. } => {
                        for section in page.sections {
                            for row in section.rows {
                                if row.id == *row_id {
                                    actions.extend(row.actions);
                                }
                            }
                        }
                    }
                    _ => {
                        actions.extend(page.actions);
                        for section in page.sections {
                            actions.extend(section.actions);
                        }
                    }
                }
            }
            _ => {}
        }
        let mut matches = actions
            .iter()
            .filter(|action| action.id == request.action_id);
        let safe = matches
            .next()
            .is_some_and(|action| action.enabled && action.risk == ActionRisk::Safe)
            && matches.next().is_none();
        if !safe {
            return Err(crate::wire::violation(
                "run_action_v1",
                "action.unconfirmed",
            ));
        }
    }
    T::run_action(request)
}

/// Emits the additive platform exports for one source provider.
#[doc(hidden)]
#[macro_export]
macro_rules! __export_platform {
    ($type:ty) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn ito_features() -> i32 {
            const BITS: u32 = <$type as $crate::provider::SourceProvider>::FEATURES.bits();
            BITS as i32
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn get_site_declaration_v1() -> i64 {
            $crate::export::__platform_pack(
                "get_site_declaration_v1",
                <$type as $crate::provider::SourceProvider>::get_site_declaration(),
                $crate::wire::MAX_BYTES,
            )
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn get_sync_info_v1() -> i64 {
            $crate::export::__platform_pack(
                "get_sync_info_v1",
                <$type as $crate::provider::SourceProvider>::get_sync_info(),
                $crate::wire::MAX_BYTES,
            )
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn sync_categories_v1() -> i64 {
            let result = <$type as $crate::provider::SourceProvider>::sync_categories()
                .map(|categories| $crate::sync::SyncCategoriesResponse { v: 1, categories });
            $crate::export::__platform_pack("sync_categories_v1", result, $crate::wire::MAX_BYTES)
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn get_management_v1() -> i64 {
            $crate::export::__platform_pack(
                "get_management_v1",
                <$type as $crate::provider::SourceProvider>::get_management(),
                $crate::wire::MAX_BYTES,
            )
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn sync_push_v1(ptr: i32, len: i32) -> i64 {
            // SAFETY: the host owns a readable argument buffer for this call.
            let bytes = unsafe { $crate::export::__bytes(ptr, len) };
            $crate::export::__platform_pack(
                "sync_push_v1",
                $crate::export::__sync_push::<$type>(bytes),
                $crate::wire::MAX_BYTES,
            )
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn sync_pull_v1(ptr: i32, len: i32) -> i64 {
            // SAFETY: the host owns a readable argument buffer for this call.
            let bytes = unsafe { $crate::export::__bytes(ptr, len) };
            let result = $crate::wire::decode("sync_pull_v1", bytes, $crate::wire::MAX_BYTES)
                .and_then(<$type as $crate::provider::SourceProvider>::sync_pull);
            $crate::export::__platform_pack("sync_pull_v1", result, $crate::wire::MAX_PULL_BYTES)
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn get_actions_v1(ptr: i32, len: i32) -> i64 {
            // SAFETY: the host owns a readable argument buffer for this call.
            let bytes = unsafe { $crate::export::__bytes(ptr, len) };
            let result = $crate::wire::decode("get_actions_v1", bytes, $crate::wire::MAX_BYTES)
                .and_then(<$type as $crate::provider::SourceProvider>::get_actions)
                .map(|actions| $crate::actions::ActionsResponse { v: 1, actions });
            $crate::export::__platform_pack("get_actions_v1", result, $crate::wire::MAX_BYTES)
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn run_action_v1(ptr: i32, len: i32) -> i64 {
            // SAFETY: the host owns a readable argument buffer for this call.
            let bytes = unsafe { $crate::export::__bytes(ptr, len) };
            $crate::export::__platform_pack(
                "run_action_v1",
                $crate::export::__run_action::<$type>(bytes),
                $crate::wire::MAX_BYTES,
            )
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn get_page_v1(ptr: i32, len: i32) -> i64 {
            // SAFETY: the host owns a readable argument buffer for this call.
            let bytes = unsafe { $crate::export::__bytes(ptr, len) };
            let result = $crate::wire::decode("get_page_v1", bytes, $crate::wire::MAX_BYTES)
                .and_then(<$type as $crate::provider::SourceProvider>::get_page);
            $crate::export::__platform_pack("get_page_v1", result, $crate::wire::MAX_BYTES)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{ErrorCategory, ErrorReport};
    use crate::models::{
        ContentKind, FilterItem, Listing,
        manga::{ContentRating, Manga, Status, Viewer},
    };
    use std::cell::RefCell;

    thread_local! {
        static SEEN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn seen() -> Vec<String> {
        SEEN.with(|seen| seen.borrow_mut().drain(..).collect())
    }

    fn last_report() -> Option<ErrorReport> {
        crate::error::take_last_report().map(|bytes| postcard::from_bytes(&bytes).unwrap())
    }

    /// A source serving every kind that records what reaches it.
    struct Everything;

    impl SourceProvider for Everything {
        const KINDS: &'static [MediaKind] = &[MediaKind::Manga, MediaKind::Anime, MediaKind::Novel];

        fn get_listing(listing: Listing, page: i32) -> Result<MediaPageResult> {
            SEEN.with(|seen| {
                seen.borrow_mut()
                    .push(format!("listing {} {page}", listing.id))
            });
            Ok(MediaPageResult {
                entries: Vec::new(),
                has_next_page: false,
            })
        }

        fn search(
            query: &str,
            _page: i32,
            kind: Option<MediaKind>,
            _filters: Vec<FilterItem>,
        ) -> Result<MediaPageResult> {
            SEEN.with(|seen| seen.borrow_mut().push(format!("search {query} {kind:?}")));
            Ok(MediaPageResult {
                entries: Vec::new(),
                has_next_page: false,
            })
        }

        fn get_media_update(
            entry: MediaEntry,
            _needs_details: bool,
            _needs_units: bool,
        ) -> Result<MediaEntry> {
            Ok(entry)
        }

        fn get_chapter_pages(entry: MediaEntry, chapter: Chapter) -> Result<Vec<Page>> {
            SEEN.with(|seen| {
                seen.borrow_mut()
                    .push(format!("pages {} {:?}", entry.key(), chapter.kind))
            });
            Ok(Vec::new())
        }

        fn mark_completed(kind: MediaKind, media_key: &str, unit_key: &str) -> Result<()> {
            SEEN.with(|seen| {
                seen.borrow_mut()
                    .push(format!("completed {kind:?} {media_key} {unit_key}"))
            });
            Ok(())
        }
    }

    crate::export_plugin!(Everything);

    fn manga() -> MediaEntry {
        MediaEntry::Manga(Manga {
            key: "s".into(),
            title: "S".into(),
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
        })
    }

    #[test]
    fn host_kind_arguments_use_the_wire_values() {
        assert_eq!(
            __media_kind(MediaKind::Manga as i32).unwrap(),
            MediaKind::Manga
        );
        assert_eq!(
            __media_kind(MediaKind::Anime as i32).unwrap(),
            MediaKind::Anime
        );
        assert_eq!(
            __media_kind(MediaKind::Novel as i32).unwrap(),
            MediaKind::Novel
        );
        assert!(matches!(__media_kind(3), Err(Error::Host(_))));
        assert!(matches!(__media_kind(-1), Err(Error::Host(_))));
        assert_eq!(__search_kind(-1).unwrap(), None);
        assert_eq!(__search_kind(2).unwrap(), Some(MediaKind::Novel));
        assert!(__search_kind(-2).is_err());
    }

    #[test]
    fn exported_kinds_and_abi_are_what_hosts_read() {
        assert_eq!(ito_supported_kinds(), 0b111);
        assert_eq!(crate::ABI_VERSION, 3);
    }

    #[test]
    fn exports_pass_decoded_arguments_through() {
        __search::<Everything>(b"q", 1, -1, &[]).unwrap();
        __search::<Everything>("七".as_bytes(), 1, MediaKind::Novel as i32, &[]).unwrap();
        let listing = postcard::to_allocvec(&Listing {
            id: "top".into(),
            name: "Top".into(),
            kind: 0,
        })
        .unwrap();
        __listing::<Everything>(&listing, 3).unwrap();
        let entry = postcard::to_allocvec(&manga()).unwrap();
        let chapter = postcard::to_allocvec(&Chapter::new("c", ContentKind::Text)).unwrap();
        __chapter_pages::<Everything>(&entry, &chapter).unwrap();
        assert_eq!(
            seen(),
            [
                "search q None",
                "search 七 Some(Novel)",
                "listing top 3",
                "pages s Text"
            ]
        );

        assert_eq!(mark_completed(MediaKind::Anime as i32, 0, 0, 0, 0), 1);
        assert_eq!(seen(), ["completed Anime  "]);
    }

    #[test]
    fn a_rejected_argument_is_reported_to_the_host_once() {
        // An ABI 2 chapter lacks the three ABI 3 trailing fields, so an ABI 3 plugin can't read it.
        let entry = postcard::to_allocvec(&manga()).unwrap();
        let legacy_chapter = [1, b'c', 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let failure = __chapter_pages::<Everything>(&entry, &legacy_chapter).unwrap_err();
        assert_eq!(
            crate::image::__pack_result::<Vec<Page>>("get_chapter_pages", Err(failure)),
            0
        );
        assert_eq!(last_report().unwrap().category, ErrorCategory::Other);
        assert!(last_report().is_none());

        assert_eq!(mark_completed(3, 0, 0, 0, 0), 0);
        assert_eq!(last_report().unwrap().category, ErrorCategory::Other);
        assert_eq!(search(0, 0, 1, 7, 0, 0), 0);
        assert_eq!(last_report().unwrap().category, ErrorCategory::Other);
        assert!(
            seen().is_empty(),
            "a rejected argument must not reach the plugin"
        );
    }

    #[test]
    fn an_unsupported_export_is_reported_as_unsupported() {
        let anime = postcard::to_allocvec(&crate::models::anime::Anime {
            key: "a".into(),
            title: "A".into(),
            studios: None,
            description: None,
            tags: None,
            cover: None,
            url: None,
            status: crate::models::anime::Status::Unknown,
            content_rating: crate::models::anime::ContentRating::Safe,
            nsfw: 0,
            episodes: None,
            seasons: None,
        })
        .unwrap();
        let episode = postcard::to_allocvec(&crate::models::anime::Episode {
            key: "e".into(),
            title: None,
            episode: None,
            date_updated: None,
            url: None,
            lang: None,
            paywalled: None,
        })
        .unwrap();
        let unsupported = __episode_videos::<Everything>(&anime, &episode).unwrap_err();
        assert_eq!(
            crate::image::__pack_result::<Vec<Video>>("get_episode_videos", Err(unsupported)),
            0
        );
        assert_eq!(last_report().unwrap().category, ErrorCategory::Unsupported);
    }

    fn entry_with_chapters(chapters: Vec<Chapter>) -> MediaEntry {
        let MediaEntry::Manga(mut manga) = manga() else {
            unreachable!()
        };
        manga.chapters = Some(chapters);
        MediaEntry::Manga(manga)
    }

    #[test]
    fn a_contract_violation_in_a_response_is_reported_with_its_fixed_code() {
        let duplicated = vec![
            Chapter::new("c", ContentKind::Text),
            Chapter::new("c", ContentKind::Text),
        ];
        let invalid = entry_with_chapters(duplicated.clone());
        assert_eq!(__pack_entry("get_media_update", Ok(invalid)), 0);
        let report = last_report().unwrap();
        assert_eq!(report.category, ErrorCategory::ContractViolation);
        assert_eq!(report.message, "duplicate.key");

        let page = MediaPageResult {
            entries: vec![entry_with_chapters(duplicated)],
            has_next_page: false,
        };
        assert_eq!(__pack_page("search", Ok(page)), 0);
        assert_eq!(last_report().unwrap().message, "duplicate.key");

        let valid = entry_with_chapters(vec![Chapter::new("c", ContentKind::Text)]);
        assert_ne!(__pack_entry("get_media_update", Ok(valid)), 0);
        assert!(last_report().is_none());
    }

    #[test]
    fn an_oversized_response_is_refused_and_unsupported_is_still_reported() {
        let entry = entry_with_chapters(vec![Chapter::new("c", ContentKind::Text)]);
        let encoded = postcard::to_allocvec(&entry).unwrap();
        let check = |max| {
            let validate = crate::catalog::validate_entry;
            __encode_checked("get_media_update", Ok(entry.clone()), validate, max)
        };
        assert_eq!(check(Some(encoded.len())).unwrap(), encoded);
        let refused = check(Some(encoded.len() - 1)).unwrap_err();
        assert_eq!(refused.message(), "response.too_large");

        assert_eq!(__pack_entry("get_media_update", Err(Error::Unsupported)), 0);
        assert_eq!(last_report().unwrap().category, ErrorCategory::Unsupported);
    }

    #[test]
    fn the_entry_a_plugin_receives_never_carries_a_catalog() {
        let catalog = Some(crate::models::ChapterCatalog {
            scope: crate::models::CatalogScope::AllEligible,
            completeness: crate::models::CatalogCompleteness::Complete,
        });
        let chapters = vec![Chapter::new("c", ContentKind::Text)];
        let MediaEntry::Manga(mut stale) = entry_with_chapters(chapters.clone()) else {
            unreachable!()
        };
        stale.catalog = catalog;
        let bytes = postcard::to_allocvec(&MediaEntry::Manga(stale)).unwrap();
        let MediaEntry::Manga(received) = __media_update::<Everything>(&bytes, 1, 1).unwrap()
        else {
            unreachable!()
        };
        assert!(received.catalog.is_none());
        assert_eq!(received.chapters.unwrap().len(), 1);

        let novel = MediaEntry::Novel(crate::models::novel::Novel {
            key: "n".into(),
            title: "N".into(),
            authors: None,
            artist: None,
            description: None,
            tags: None,
            cover: None,
            url: None,
            status: crate::models::novel::Status::Unknown,
            content_rating: crate::models::novel::ContentRating::Safe,
            nsfw: 0,
            chapters: Some(chapters),
            catalog,
        });
        let bytes = postcard::to_allocvec(&novel).unwrap();
        let MediaEntry::Novel(received) = __media_update::<Everything>(&bytes, 1, 1).unwrap()
        else {
            unreachable!()
        };
        assert!(received.catalog.is_none());
    }
}

#[cfg(test)]
mod home_tests {
    use super::__pack_home;
    use crate::catalog;
    use crate::error::{ErrorCategory, ErrorReport, take_last_report};
    use crate::models::{HomeLayout, featured::HomeFeatures};
    use serde_json::Value;

    fn fixture() -> Value {
        serde_json::from_str(include_str!("../fixtures/home-v2.json"))
            .expect("valid home fixture JSON")
    }

    fn hex_of(value: &Value) -> Vec<u8> {
        hex::decode(value.as_str().expect("hex string")).expect("valid hex")
    }

    /// Packs `layout` for `host` and checks it against the fixture verdict. A success must pack
    /// the exact bytes the fixture pins for the lowered layout; a violation must pack nothing and
    /// report the fixture's rule code. A packed pointer keeps only its low 32 bits off wasm, so a
    /// successful block cannot be freed here; the test checks its length instead.
    fn check_pack(
        layout: HomeLayout,
        host: HomeFeatures,
        verdict: &str,
        output: &[u8],
        name: &str,
    ) {
        let packed = __pack_home("get_home_v2", Ok(layout.clone()), host);
        match verdict.strip_prefix("violation:") {
            None => {
                assert_ne!(packed, 0, "{name} packs");
                assert_eq!(
                    packed as u64 & 0xFFFF_FFFF,
                    output.len() as u64,
                    "{name} length"
                );
                let bytes = super::__encode_checked(
                    "get_home_v2",
                    Ok(layout.downgraded(host)),
                    catalog::validate_home,
                    None,
                )
                .expect(name);
                assert_eq!(bytes, output, "{name} bytes");
            }
            Some(code) => {
                assert_eq!(packed, 0, "{name} packs nothing");
                let report = take_last_report().expect("the violation is reported");
                let report: ErrorReport = postcard::from_bytes(&report).expect("report decodes");
                assert_eq!(report.category, ErrorCategory::ContractViolation, "{name}");
                assert_eq!(report.message, code, "{name}");
            }
        }
    }

    #[test]
    fn every_wire_layout_packs_its_bytes_or_reports_its_first_violation() {
        let fixture = fixture();
        for case in fixture["wire"].as_array().unwrap() {
            if case["type"] != "HomeLayout" {
                continue;
            }
            let name = case["name"].as_str().unwrap();
            let wire = hex_of(&case["hex"]);
            let layout: HomeLayout =
                postcard::from_bytes(&wire).unwrap_or_else(|error| panic!("{name}: {error}"));
            check_pack(
                layout,
                HomeFeatures::FEATURED,
                case["expect"].as_str().unwrap(),
                &wire,
                name,
            );
        }
    }

    #[test]
    fn every_downgrade_case_packs_the_layout_it_lowers_to() {
        let fixture = fixture();
        for case in fixture["downgrade"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let input: HomeLayout =
                postcard::from_bytes(&hex_of(&case["input"])).expect("input decodes");
            let host = HomeFeatures::from_bits_retain(case["features"].as_u64().unwrap() as u32);
            check_pack(
                input,
                host,
                case["expect"].as_str().unwrap(),
                &hex_of(&case["output"]),
                name,
            );
        }
    }
}
