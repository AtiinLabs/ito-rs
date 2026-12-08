//! Pure declarations of editable or fixed-manifest server authority.
//!
//! Sync, actions and pages are independent capabilities: they do not require the
//! `user_origin` feature. Hosts may discover this optional declaration for any of them.
//! [`UserOrigin`] selects a URL setting; [`ManifestOrigin`] describes the installed
//! manifest's fixed full base URL without inventing a URL control. Discovery performs
//! no network requests and grants no authority without current host consent.
use crate::wire::{self, Check, Envelope};
use serde::{Deserialize, Serialize};
/// HttpPolicy wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HttpPolicy {
    /// Never representation.
    #[default]
    Never,
    /// PrivateNetworkOnly representation.
    PrivateNetworkOnly,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// OriginUse wire alternatives; unrecognized tags are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OriginUse {
    /// Sync representation.
    Sync,
    /// Pages representation.
    Pages,
    /// Actions representation.
    Actions,
    /// Images representation.
    Images,
    /// LinkHandling representation.
    LinkHandling,
    /// SignIn representation.
    SignIn,
    /// A future variant which must not be interpreted as success.
    #[serde(other)]
    Unknown,
}
/// Optional metadata for one server base; editable and manifest modes are mutually exclusive.
///
/// Both origins absent is structurally valid. The host uses a restrictive HTTPS-only
/// manifest default for static privileged plugins, but must fail closed when a plugin
/// advertises `user_origin` without a valid editable declaration. Feature-zero legacy
/// plugins retain their existing behavior. The SDK checks structure, not binary-feature
/// selection, installed manifest URLs, consent or referenced setting-control types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteDeclaration {
    /// Envelope version, currently 1.
    pub v: u32,
    /// An editable server base, requiring the `user_origin` feature.
    pub user_origin: Option<UserOrigin>,
    /// Metadata for the fixed base exclusively supplied by the installed manifest.
    /// Missing fields in older envelopes decode as `None`.
    #[serde(default)]
    pub manifest_origin: Option<ManifestOrigin>,
}
/// UserOrigin wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserOrigin {
    /// Setting id.
    pub setting_id: String,
    /// Label.
    pub label: Option<String>,
    /// Http.
    pub http: HttpPolicy,
    /// Uses.
    pub uses: Vec<OriginUse>,
    /// Up to eight setting-control ids whose explicit edits replace the server account, such as
    /// authentication mode, username and password. Hosts never persist or log their values.
    #[serde(default)]
    pub account_setting_ids: Vec<String>,
    /// An ordinary, non-secret text control whose value labels the account in consent and
    /// action previews.
    #[serde(default)]
    pub account_label_setting_id: Option<String>,
}

/// Metadata for the installed manifest's fixed full base URL.
///
/// This type carries no URL or URL-control identifier. The host alone resolves the base
/// from the installed manifest, preserving its base path, and validates any referenced
/// account controls against the pure settings form. `PrivateNetworkOnly` still requires
/// explicit insecure-connection consent and host private-network checks.
///
/// ```
/// use ito_rs::site::{HttpPolicy, ManifestOrigin, OriginUse, SiteDeclaration};
///
/// let declaration = SiteDeclaration {
///     v: 1,
///     user_origin: None,
///     manifest_origin: Some(ManifestOrigin {
///         label: Some("Server".into()),
///         http: HttpPolicy::Never,
///         uses: vec![OriginUse::Actions],
///         account_setting_ids: vec!["username".into(), "password".into()],
///         account_label_setting_id: Some("username".into()),
///     }),
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManifestOrigin {
    /// Optional plain-text server label.
    pub label: Option<String>,
    /// Whether the host may offer a consented private-network HTTP connection.
    pub http: HttpPolicy,
    /// Uses the metadata authorizes; the host also requires each corresponding binary feature.
    pub uses: Vec<OriginUse>,
    /// Up to eight unique setting-control ids whose explicit edits replace the account session.
    /// Values may be secret; they must never become persisted identity, logs or consent text.
    #[serde(default)]
    pub account_setting_ids: Vec<String>,
    /// An ordinary non-secret Text control whose value labels the account.
    #[serde(default)]
    pub account_label_setting_id: Option<String>,
}
impl Envelope for SiteDeclaration {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        if self.user_origin.is_some() && self.manifest_origin.is_some() {
            return Err("origin.ambiguous");
        }
        if let Some(origin) = &self.user_origin {
            wire::id(&origin.setting_id)?;
            validate_account_settings(
                &origin.account_setting_ids,
                origin.account_label_setting_id.as_deref(),
            )?;
        }
        if let Some(origin) = &self.manifest_origin {
            validate_account_settings(
                &origin.account_setting_ids,
                origin.account_label_setting_id.as_deref(),
            )?;
        }
        Ok(())
    }
}
/// Maximum account identity settings in either [`UserOrigin`] or [`ManifestOrigin`].
pub const MAX_ACCOUNT_SETTINGS: usize = 8;

fn validate_account_settings(ids: &[String], label_id: Option<&str>) -> Check {
    wire::count(ids.len(), MAX_ACCOUNT_SETTINGS)?;
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if id.is_empty() {
            return Err("id.empty");
        }
        wire::id(id)?;
        if !seen.insert(id) {
            return Err("duplicate.id");
        }
    }
    if let Some(id) = label_id {
        if id.is_empty() {
            return Err("id.empty");
        }
        wire::id(id)?;
    }
    Ok(())
}
