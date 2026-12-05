//! Versioned, tolerant JSON envelopes for optional platform capabilities.
use crate::{Error, Result};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

/// Current envelope version.
pub const VERSION: u32 = 1;
/// Maximum request or ordinary response size.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
/// Maximum sync pull response size.
pub const MAX_PULL_BYTES: usize = 8 * 1024 * 1024;
/// Maximum identifier size in UTF-8 bytes.
pub const MAX_ID_BYTES: usize = 256;
/// Maximum events in one push.
pub const MAX_EVENTS: usize = 64;
/// Maximum entries in one pull page.
pub const MAX_ENTRIES: usize = 200;
/// Maximum chapters per remote entry.
pub const MAX_CHAPTERS: usize = 20_000;
/// Maximum categories in a list.
pub const MAX_CATEGORIES: usize = 256;
/// Maximum actions in a list.
pub const MAX_ACTIONS: usize = 12;
/// Maximum inputs per action.
pub const MAX_INPUTS: usize = 8;
/// Maximum options per management-page filter.
pub const MAX_OPTIONS: usize = 64;
/// Maximum options per action choice or multi-select input.
pub const MAX_ACTION_OPTIONS: usize = 256;
/// Maximum continuation token size in bytes.
pub const MAX_TOKEN_BYTES: usize = 4 * 1024;
/// Maximum credential, OAuth state or callback URL size in bytes.
pub const MAX_SECRET_BYTES: usize = 16 * 1024;
/// Maximum transfer or authorization URL size in bytes.
pub const MAX_URL_BYTES: usize = 8 * 1024;
/// Maximum aggregate header name and value bytes in one host request.
pub const MAX_HEADER_BYTES: usize = 16 * 1024;
/// Maximum multipart control fields in one upload.
pub const MAX_MULTIPART_FIELDS: usize = 16;
/// Maximum aggregate multipart control field bytes.
pub const MAX_MULTIPART_FIELD_BYTES: usize = 64 * 1024;
/// Maximum decoded receipt body bytes returned after an upload.
pub const MAX_RECEIPT_BYTES: usize = 64 * 1024;
/// Maximum host steps in one action invocation.
pub const MAX_HOST_STEPS: u32 = 8;
/// Maximum sections per management page.
pub const MAX_SECTIONS: usize = 16;
/// Maximum total rows per management page.
pub const MAX_ROWS: usize = 200;
/// Maximum badges per row.
pub const MAX_BADGES: usize = 4;
/// Maximum parameters or filters.
pub const MAX_PARAMS: usize = 16;

/// A value which can be discarded independently if a future representation cannot be decoded.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Tolerant<T> {
    /// A recognized value.
    Known(T),
    /// An unrecognized representation, serialized as null.
    Unknown,
}
impl<'de, T: DeserializeOwned> Deserialize<'de> for Tolerant<T> {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        Ok(serde_json::from_value(value)
            .map(Self::Known)
            .unwrap_or(Self::Unknown))
    }
}
/// A wire-model validation result with fixed, content-free rule codes.
pub type Check = std::result::Result<(), &'static str>;
/// Validation implemented by every versioned platform envelope.
pub trait Envelope {
    /// Checks the version and structural limits, without truncating presentation strings.
    fn validate(&self) -> Check;
}
/// Constructs a contract error without including plugin or user content.
pub fn violation(export: &str, code: &'static str) -> Error {
    Error::Contract {
        export: export.into(),
        code,
    }
}
/// Checks an envelope version.
pub fn version(v: u32) -> Check {
    if v == VERSION {
        Ok(())
    } else {
        Err("version.unsupported")
    }
}
/// Checks a structural count.
pub fn count(len: usize, maximum: usize) -> Check {
    if len <= maximum {
        Ok(())
    } else {
        Err("limit.count")
    }
}
/// Checks an opaque identifier without altering its meaning.
pub fn id(value: &str) -> Check {
    count(value.len(), MAX_ID_BYTES)
}
/// Checks an opaque parameter map.
pub fn params(values: &std::collections::BTreeMap<String, String>) -> Check {
    count(values.len(), MAX_PARAMS)?;
    for (key, value) in values {
        id(key)?;
        id(value)?;
    }
    Ok(())
}
/// Decodes a bounded request, ignoring unknown fields and rejecting unsupported versions.
///
/// # Errors
/// Returns a contract violation for malformed, oversized or structurally invalid envelopes.
pub fn decode<T: DeserializeOwned + Envelope>(export: &str, bytes: &[u8], max: usize) -> Result<T> {
    if bytes.len() > max {
        return Err(violation(export, "request.too_large"));
    }
    let value: T =
        serde_json::from_slice(bytes).map_err(|_| violation(export, "request.invalid"))?;
    value.validate().map_err(|code| violation(export, code))?;
    Ok(value)
}
/// Encodes a validated response within its byte budget.
///
/// # Errors
/// Returns a contract violation for invalid or oversized responses; JSON errors never expose content.
pub fn encode<T: Serialize + Envelope>(export: &str, value: &T, max: usize) -> Result<Vec<u8>> {
    value.validate().map_err(|code| violation(export, code))?;
    let mut output = BoundedWriter {
        bytes: Vec::new(),
        max,
        exceeded: false,
    };
    if serde_json::to_writer(&mut output, value).is_err() {
        return Err(violation(
            export,
            if output.exceeded {
                "response.too_large"
            } else {
                "response.invalid"
            },
        ));
    }
    Ok(output.bytes)
}

// Serialization stops at the byte limit rather than allocating an oversized second payload.
struct BoundedWriter {
    bytes: Vec<u8>,
    max: usize,
    exceeded: bool,
}
impl std::io::Write for BoundedWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > self.max - self.bytes.len() {
            self.exceeded = true;
            return Err(std::io::Error::other("response.too_large"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
