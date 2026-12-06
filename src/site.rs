//! Declarative user-configured site authority; discovery must perform no network requests.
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
/// SiteDeclaration wire data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SiteDeclaration {
    /// V.
    pub v: u32,
    /// User origin.
    pub user_origin: Option<UserOrigin>,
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
impl Envelope for SiteDeclaration {
    fn validate(&self) -> Check {
        wire::version(self.v)?;
        if let Some(origin) = &self.user_origin {
            wire::id(&origin.setting_id)?;
            wire::count(origin.account_setting_ids.len(), MAX_ACCOUNT_SETTINGS)?;
            let mut seen = std::collections::BTreeSet::new();
            for id in &origin.account_setting_ids {
                if id.is_empty() {
                    return Err("id.empty");
                }
                wire::id(id)?;
                if !seen.insert(id) {
                    return Err("duplicate.id");
                }
            }
            if let Some(id) = &origin.account_label_setting_id {
                if id.is_empty() {
                    return Err("id.empty");
                }
                wire::id(id)?;
            }
        }
        Ok(())
    }
}
/// Maximum account identity settings in one [`UserOrigin`].
pub const MAX_ACCOUNT_SETTINGS: usize = 8;
