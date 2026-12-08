//! User-selected server actions.
//!
//! Settings remain the place for stored credentials. Secret action inputs carry credentials for
//! one explicit user operation, such as a server-side tracker login, and are never persisted by
//! hosts. Actions may suspend with [`ActionOutcome::NeedsHostStep`] so the host performs a file
//! pick, transfer, share, OAuth hand-off or confirmation natively, then resumes the same action
//! through `run_action_v1` with an [`ActionContinuation`]. A suspension is never success.
use crate::sync::{ChapterRef, EntryRef, SyncTopic};
use crate::wire::{self, Check, Envelope};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
/// SystemIcon wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SystemIcon {
    /// Download representation.
    Download,
    /// Trash representation.
    Trash,
    /// Refresh representation.
    Refresh,
    /// Folder representation.
    Folder,
    /// Tray representation.
    Tray,
    /// Bookmark representation.
    Bookmark,
    /// Stop representation.
    Stop,
    /// Play representation.
    Play,
    /// Pause representation.
    Pause,
    /// ArrowUp representation.
    ArrowUp,
    /// ArrowDown representation.
    ArrowDown,
    /// Link representation.
    Link,
    /// Gear representation.
    Gear,
    /// Plus representation.
    Plus,
    /// Minus representation.
    Minus,
    /// Checkmark representation.
    Checkmark,
    /// Info representation.
    Info,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ActionRisk wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ActionRisk {
    /// Safe representation.
    Safe,
    /// StateChanging representation.
    #[default]
    StateChanging,
    /// Destructive representation.
    Destructive,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ActionTarget wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ActionTarget {
    /// Source representation.
    Source,
    /// Entry representation.
    Entry { entry: EntryRef },
    /// Chapter representation.
    Chapter {
        entry: EntryRef,
        chapter: ChapterRef,
    },
    /// Chapters representation.
    Chapters {
        entry: EntryRef,
        chapters: Vec<ChapterRef>,
    },
    /// Page representation.
    Page {
        page_id: String,
        params: BTreeMap<String, String>,
    },
    /// Row representation.
    Row {
        page_id: String,
        row_id: String,
        params: BTreeMap<String, String>,
    },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ActionInput wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ActionInput {
    /// Text representation.
    Text {
        id: String,
        title: String,
        placeholder: Option<String>,
    },
    /// Toggle representation.
    Toggle {
        id: String,
        title: String,
        default: bool,
    },
    /// Choice representation.
    Choice {
        id: String,
        title: String,
        options: Vec<ChoiceOption>,
        default: Option<String>,
    },
    /// Number representation.
    Number {
        id: String,
        title: String,
        min: Option<f64>,
        max: Option<f64>,
        step: Option<f64>,
        default: Option<f64>,
    },
    /// A credential field. It has no default or placeholder and is never prefilled.
    Secret {
        id: String,
        title: String,
        kind: CredentialKind,
        required: bool,
    },
    /// Any number of unique values from `options`; `[]` is an explicit empty selection.
    MultiSelect {
        id: String,
        title: String,
        options: Vec<ChoiceOption>,
        default: Vec<String>,
    },
    /// One document chosen by the user through the host's picker.
    File {
        id: String,
        title: String,
        selection: FileSelection,
    },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// A submitted input. Hosts submit only inputs the user touched; defaults are presentation.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputValue {
    /// Text representation.
    Text { value: String },
    /// Toggle representation.
    Toggle { value: bool },
    /// Choice representation.
    Choice { value: String },
    /// Number representation.
    Number { value: f64 },
    /// A credential for this invocation only.
    Secret { value: SecretValue },
    /// Unique selected option values.
    MultiSelect { values: Vec<String> },
    /// A host-minted file capability.
    File { file: ActionFile },
    /// A future variant; requests carrying it are rejected.
    #[serde(other)]
    Unknown,
}
impl fmt::Debug for InputValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Inputs can hold credentials or user content; only the kind is shown.
        let kind = match self {
            Self::Text { .. } => "Text",
            Self::Toggle { .. } => "Toggle",
            Self::Choice { .. } => "Choice",
            Self::Number { .. } => "Number",
            Self::Secret { .. } => "Secret",
            Self::MultiSelect { .. } => "MultiSelect",
            Self::File { .. } => "File",
            Self::Unknown => "Unknown",
        };
        write!(f, "InputValue::{kind}([REDACTED])")
    }
}
/// ActionOutcome wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ActionOutcome {
    /// Done representation.
    Done,
    /// NoChange representation.
    NoChange,
    /// Started representation.
    Started,
    /// Partial representation.
    Partial {
        succeeded: u32,
        failed: u32,
        failures: Vec<ItemFailure>,
    },
    /// The action is suspended until the host performs `step`; resume with `token`.
    NeedsHostStep { token: SecretValue, step: HostStep },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ActionEffect wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ActionEffect {
    /// ReloadEntry representation.
    ReloadEntry,
    /// ReloadChapters representation.
    ReloadChapters,
    /// ReloadPage representation.
    ReloadPage { page_id: String },
    /// ReloadIndex representation.
    ReloadIndex,
    /// PullSync representation.
    PullSync { topics: Vec<SyncTopic> },
    /// Navigates to a management page, such as a started restore job's status.
    OpenPage {
        page_id: String,
        params: BTreeMap<String, String>,
    },
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// ActionsQuery wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionsQuery {
    /// V.
    pub v: u32,
    /// Target.
    pub target: ActionTarget,
    /// In library.
    pub in_library: Option<bool>,
    /// Category ids.
    pub category_ids: Option<Vec<String>>,
}
/// ActionDescriptor wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionDescriptor {
    /// Id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Subtitle.
    pub subtitle: Option<String>,
    /// Icon.
    pub icon: Option<SystemIcon>,
    /// Risk.
    #[serde(default)]
    pub risk: ActionRisk,
    /// Confirm.
    pub confirm: Option<Confirmation>,
    /// Inputs.
    pub inputs: Vec<ActionInput>,
    /// Enabled.
    pub enabled: bool,
    /// Disabled reason.
    pub disabled_reason: Option<String>,
}
/// Confirmation wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Confirmation {
    /// Title.
    pub title: String,
    /// Message.
    pub message: String,
    /// Confirm label.
    pub confirm_label: String,
}
/// ChoiceOption wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChoiceOption {
    /// Value.
    pub value: String,
    /// Label.
    pub label: String,
}
/// ActionRequest wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionRequest {
    /// V.
    pub v: u32,
    /// Now ms.
    pub now_ms: i64,
    /// Target.
    pub target: ActionTarget,
    /// Action id.
    pub action_id: String,
    /// Inputs.
    pub inputs: BTreeMap<String, InputValue>,
    /// Confirmed.
    pub confirmed: bool,
    /// Host-minted id shared by every call of one invocation.
    #[serde(default)]
    pub invocation_id: Option<String>,
    /// The result of the host step the previous call asked for. Continuation calls carry no
    /// inputs; the target and action are unchanged.
    #[serde(default)]
    pub continuation: Option<ActionContinuation>,
}
/// ActionResult wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionResult {
    /// V.
    pub v: u32,
    /// Outcome.
    pub outcome: ActionOutcome,
    /// Message.
    pub message: Option<String>,
    /// Effects.
    pub effects: Vec<ActionEffect>,
}
/// ItemFailure wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemFailure {
    /// Id.
    pub id: String,
    /// Code.
    pub code: String,
}
/// ActionsResponse wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionsResponse {
    /// V.
    pub v: u32,
    /// Actions.
    pub actions: Vec<ActionDescriptor>,
}

impl ActionTarget {
    pub(crate) fn validate(&self) -> Check {
        match self {
            Self::Entry { entry } => entry.validate(),
            Self::Chapter { entry, chapter } => {
                entry.validate()?;
                chapter.validate()
            }
            Self::Chapters { entry, chapters } => {
                entry.validate()?;
                wire::count(chapters.len(), 200)?;
                for chapter in chapters {
                    chapter.validate()?;
                }
                Ok(())
            }
            Self::Page { page_id, params } => {
                wire::id(page_id)?;
                wire::params(params)
            }
            Self::Row {
                page_id,
                row_id,
                params,
            } => {
                wire::id(page_id)?;
                wire::id(row_id)?;
                wire::params(params)
            }
            _ => Ok(()),
        }
    }
}
pub(crate) fn validate_actions(actions: &[ActionDescriptor]) -> Check {
    wire::count(actions.len(), wire::MAX_ACTIONS)?;
    let mut ids = std::collections::BTreeSet::new();
    for action in actions {
        wire::id(&action.id)?;
        if !ids.insert(&action.id) {
            return Err("duplicate.id");
        }
        wire::count(action.inputs.len(), wire::MAX_INPUTS)?;
        let mut inputs = std::collections::BTreeSet::new();
        for input in &action.inputs {
            let id = match input {
                ActionInput::Text { id, .. } | ActionInput::Toggle { id, .. } => id,
                ActionInput::Choice {
                    id,
                    options,
                    default,
                    ..
                } => {
                    validate_options(options)?;
                    selection(default.as_slice(), options)?;
                    id
                }
                ActionInput::MultiSelect {
                    id,
                    options,
                    default,
                    ..
                } => {
                    validate_options(options)?;
                    selection(default, options)?;
                    id
                }
                ActionInput::Secret { id, kind, .. } => {
                    if *kind == CredentialKind::Unknown {
                        return Err("input.unknown");
                    }
                    id
                }
                ActionInput::File { id, selection, .. } => {
                    selection.validate()?;
                    id
                }
                ActionInput::Number {
                    id,
                    min,
                    max,
                    step,
                    default,
                    ..
                } => {
                    if [min, max, step, default]
                        .into_iter()
                        .any(|n| n.is_some_and(|n| !n.is_finite()))
                        || step.is_some_and(|n| n <= 0.0)
                        || min.zip(*max).is_some_and(|(a, b)| a > b)
                    {
                        return Err("number.invalid");
                    }
                    id
                }
                // An action whose inputs cannot all be understood must not run incomplete.
                ActionInput::Unknown => return Err("input.unknown"),
            };
            wire::id(id)?;
            if !inputs.insert(id) {
                return Err("duplicate.id");
            }
        }
    }
    Ok(())
}
impl Envelope for ActionsQuery {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        self.target.validate()?;
        if let Some(ids) = &self.category_ids {
            wire::count(ids.len(), wire::MAX_CATEGORIES)?;
            for id in ids {
                wire::id(id)?;
            }
        }
        Ok(())
    }
}
impl Envelope for ActionsResponse {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        validate_actions(&self.actions)
    }
}
impl Envelope for ActionRequest {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        self.target.validate()?;
        wire::id(&self.action_id)?;
        wire::count(self.inputs.len(), wire::MAX_INPUTS)?;
        if let Some(id) = &self.invocation_id {
            wire::id(id)?;
        }
        if let Some(continuation) = &self.continuation {
            if self.invocation_id.is_none() || !self.inputs.is_empty() {
                return Err("continuation.invalid");
            }
            continuation.validate()?;
        }
        for (id, value) in &self.inputs {
            wire::id(id)?;
            value.validate()?;
        }
        Ok(())
    }
}
impl Envelope for ActionResult {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        if let ActionOutcome::Partial { failures, .. } = &self.outcome {
            wire::count(failures.len(), 200)?;
            for failure in failures {
                wire::id(&failure.id)?;
                crate::sync::validate_code(&failure.code)?;
            }
        }
        if let ActionOutcome::NeedsHostStep { token, step } = &self.outcome {
            token_bytes(token)?;
            step.validate()?;
            if !self.effects.is_empty() {
                return Err("effects.unexpected");
            }
        }
        for effect in &self.effects {
            match effect {
                ActionEffect::ReloadPage { page_id } => wire::id(page_id)?,
                ActionEffect::OpenPage { page_id, params } => {
                    wire::id(page_id)?;
                    wire::params(params)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

impl ActionResult {
    /// Suspends the action until the host performs `step`. The host resumes the same action
    /// with `token` and the step result; nothing is reported to the user as done.
    #[must_use]
    pub fn needs_host_step(step: HostStep, token: SecretValue) -> Self {
        Self {
            v: wire::VERSION,
            outcome: ActionOutcome::NeedsHostStep { token, step },
            message: None,
            effects: Vec::new(),
        }
    }
}

/// A credential, token or URL that must not appear in logs. It encodes as a plain JSON string
/// and its `Debug` output is `[REDACTED]`. It is not erased from memory on drop.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SecretValue(String);
impl SecretValue {
    /// Wraps a secret.
    #[must_use]
    pub fn new(value: String) -> Self {
        Self(value)
    }
    /// The secret itself. Never log or display it.
    #[must_use]
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}
impl fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// What a secret input asks for, so the host can offer the matching keyboard and autofill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CredentialKind {
    /// An account name.
    Username,
    /// A password.
    Password,
    /// An access token or key.
    Token,
    /// A future kind; an action declaring it is rejected.
    #[serde(other)]
    Unknown,
}

/// Which documents a picker offers and the largest the plugin accepts. The host applies the
/// smaller of `max_bytes` and its own ceiling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileSelection {
    /// Bare filename extensions without dots, paths or wildcards, such as `tachibk`.
    pub extensions: Vec<String>,
    /// Media types such as `application/octet-stream`.
    pub media_types: Vec<String>,
    /// Largest accepted size in bytes; must be positive.
    pub max_bytes: u64,
}

/// An immutable file snapshot the host holds for this invocation. `handle` is a random
/// capability, never a path, and is useless outside the invocation that minted it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionFile {
    /// Host-minted opaque capability.
    pub handle: String,
    /// Exact size of the snapshot in bytes.
    pub size_bytes: u64,
    /// Media type when the host knows it.
    pub media_type: Option<String>,
}
impl fmt::Debug for ActionFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionFile")
            .field("handle", &"[REDACTED]")
            .field("size_bytes", &self.size_bytes)
            .field("media_type", &self.media_type)
            .finish()
    }
}

/// Resumes a suspended action with the result of the step it asked for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionContinuation {
    /// Host-assigned step number, starting at 1.
    pub step: u32,
    /// The exact token from the outcome that requested this step.
    pub token: SecretValue,
    /// What the host did.
    pub result: HostStepResult,
}

/// An authenticated request to the user's configured server. The host checks the URL against
/// the current server origin and base path, including redirects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerRequest {
    /// Absolute server URL; it may carry temporary query credentials.
    pub url: SecretValue,
    /// Extra request headers. Framing headers such as `Host` and `Content-Length` are refused.
    pub headers: BTreeMap<String, SecretValue>,
}

/// A multipart text field sent before the file part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultipartField {
    /// Form field name.
    pub name: String,
    /// Field value.
    pub value: SecretValue,
}

/// The file part of a multipart upload.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultipartFile {
    /// Form field name, such as `0`.
    pub name: String,
    /// Capability for the file to stream.
    pub file_handle: String,
    /// Safe basename announced for this upload.
    pub filename: String,
    /// Media type announced for this upload.
    pub media_type: String,
}
impl fmt::Debug for MultipartFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MultipartFile")
            .field("name", &self.name)
            .field("file_handle", &"[REDACTED]")
            .field("media_type", &self.media_type)
            .finish_non_exhaustive()
    }
}

/// A bounded control response from an upload. It is not file content.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HttpReceipt {
    /// HTTP status.
    pub status: u16,
    /// Parsed `Content-Type`, the only response header returned.
    pub content_type: Option<String>,
    /// UTF-8 body, at most [`wire::MAX_RECEIPT_BYTES`] bytes.
    pub body_utf8: SecretValue,
}

/// Where an OAuth provider sends the user back, from the provider's registered contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CallbackTarget {
    /// An HTTPS callback: `origin` is `https://host[:port]`, `path` starts with `/`.
    Https { origin: String, path: String },
    /// A custom-scheme callback such as `app://host/path`.
    CustomScheme {
        scheme: String,
        host: Option<String>,
        path: String,
    },
    /// A future target; a step using it is rejected.
    #[serde(other)]
    Unknown,
}

/// An OAuth hand-off. The authorization URL is passed unmodified; the host adds no `state`,
/// redirect or PKCE parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OAuthRequest {
    /// HTTPS authorization URL from the server.
    pub authorization_url: SecretValue,
    /// Where the provider returns.
    pub callback: CallbackTarget,
    /// `state` the callback must carry, when the provider's contract supplies one.
    pub expected_state: Option<SecretValue>,
}

/// Something only the host can do for a suspended action.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostStep {
    /// Let the user choose one document.
    PickFile { selection: FileSelection },
    /// Stream a GET response into a temporary file.
    Download {
        request: ServerRequest,
        filename: String,
        max_bytes: u64,
    },
    /// Stream a multipart POST of `fields` then `file`. Redirects are refused.
    MultipartUpload {
        request: ServerRequest,
        fields: Vec<MultipartField>,
        file: MultipartFile,
    },
    /// Offer a downloaded file to the system share sheet.
    ShareFile { file_handle: String },
    /// Run an OAuth authorization hand-off.
    #[serde(rename = "oauth")]
    OAuth { request: OAuthRequest },
    /// Ask the user to confirm before the next mutation.
    Confirm {
        confirmation: Confirmation,
        risk: ActionRisk,
    },
    /// A future step; an outcome requesting it is rejected.
    #[serde(other)]
    Unknown,
}
impl fmt::Debug for HostStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Steps carry URLs, headers and capabilities; only the kind is shown.
        let kind = match self {
            Self::PickFile { .. } => "PickFile",
            Self::Download { .. } => "Download",
            Self::MultipartUpload { .. } => "MultipartUpload",
            Self::ShareFile { .. } => "ShareFile",
            Self::OAuth { .. } => "OAuth",
            Self::Confirm { .. } => "Confirm",
            Self::Unknown => "Unknown",
        };
        write!(f, "HostStep::{kind}([REDACTED])")
    }
}

/// Why a host step failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostFailureCode {
    /// The user cancelled.
    Cancelled,
    /// The invocation or presentation expired.
    Expired,
    /// The server, account or settings changed.
    ScopeChanged,
    /// Host policy refused the step.
    PolicyDenied,
    /// The file exceeded the effective size limit.
    SizeLimit,
    /// The transfer timed out.
    Timeout,
    /// The connection failed.
    Transport,
    /// The response could not be accepted.
    InvalidResponse,
    /// Any other or future reason.
    #[serde(other)]
    Unknown,
}

/// What a failed step proves about the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RemoteDisposition {
    /// No mutating request was dispatched.
    NotSent,
    /// A request may have reached the server; nothing was rolled back. Future values decode here.
    #[serde(other)]
    Unknown,
}

/// The result of a host step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostStepResult {
    /// The user chose a document.
    FilePicked { file: ActionFile },
    /// The response was stored; `status` is the final HTTP status.
    Downloaded { file: ActionFile, status: u16 },
    /// The upload finished with this control response; it is not proof of server success.
    Uploaded { receipt: HttpReceipt },
    /// The share activity reported completion; this is not a durable backup.
    Shared,
    /// The complete callback URL the provider returned to.
    #[serde(rename = "oauth_callback")]
    OAuthCallback { callback_url: SecretValue },
    /// The user confirmed.
    Confirmed,
    /// The step failed.
    Failed {
        code: HostFailureCode,
        http_status: Option<u16>,
        remote: RemoteDisposition,
    },
    /// A future result; a continuation carrying it is rejected.
    #[serde(other)]
    Unknown,
}

fn within(value: &str, max: usize, code: &'static str) -> Check {
    if value.len() <= max {
        Ok(())
    } else {
        Err(code)
    }
}
fn nonempty_id(value: &str) -> Check {
    if value.is_empty() {
        Err("id.empty")
    } else {
        wire::id(value)
    }
}
fn token_bytes(token: &SecretValue) -> Check {
    let token = token.expose_secret();
    if token.is_empty() {
        Err("token.invalid")
    } else {
        within(token, wire::MAX_TOKEN_BYTES, "token.invalid")
    }
}
fn printable(value: &str) -> bool {
    !value.chars().any(char::is_control)
}
fn validate_options(options: &[ChoiceOption]) -> Check {
    wire::count(options.len(), wire::MAX_ACTION_OPTIONS)?;
    let mut values = BTreeSet::new();
    for option in options {
        wire::id(&option.value)?;
        if !values.insert(option.value.as_str()) {
            return Err("duplicate.option");
        }
    }
    Ok(())
}
/// Selected values must be unique members of `options`.
fn selection(values: &[String], options: &[ChoiceOption]) -> Check {
    let mut seen = BTreeSet::new();
    for value in values {
        if !seen.insert(value.as_str()) {
            return Err("duplicate.option");
        }
        if !options.iter().any(|option| option.value == *value) {
            return Err("option.unknown");
        }
    }
    Ok(())
}
fn media_type(value: &str) -> Check {
    let token = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$&-^_.+".contains(&b))
    };
    match value.split_once('/') {
        Some((kind, subtype)) if value.len() <= 255 && token(kind) && token(subtype) => Ok(()),
        _ => Err("media_type.invalid"),
    }
}
fn basename(value: &str) -> Check {
    if value.is_empty()
        || value.len() > 255
        || value == "."
        || value == ".."
        || value.contains(['/', '\\'])
        || !printable(value)
    {
        Err("filename.invalid")
    } else {
        Ok(())
    }
}
/// An absolute `http`/`https` URL without userinfo, fragment, whitespace or backslashes.
fn absolute_url(value: &str, https_only: bool) -> Check {
    let invalid = Err("url.invalid");
    if value.len() > wire::MAX_URL_BYTES
        || value.contains(['#', '\\'])
        || value.bytes().any(|b| b <= 0x20 || b == 0x7f)
    {
        return invalid;
    }
    let rest = match value.strip_prefix("https://") {
        Some(rest) => rest,
        None if !https_only => match value.strip_prefix("http://") {
            Some(rest) => rest,
            None => return invalid,
        },
        None => return invalid,
    };
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        invalid
    } else {
        Ok(())
    }
}
const FORBIDDEN_HEADERS: &[&str] = &[
    "host",
    "content-length",
    "content-type",
    "transfer-encoding",
    "connection",
    "keep-alive",
    "proxy-connection",
    "te",
    "trailer",
    "upgrade",
    "expect",
];
impl FileSelection {
    fn validate(&self) -> Check {
        if self.max_bytes == 0 {
            return Err("file.size");
        }
        wire::count(self.extensions.len(), 32)?;
        wire::count(self.media_types.len(), 32)?;
        for extension in &self.extensions {
            let bytes = extension.as_bytes();
            if bytes.is_empty()
                || bytes.len() > 32
                || bytes.first() == Some(&b'.')
                || bytes.last() == Some(&b'.')
                || !bytes
                    .iter()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(b))
            {
                return Err("extension.invalid");
            }
        }
        self.media_types
            .iter()
            .try_for_each(|value| media_type(value))
    }
}
impl ActionFile {
    fn validate(&self) -> Check {
        nonempty_id(&self.handle)?;
        self.media_type.as_deref().map_or(Ok(()), media_type)
    }
}
impl InputValue {
    fn validate(&self) -> Check {
        match self {
            Self::Text { value } => within(value, wire::MAX_SECRET_BYTES, "input.too_large"),
            Self::Toggle { .. } => Ok(()),
            Self::Choice { value } => wire::id(value),
            Self::Number { value } if value.is_finite() => Ok(()),
            Self::Number { .. } => Err("number.invalid"),
            Self::Secret { value } => within(
                value.expose_secret(),
                wire::MAX_SECRET_BYTES,
                "input.too_large",
            ),
            Self::MultiSelect { values } => {
                wire::count(values.len(), wire::MAX_ACTION_OPTIONS)?;
                let mut seen = BTreeSet::new();
                for value in values {
                    wire::id(value)?;
                    if !seen.insert(value.as_str()) {
                        return Err("duplicate.option");
                    }
                }
                Ok(())
            }
            Self::File { file } => file.validate(),
            Self::Unknown => Err("input.unknown"),
        }
    }
}
impl ServerRequest {
    fn validate(&self) -> Check {
        absolute_url(self.url.expose_secret(), false)?;
        let mut names = BTreeSet::new();
        let mut total = 0;
        for (name, value) in &self.headers {
            let lower = name.to_ascii_lowercase();
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
                || FORBIDDEN_HEADERS.contains(&lower.as_str())
                || !names.insert(lower)
                || value
                    .expose_secret()
                    .bytes()
                    .any(|b| matches!(b, b'\r' | b'\n' | 0))
            {
                return Err("header.invalid");
            }
            total += name.len() + value.expose_secret().len();
        }
        if total > wire::MAX_HEADER_BYTES {
            Err("header.too_large")
        } else {
            Ok(())
        }
    }
}
fn form_name(name: &str) -> Check {
    if name.is_empty() || name.len() > wire::MAX_ID_BYTES || name.contains('"') || !printable(name)
    {
        Err("field.invalid")
    } else {
        Ok(())
    }
}
impl CallbackTarget {
    fn validate(&self) -> Check {
        let path =
            |path: &str| path.len() <= 2048 && printable(path) && !path.contains(['?', '#', ' ']);
        match self {
            Self::Https { origin, path: p } => {
                let host = origin.strip_prefix("https://").unwrap_or_default();
                if host.is_empty()
                    || host.contains(['/', '?', '#', '@', ' '])
                    || !printable(host)
                    || !p.starts_with('/')
                    || !path(p)
                {
                    return Err("callback.invalid");
                }
                Ok(())
            }
            Self::CustomScheme {
                scheme,
                host,
                path: p,
            } => {
                let valid_scheme = scheme.len() <= 64
                    && scheme
                        .bytes()
                        .next()
                        .is_some_and(|b| b.is_ascii_lowercase())
                    && scheme.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b"+-.".contains(&b)
                    })
                    && scheme != "http"
                    && scheme != "https";
                let valid_host = host.as_deref().is_none_or(|host| {
                    !host.is_empty()
                        && host.len() <= 255
                        && printable(host)
                        && !host.contains(['/', '?', '#', '@', ' '])
                });
                if !valid_scheme || !valid_host || !(p.is_empty() || p.starts_with('/')) || !path(p)
                {
                    return Err("callback.invalid");
                }
                Ok(())
            }
            Self::Unknown => Err("callback.unknown"),
        }
    }
}
fn http_status(status: u16) -> Check {
    if (100..=599).contains(&status) {
        Ok(())
    } else {
        Err("status.invalid")
    }
}
impl HostStep {
    fn validate(&self) -> Check {
        match self {
            Self::PickFile { selection } => selection.validate(),
            Self::Download {
                request,
                filename,
                max_bytes,
            } => {
                request.validate()?;
                basename(filename)?;
                if *max_bytes == 0 {
                    Err("file.size")
                } else {
                    Ok(())
                }
            }
            Self::MultipartUpload {
                request,
                fields,
                file,
            } => {
                request.validate()?;
                wire::count(fields.len(), wire::MAX_MULTIPART_FIELDS)?;
                let mut total = 0;
                for field in fields {
                    form_name(&field.name)?;
                    total += field.name.len() + field.value.expose_secret().len();
                }
                if total > wire::MAX_MULTIPART_FIELD_BYTES {
                    return Err("field.too_large");
                }
                form_name(&file.name)?;
                nonempty_id(&file.file_handle)?;
                basename(&file.filename)?;
                media_type(&file.media_type)
            }
            Self::ShareFile { file_handle } => nonempty_id(file_handle),
            Self::OAuth { request } => {
                absolute_url(request.authorization_url.expose_secret(), true)?;
                request.callback.validate()?;
                match &request.expected_state {
                    Some(state) if state.expose_secret().is_empty() => Err("state.invalid"),
                    Some(state) => within(
                        state.expose_secret(),
                        wire::MAX_SECRET_BYTES,
                        "state.invalid",
                    ),
                    None => Ok(()),
                }
            }
            Self::Confirm { risk, .. } if *risk == ActionRisk::Unknown => Err("risk.unknown"),
            Self::Confirm { .. } => Ok(()),
            Self::Unknown => Err("step.unknown"),
        }
    }
}
impl HostStepResult {
    fn validate(&self) -> Check {
        match self {
            Self::FilePicked { file } => file.validate(),
            Self::Downloaded { file, status } => {
                file.validate()?;
                http_status(*status)
            }
            Self::Uploaded { receipt } => {
                http_status(receipt.status)?;
                if let Some(content_type) = &receipt.content_type {
                    within(content_type, 255, "receipt.invalid")?;
                }
                within(
                    receipt.body_utf8.expose_secret(),
                    wire::MAX_RECEIPT_BYTES,
                    "receipt.too_large",
                )
            }
            Self::Shared | Self::Confirmed => Ok(()),
            Self::OAuthCallback { callback_url } => {
                let url = callback_url.expose_secret();
                if url.is_empty() {
                    Err("callback.invalid")
                } else {
                    within(url, wire::MAX_SECRET_BYTES, "callback.invalid")
                }
            }
            Self::Failed {
                http_status: Some(status),
                ..
            } => http_status(*status),
            Self::Failed { .. } => Ok(()),
            Self::Unknown => Err("step_result.unknown"),
        }
    }
}
impl ActionContinuation {
    fn validate(&self) -> Check {
        if self.step == 0 || self.step > wire::MAX_HOST_STEPS {
            return Err("step.invalid");
        }
        token_bytes(&self.token)?;
        self.result.validate()
    }
}
