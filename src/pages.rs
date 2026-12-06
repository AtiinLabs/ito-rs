//! Host-rendered management pages with bounded rows and plugin-owned image locators.
use crate::actions::{ActionDescriptor, ChoiceOption, SystemIcon};
use crate::sync::EntryRef;
use crate::wire::{self, Check, Envelope};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
/// Layout wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Layout {
    /// List representation.
    #[default]
    List,
    /// Grid representation.
    Grid,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// Tone wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Tone {
    /// Neutral representation.
    #[default]
    Neutral,
    /// Info representation.
    Info,
    /// Success representation.
    Success,
    /// Warning representation.
    Warning,
    /// Error representation.
    Error,
    /// Accent representation.
    Accent,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// RowStatus wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RowStatus {
    /// Normal representation.
    #[default]
    Normal,
    /// Success representation.
    Success,
    /// Warning representation.
    Warning,
    /// Error representation.
    Error,
    /// Disabled representation.
    Disabled,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ImageRef wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ImageRef {
    /// Locator representation.
    Locator { locator: String },
    /// SystemIcon representation.
    SystemIcon { icon: SystemIcon },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// Accessory wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Accessory {
    /// None representation.
    None,
    /// Chevron representation.
    Chevron,
    /// Checkmark representation.
    Checkmark,
    /// Toggle representation.
    Toggle { on: bool, action_id: String },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// Navigation wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Navigation {
    /// Page representation.
    Page {
        page_id: String,
        params: BTreeMap<String, String>,
    },
    /// Entry representation.
    Entry { entry: EntryRef },
    /// ExternalLink representation.
    ExternalLink { url: String },
    /// Opens a simple path relative to the currently consented server's full base URL.
    ///
    /// Empty means the server's base-path home. Otherwise use slash-separated ASCII
    /// unreserved segments, optionally ending in one slash; no leading slash, empty
    /// segment, `.` or `..` segment, URL escapes, query or fragment is permitted.
    /// The UTF-8 byte limit is 2048.
    ///
    /// The host must recheck current server/account consent and scope before opening,
    /// resolve the approved base as a directory, and confirm opening in the system
    /// browser. This does not grant authenticated networking or prove login success.
    ServerLink { relative_path: String },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// RefreshPolicy wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RefreshPolicy {
    /// Manual representation.
    Manual,
    /// OnAppear representation.
    OnAppear,
    /// Poll representation.
    Poll { interval_s: u32 },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// FilterSpec wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FilterSpec {
    /// Choice representation.
    Choice {
        id: String,
        title: String,
        options: Vec<ChoiceOption>,
        selected: Option<String>,
    },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ManagementIndex wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManagementIndex {
    /// V.
    pub v: u32,
    /// Entries.
    pub entries: Vec<ManagementEntry>,
}
/// ManagementEntry wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManagementEntry {
    /// Id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Subtitle.
    pub subtitle: Option<String>,
    /// Icon.
    pub icon: Option<SystemIcon>,
    /// Badge.
    pub badge: Option<Badge>,
}
/// PageRequest wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageRequest {
    /// V.
    pub v: u32,
    /// Now ms.
    pub now_ms: i64,
    /// Page id.
    pub page_id: String,
    /// Params.
    pub params: BTreeMap<String, String>,
    /// Cursor.
    pub cursor: Option<String>,
    /// Query.
    pub query: Option<String>,
    /// Filters.
    pub filters: BTreeMap<String, String>,
    /// Limit.
    pub limit: u32,
}
/// ManagementPage wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManagementPage {
    /// V.
    pub v: u32,
    /// Title.
    pub title: String,
    /// Subtitle.
    pub subtitle: Option<String>,
    /// Sections.
    pub sections: Vec<Section>,
    /// Search.
    pub search: Option<SearchSpec>,
    /// Filters.
    pub filters: Vec<FilterSpec>,
    /// Actions.
    pub actions: Vec<ActionDescriptor>,
    /// Refresh.
    pub refresh: RefreshPolicy,
    /// Next cursor.
    pub next_cursor: Option<String>,
    /// Empty.
    pub empty: Option<EmptyState>,
    /// Footer.
    pub footer: Option<String>,
}
/// Section wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    /// Id.
    pub id: String,
    /// Title.
    pub title: Option<String>,
    /// Footer.
    pub footer: Option<String>,
    /// Layout.
    pub layout: Layout,
    /// Rows.
    pub rows: Vec<Row>,
    /// Actions.
    pub actions: Vec<ActionDescriptor>,
}
/// Row wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    /// Id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Subtitle.
    pub subtitle: Option<String>,
    /// Detail.
    pub detail: Option<String>,
    /// Image.
    pub image: Option<ImageRef>,
    /// Badges.
    pub badges: Vec<Badge>,
    /// Progress.
    pub progress: Option<Progress>,
    /// Status.
    pub status: RowStatus,
    /// Accessory.
    pub accessory: Accessory,
    /// Navigation.
    pub navigation: Option<Navigation>,
    /// Primary action.
    pub primary_action: Option<String>,
    /// Actions.
    pub actions: Vec<ActionDescriptor>,
}
/// Badge wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Badge {
    /// Text.
    pub text: String,
    /// Tone.
    pub tone: Tone,
}
/// Progress wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    /// Value.
    pub value: Option<f32>,
    /// Label.
    pub label: Option<String>,
}
/// SearchSpec wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchSpec {
    /// Placeholder.
    pub placeholder: String,
    /// Min chars.
    pub min_chars: u32,
}
/// EmptyState wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmptyState {
    /// Title.
    pub title: String,
    /// Message.
    pub message: Option<String>,
    /// Icon.
    pub icon: Option<SystemIcon>,
}

impl Envelope for ManagementIndex {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        wire::count(self.entries.len(), wire::MAX_ROWS)?;
        let mut ids = std::collections::BTreeSet::new();
        for entry in &self.entries {
            wire::id(&entry.id)?;
            if !ids.insert(&entry.id) {
                return Err("duplicate.id");
            }
        }
        Ok(())
    }
}
impl Envelope for PageRequest {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        wire::id(&self.page_id)?;
        wire::params(&self.params)?;
        wire::params(&self.filters)?;
        if let Some(cursor) = &self.cursor {
            wire::id(cursor)?;
        }
        wire::count(self.limit as usize, 100)
    }
}
impl Envelope for ManagementPage {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        wire::count(self.sections.len(), wire::MAX_SECTIONS)?;
        crate::actions::validate_actions(&self.actions)?;
        wire::count(self.filters.len(), wire::MAX_PARAMS)?;
        if let Some(cursor) = &self.next_cursor {
            wire::id(cursor)?;
        }
        for filter in &self.filters {
            if let FilterSpec::Choice { id, options, .. } = filter {
                wire::id(id)?;
                wire::count(options.len(), wire::MAX_OPTIONS)?;
                for option in options {
                    wire::id(&option.value)?;
                }
            }
        }
        let mut sections = std::collections::BTreeSet::new();
        let mut rows = std::collections::BTreeSet::new();
        let mut total = 0;
        for section in &self.sections {
            wire::id(&section.id)?;
            if !sections.insert(&section.id) {
                return Err("duplicate.id");
            }
            crate::actions::validate_actions(&section.actions)?;
            total += section.rows.len();
            wire::count(total, wire::MAX_ROWS)?;
            for row in &section.rows {
                wire::id(&row.id)?;
                if !rows.insert(&row.id) {
                    return Err("duplicate.id");
                }
                wire::count(row.badges.len(), wire::MAX_BADGES)?;
                crate::actions::validate_actions(&row.actions)?;
                if row
                    .progress
                    .as_ref()
                    .and_then(|p| p.value)
                    .is_some_and(|n| !n.is_finite() || !(0.0..=1.0).contains(&n))
                {
                    return Err("progress.invalid");
                }
                if let Some(ImageRef::Locator { locator }) = &row.image
                    && (locator.contains("://") || locator.starts_with('/'))
                {
                    return Err("image.invalid");
                }
                if let Some(id) = &row.primary_action {
                    wire::id(id)?;
                }
                if let Accessory::Toggle { action_id, .. } = &row.accessory {
                    wire::id(action_id)?;
                }
                if let Some(navigation) = &row.navigation {
                    match navigation {
                        Navigation::Page { page_id, params } => {
                            wire::id(page_id)?;
                            wire::params(params)?;
                        }
                        Navigation::Entry { entry } => entry.validate()?,
                        Navigation::ExternalLink { url } => {
                            if url.len() > 2048 || !url.starts_with("https://") {
                                return Err("url.invalid");
                            }
                        }
                        Navigation::ServerLink { relative_path } => {
                            validate_server_relative_path(relative_path)?;
                        }
                        Navigation::Unknown => {}
                    }
                }
            }
        }
        Ok(())
    }
}

fn validate_server_relative_path(relative_path: &str) -> Check {
    if relative_path.len() > 2048 {
        return Err("server_link.invalid");
    }
    if relative_path.is_empty() {
        return Ok(());
    }
    let path = relative_path.strip_suffix('/').unwrap_or(relative_path);
    if path.split('/').any(|segment| {
        segment.is_empty()
            || segment == "."
            || segment == ".."
            || !segment
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._~-".contains(&b))
    }) {
        return Err("server_link.invalid");
    }
    Ok(())
}
