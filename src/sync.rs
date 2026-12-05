//! Idempotent desired-state push and additive remote-state pull contracts.
//! Optional remote fields mean unknown, never false. Timestamps are Unix milliseconds.
use crate::wire::{self, Check, Envelope};
use serde::{Deserialize, Serialize};
/// MediaKindWire wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MediaKindWire {
    /// Manga representation.
    Manga,
    /// Anime representation.
    Anime,
    /// Novel representation.
    Novel,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// SyncTopic wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SyncTopic {
    /// Library representation.
    Library,
    /// Categories representation.
    Categories,
    /// ReadState representation.
    ReadState,
    /// PageProgress representation.
    PageProgress,
    /// Bookmarks representation.
    Bookmarks,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// PullScope wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PullScope {
    /// Entry representation.
    Entry,
    /// Library representation.
    Library,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// CategoryModel wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CategoryModel {
    /// None representation.
    None,
    /// Remote representation.
    Remote,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ReadOrigin wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReadOrigin {
    /// Manual representation.
    Manual,
    /// MarkPrevious representation.
    MarkPrevious,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// EventOutcome wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventOutcome {
    /// Ok representation.
    Ok,
    /// AlreadyApplied representation.
    AlreadyApplied,
    /// Unsupported representation.
    Unsupported,
    /// Error representation.
    Error,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ErrorCategoryWire wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ErrorCategoryWire {
    /// NeedsSetup representation.
    NeedsSetup,
    /// Unauthorized representation.
    Unauthorized,
    /// Network representation.
    Network,
    /// Server representation.
    Server,
    /// NotFound representation.
    NotFound,
    /// Other representation.
    Other,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// RemoteStatus wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RemoteStatus {
    /// Ongoing representation.
    Ongoing,
    /// Completed representation.
    Completed,
    /// Hiatus representation.
    Hiatus,
    /// Cancelled representation.
    Cancelled,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// EntryRef wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntryRef {
    /// Kind.
    pub kind: MediaKindWire,
    /// Key.
    pub key: String,
}
/// ChapterRef wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterRef {
    /// Key.
    pub key: String,
    /// Number.
    pub number: Option<f64>,
}
/// SyncInfo wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncInfo {
    /// V.
    pub v: u32,
    /// Push topics.
    pub push_topics: Vec<SyncTopic>,
    /// Pull topics.
    pub pull_topics: Vec<SyncTopic>,
    /// Pull scopes.
    pub pull_scopes: Vec<PullScope>,
    /// Kinds.
    pub kinds: Vec<MediaKindWire>,
    /// Categories.
    pub categories: CategoryModel,
    /// Max events per push.
    pub max_events_per_push: Option<u32>,
}
/// SyncPushRequest wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncPushRequest {
    /// V.
    pub v: u32,
    /// Now ms.
    pub now_ms: i64,
    /// Entry.
    pub entry: EntryRef,
    /// Events.
    pub events: Vec<SyncEventEnvelope>,
}
/// SyncEventEnvelope wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncEventEnvelope {
    /// Id.
    pub id: u64,
    /// Event.
    pub event: SyncEvent,
}
/// EventCategory wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventCategory {
    /// Ito name.
    pub ito_name: String,
    /// Remote id.
    pub remote_id: Option<String>,
}
/// SyncPushResponse wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncPushResponse {
    /// V.
    pub v: u32,
    /// Results.
    pub results: Vec<SyncEventResult>,
}
/// SyncEventResult wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncEventResult {
    /// Id.
    pub id: u64,
    /// Outcome.
    pub outcome: EventOutcome,
    /// Category.
    pub category: Option<ErrorCategoryWire>,
    /// Code.
    pub code: Option<String>,
}
/// SyncPullRequest wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncPullRequest {
    /// V.
    pub v: u32,
    /// Now ms.
    pub now_ms: i64,
    /// Scope.
    pub scope: PullScope,
    /// Entry.
    pub entry: Option<EntryRef>,
    /// Topics.
    pub topics: Vec<SyncTopic>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Limit.
    pub limit: u32,
    /// Watermark.
    pub watermark: Option<String>,
}
/// SyncPullResponse wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncPullResponse {
    /// V.
    pub v: u32,
    /// Entries.
    pub entries: Vec<RemoteEntryState>,
    /// Next cursor.
    pub next_cursor: Option<String>,
    /// Watermark.
    pub watermark: Option<String>,
    /// Categories.
    pub categories: Option<Vec<RemoteCategory>>,
}
/// RemoteEntryState wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteEntryState {
    /// Entry.
    pub entry: EntryRef,
    /// Stub.
    pub stub: Option<RemoteEntryStub>,
    /// In library.
    pub in_library: Option<bool>,
    /// Library added at ms.
    pub library_added_at_ms: Option<i64>,
    /// Category ids.
    pub category_ids: Option<Vec<String>>,
    /// Chapters.
    pub chapters: Vec<RemoteChapterState>,
    /// Chapters complete.
    pub chapters_complete: bool,
}
/// RemoteEntryStub wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteEntryStub {
    /// Title.
    pub title: String,
    /// Cover.
    pub cover: Option<String>,
    /// Status.
    pub status: RemoteStatus,
}
/// RemoteChapterState wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteChapterState {
    /// Key.
    pub key: String,
    /// Number.
    pub number: Option<f64>,
    /// Read.
    pub read: Option<bool>,
    /// Read at ms.
    pub read_at_ms: Option<i64>,
    /// Last page.
    pub last_page: Option<u32>,
    /// Page count.
    pub page_count: Option<u32>,
    /// Bookmarked.
    pub bookmarked: Option<bool>,
}
/// RemoteCategory wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteCategory {
    /// Id.
    pub id: String,
    /// Name.
    pub name: String,
}
/// SyncCategoriesResponse wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncCategoriesResponse {
    /// V.
    pub v: u32,
    /// Categories.
    pub categories: Vec<RemoteCategory>,
}
/// SyncEvent wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SyncEvent {
    /// LibraryAdded representation.
    LibraryAdded { at_ms: i64 },
    /// LibraryRemoved representation.
    LibraryRemoved { at_ms: i64 },
    /// The full desired set of mapped categories. With `managed_remote_ids` present (plugins
    /// declaring `sync_categories_scoped`), the plugin adds desired ids it lacks, removes current
    /// remote ids that are managed but not desired, and keeps every unmanaged remote category.
    /// `Some([])` manages nothing; `None` never authorizes removals.
    CategoriesChanged {
        categories: Vec<EventCategory>,
        #[serde(default)]
        managed_remote_ids: Option<Vec<String>>,
    },
    /// ChapterRead representation.
    ChapterRead {
        chapter: ChapterRef,
        read: bool,
        at_ms: i64,
        origin: ReadOrigin,
    },
    /// PageProgress representation.
    PageProgress {
        chapter: ChapterRef,
        page: u32,
        page_count: Option<u32>,
        at_ms: i64,
    },
    /// Bookmark representation.
    Bookmark {
        chapter: ChapterRef,
        bookmarked: bool,
        at_ms: i64,
    },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}

impl EntryRef {
    pub(crate) fn validate(&self) -> Check {
        wire::id(&self.key)
    }
}
impl ChapterRef {
    pub(crate) fn validate(&self) -> Check {
        wire::id(&self.key)?;
        finite(self.number)
    }
}
fn finite(number: Option<f64>) -> Check {
    if number.is_some_and(|n| !n.is_finite()) {
        Err("number.invalid")
    } else {
        Ok(())
    }
}
fn categories(items: &[RemoteCategory]) -> Check {
    wire::count(items.len(), wire::MAX_CATEGORIES)?;
    for item in items {
        wire::id(&item.id)?;
    }
    Ok(())
}
impl Envelope for SyncInfo {
    fn validate(&self) -> Check {
        wire::version(self.v)
    }
}
impl Envelope for SyncPushRequest {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        self.entry.validate()?;
        wire::count(self.events.len(), wire::MAX_EVENTS)?;
        let mut ids = std::collections::BTreeSet::new();
        for item in &self.events {
            if !ids.insert(item.id) {
                return Err("duplicate.id");
            }
            match &item.event {
                SyncEvent::CategoriesChanged {
                    categories,
                    managed_remote_ids,
                } => {
                    wire::count(categories.len(), wire::MAX_CATEGORIES)?;
                    let managed = match managed_remote_ids {
                        Some(ids) => {
                            wire::count(ids.len(), wire::MAX_CATEGORIES)?;
                            let mut managed = std::collections::BTreeSet::new();
                            for id in ids {
                                wire::id(id)?;
                                if !managed.insert(id) {
                                    return Err("duplicate.id");
                                }
                            }
                            Some(managed)
                        }
                        None => None,
                    };
                    for category in categories {
                        if let Some(id) = &category.remote_id {
                            wire::id(id)?;
                            if managed
                                .as_ref()
                                .is_some_and(|managed| !managed.contains(id))
                            {
                                return Err("category.unmanaged");
                            }
                        }
                    }
                }
                SyncEvent::ChapterRead { chapter, .. } | SyncEvent::Bookmark { chapter, .. } => {
                    chapter.validate()?
                }
                SyncEvent::PageProgress { chapter, .. } => {
                    chapter.validate()?;
                    if self.entry.kind != MediaKindWire::Manga {
                        return Err("kind.invalid");
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
impl Envelope for SyncPushResponse {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        wire::count(self.results.len(), wire::MAX_EVENTS)?;
        let mut ids = std::collections::BTreeSet::new();
        for result in &self.results {
            if !ids.insert(result.id) {
                return Err("duplicate.id");
            }
            if let Some(code) = &result.code {
                validate_code(code)?;
            }
            if result.outcome == EventOutcome::Error && result.category.is_none() {
                return Err("category.missing");
            }
        }
        Ok(())
    }
}
/// Checks a fixed diagnostic code which must never contain remote content.
pub fn validate_code(code: &str) -> Check {
    if code.len() > 64
        || code.is_empty()
        || !code
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b))
    {
        Err("code.invalid")
    } else {
        Ok(())
    }
}
impl Envelope for SyncPullRequest {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        wire::count(self.limit as usize, wire::MAX_ENTRIES)?;
        if self.scope == PullScope::Entry && self.entry.is_none() {
            return Err("entry.missing");
        }
        if let Some(entry) = &self.entry {
            entry.validate()?;
        }
        if let Some(cursor) = &self.cursor {
            wire::id(cursor)?;
        }
        if let Some(mark) = &self.watermark {
            wire::id(mark)?;
        }
        Ok(())
    }
}
impl Envelope for SyncPullResponse {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        wire::count(self.entries.len(), wire::MAX_ENTRIES)?;
        if let Some(cursor) = &self.next_cursor {
            wire::id(cursor)?;
        }
        if let Some(mark) = &self.watermark {
            wire::id(mark)?;
        }
        if let Some(items) = &self.categories {
            categories(items)?;
        }
        for entry in &self.entries {
            entry.entry.validate()?;
            wire::count(entry.chapters.len(), wire::MAX_CHAPTERS)?;
            if let Some(ids) = &entry.category_ids {
                wire::count(ids.len(), wire::MAX_CATEGORIES)?;
                for id in ids {
                    wire::id(id)?;
                }
            }
            for chapter in &entry.chapters {
                wire::id(&chapter.key)?;
                finite(chapter.number)?;
            }
        }
        Ok(())
    }
}
impl Envelope for SyncCategoriesResponse {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        categories(&self.categories)
    }
}
