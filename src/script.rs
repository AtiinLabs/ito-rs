//! Versioned bounded-script requests and responses for the protected-source host import.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Maximum encoded script request accepted by the v1 host protocol.
pub const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;
/// Maximum UTF-8 source accepted by the v1 host protocol.
pub const MAX_SOURCE_BYTES: usize = 512 * 1024;
/// Maximum result text requested from the v1 host protocol.
pub const MAX_OUTPUT_BYTES: u32 = 65_536;
/// Longest wall-clock deadline a v1 request may ask for. Hosts also bound the work with fuel, so
/// this only caps how long a slow device may take on legitimate work.
pub const MAX_TIMEOUT_MS: u32 = 10_000;
/// Maximum encoded response accepted from the v1 host protocol.
pub const MAX_RESPONSE_BYTES: usize = 512 * 1024;

/// The supported v1 script failure codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ScriptErrorCode {
    UnsupportedVersion,
    UnsupportedOperation,
    InvalidRequest,
    CapabilityUnavailable,
    MissingContext,
    StaleContext,
    Cancelled,
    DeadlineExceeded,
    SourceLimit,
    HeapLimit,
    StackLimit,
    OutputLimit,
    ScriptSyntax,
    ScriptException,
    InvalidResult,
    #[serde(skip)]
    UnknownProtocol,
}

/// A safe, protocol-only script error; it never contains guest text or diagnostics.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ScriptError {
    code: ScriptErrorCode,
}

impl ScriptError {
    /// Creates an error containing only its stable protocol code.
    #[must_use]
    pub const fn new(code: ScriptErrorCode) -> Self {
        Self { code }
    }

    /// Returns the stable protocol code.
    #[must_use]
    pub const fn code(self) -> ScriptErrorCode {
        self.code
    }
}

impl fmt::Debug for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptError")
            .field("code", &self.code)
            .finish()
    }
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "script operation failed ({:?})", self.code)
    }
}

impl std::error::Error for ScriptError {}

/// A frozen v1 script evaluation request.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptRequestV1 {
    /// Protocol version, always 1.
    pub v: u8,
    /// Complete program; result must be a primitive JavaScript string.
    pub source: String,
    /// Requested execution timeout in milliseconds.
    pub timeout_ms: u32,
    /// Maximum UTF-8 result length.
    pub max_output_bytes: u32,
}

impl fmt::Debug for ScriptRequestV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptRequestV1")
            .field("v", &self.v)
            .field("source", &"[REDACTED]")
            .field("timeout_ms", &self.timeout_ms)
            .field("max_output_bytes", &self.max_output_bytes)
            .finish()
    }
}

impl ScriptRequestV1 {
    /// Creates a request after checking all fixed v1 bounds.
    ///
    /// # Errors
    /// Returns `InvalidRequest` when a requested limit exceeds the v1 bounds.
    pub fn new(
        source: String,
        timeout_ms: u32,
        max_output_bytes: u32,
    ) -> Result<Self, ScriptError> {
        if source.len() > MAX_SOURCE_BYTES
            || timeout_ms == 0
            || timeout_ms > MAX_TIMEOUT_MS
            || max_output_bytes == 0
            || max_output_bytes > MAX_OUTPUT_BYTES
        {
            return Err(ScriptError::new(ScriptErrorCode::InvalidRequest));
        }
        Ok(Self {
            v: 1,
            source,
            timeout_ms,
            max_output_bytes,
        })
    }
}

/// Successful primitive-string output from a bounded evaluation.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptResultV1 {
    /// Fixed discriminator identifying a primitive-string result.
    pub kind: String,
    /// Result text, potentially containing derived secret material.
    pub text: String,
}

impl fmt::Debug for ScriptResultV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptResultV1")
            .field("kind", &self.kind)
            .field("text", &"[REDACTED]")
            .finish()
    }
}
/// Script success value, with no free-form diagnostic field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptResponseV1 {
    /// Protocol version, always 1.
    pub v: u8,
    /// Whether evaluation succeeded.
    pub ok: bool,
    /// Successful script result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<ScriptResultV1>,
    /// Stable failure code, required only on failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ScriptErrorBodyV1>,
}

/// Frozen v1 script response envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptErrorBodyV1 {
    /// Stable code; unknown strings reject the response.
    pub code: ScriptErrorCode,
}
/// Encodes a validated script request within the fixed v1 request bound.
pub fn encode_request(request: &ScriptRequestV1) -> Result<Vec<u8>, ScriptError> {
    if request.v != 1
        || request.source.len() > MAX_SOURCE_BYTES
        || request.timeout_ms == 0
        || request.timeout_ms > MAX_TIMEOUT_MS
        || request.max_output_bytes == 0
        || request.max_output_bytes > MAX_OUTPUT_BYTES
    {
        return Err(ScriptError::new(ScriptErrorCode::InvalidRequest));
    }
    let bytes = serde_json::to_vec(request)
        .map_err(|_| ScriptError::new(ScriptErrorCode::InvalidRequest))?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(ScriptError::new(ScriptErrorCode::InvalidRequest));
    }
    Ok(bytes)
}

/// Decodes a v1 response and validates its mutually exclusive envelope fields and bounds.
pub fn decode_response(bytes: &[u8]) -> Result<ScriptResponseV1, ScriptError> {
    if bytes.len() > MAX_RESPONSE_BYTES {
        return Err(ScriptError::new(ScriptErrorCode::UnknownProtocol));
    }
    let response: ScriptResponseV1 = serde_json::from_slice(bytes)
        .map_err(|_| ScriptError::new(ScriptErrorCode::UnknownProtocol))?;
    if response.v != 1 {
        return Err(ScriptError::new(ScriptErrorCode::UnsupportedVersion));
    }
    match (response.ok, response.value.as_ref(), response.error) {
        (true, Some(value), None)
            if value.kind == "script_result" && value.text.len() <= MAX_OUTPUT_BYTES as usize =>
        {
            Ok(response)
        }
        (false, None, Some(_)) => Ok(response),
        _ => Err(ScriptError::new(ScriptErrorCode::UnknownProtocol)),
    }
}

/// Sends a bounded request through the v1 host import and returns its primitive string result.
///
/// # Errors
/// Returns a stable protocol code for unavailable imports, malformed responses, or host failures.
pub fn evaluate(
    source: &str,
    timeout_ms: u32,
    max_output_bytes: u32,
) -> Result<String, ScriptError> {
    let request = ScriptRequestV1::new(source.to_owned(), timeout_ms, max_output_bytes)?;
    let bytes = encode_request(&request)?;
    #[cfg(target_arch = "wasm32")]
    {
        let len = i32::try_from(bytes.len())
            .map_err(|_| ScriptError::new(ScriptErrorCode::InvalidRequest))?;
        // SAFETY: the host consumes this live byte slice synchronously for the duration of the call.
        let response_len = unsafe { crate::host::script::eval_v1(bytes.as_ptr() as i32, len) };
        if response_len <= 0 || response_len as usize > MAX_RESPONSE_BYTES {
            return Err(ScriptError::new(ScriptErrorCode::UnknownProtocol));
        }
        let mut response_bytes = vec![0; response_len as usize];
        // SAFETY: response_bytes is writable for exactly the validated response length.
        let read = unsafe {
            crate::host::script::read_v1(response_bytes.as_mut_ptr() as i32, response_len)
        };
        if read != response_len {
            return Err(ScriptError::new(ScriptErrorCode::UnknownProtocol));
        }
        let response = decode_response(&response_bytes)?;
        if !response.ok {
            return Err(ScriptError::new(
                response
                    .error
                    .map_or(ScriptErrorCode::UnknownProtocol, |error| error.code),
            ));
        }
        match response.value {
            Some(value) if value.text.len() <= max_output_bytes as usize => Ok(value.text),
            _ => Err(ScriptError::new(ScriptErrorCode::UnknownProtocol)),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = bytes;
        Err(ScriptError::new(ScriptErrorCode::CapabilityUnavailable))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_round_trip_and_limits() {
        let request = ScriptRequestV1::new("'ready'".into(), 2_000, MAX_OUTPUT_BYTES)
            .expect("valid bounded request");
        let encoded = encode_request(&request).expect("request encodes");
        assert_eq!(
            serde_json::from_slice::<ScriptRequestV1>(&encoded).expect("request decodes"),
            request
        );
        assert!(!format!("{request:?}").contains("'ready'"));
        assert!(ScriptRequestV1::new("x".repeat(MAX_SOURCE_BYTES + 1), 1, 1).is_err());
    }

    #[test]
    fn response_rejects_extra_duplicate_and_oversized_data() {
        for bad in [br#"{"v":1,"ok":true,"value":{"kind":"script_result","text":"x","extra":1},"error":null}"#.as_slice(), br#"{"v":1,"v":1,"ok":true,"value":{"kind":"script_result","text":"x"},"error":null}"#.as_slice()] {
            assert!(decode_response(bad).is_err());
        }
        assert!(decode_response(&vec![b' '; MAX_RESPONSE_BYTES + 1]).is_err());
        let too_long = format!(
            r#"{{"v":1,"ok":true,"value":{{"kind":"script_result","text":"{}"}},"error":null}}"#,
            "x".repeat(MAX_OUTPUT_BYTES as usize + 1)
        );
        assert!(decode_response(too_long.as_bytes()).is_err());
        assert!(
            decode_response(
                br#"{"v":1,"ok":true,"value":{"kind":"script_result","text":"ready"}}"#
            )
            .is_ok()
        );
    }
}
