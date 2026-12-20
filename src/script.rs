//! Versioned bounded-script requests and responses for the protected-source host import.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
/// Feature name the host advertises when the txiki.js `js_runtime_v1` runtime is available.
pub const JS_RUNTIME_V1: &str = "js_runtime_v1";
/// Longest wall-clock deadline a v2 request may ask for.
pub const V2_MAX_TIMEOUT_MS: u32 = 60_000;
/// Default wall-clock deadline for a v2 request.
pub const V2_DEFAULT_TIMEOUT_MS: u32 = 10_000;
/// Longest JavaScript CPU budget a v2 request may ask for.
pub const V2_MAX_CPU_MS: u32 = 15_000;
/// Default JavaScript CPU budget for a v2 request.
pub const V2_DEFAULT_CPU_MS: u32 = 5_000;
/// Smallest heap limit a v2 request may ask for; txiki's bootstrap counts against it.
pub const V2_MIN_HEAP_BYTES: u32 = 4 * 1024 * 1024;
/// Largest heap limit a v2 request may ask for.
pub const V2_MAX_HEAP_BYTES: u32 = 64 * 1024 * 1024;
/// Default heap limit for a v2 request.
pub const V2_DEFAULT_HEAP_BYTES: u32 = 32 * 1024 * 1024;
/// Largest network request budget a v2 script may ask for.
pub const V2_MAX_REQUESTS: u8 = 64;

/// The stable script failure codes shared by protocol v1 and v2.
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
    CpuLimit,
    Unsettled,
    ModuleLoadFailed,
    RequestLimit,
    NetworkRefused,
    /// The host is still unwinding earlier runs and refused this one; retrying later may succeed.
    CapacityExceeded,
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

/// Sends one encoded request through the shared `ito:core/script` import pair and returns the raw response.
fn exchange(bytes: &[u8]) -> Result<Vec<u8>, ScriptError> {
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
        Ok(response_bytes)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = bytes;
        Err(ScriptError::new(ScriptErrorCode::CapabilityUnavailable))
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
    let response = decode_response(&exchange(&bytes)?)?;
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

/// Returns whether the host advertises the `js_runtime_v1` feature; every v2 request depends on it.
///
/// A failed capability query returns `false`, so callers can keep using [`evaluate`]. Each call is
/// a host round trip; callers that check on several paths should cache the result per export call.
#[must_use]
pub fn runtime_available() -> bool {
    crate::protected::features().is_ok_and(|names| names.iter().any(|name| name == JS_RUNTIME_V1))
}

/// How a v2 script's source is evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ScriptKind {
    /// A classic script whose completion value must be a primitive string.
    Script,
    /// An ES module whose awaited `default` export must be a primitive string.
    Module,
}

/// Redirect handling for a v2 script's network requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ScriptRedirect {
    /// Follow redirects only within the requesting site.
    WithinSite,
}

/// Per-operation transmission allowance for a v2 script's network requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptAllowance {
    /// Network transmissions per operation, 1 to 6.
    pub transmissions: u8,
    /// Rate-limit retries per operation, 0 to 2.
    pub rate_limit_retries: u8,
    /// Challenge recoveries per operation, 0 to 1.
    pub challenge_recoveries: u8,
}

/// Network policy for a v2 script. A script without a policy has no network.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptNetwork {
    /// Requests the script may issue, 0 to 64; zero refuses every request.
    pub max_requests: u8,
    /// Redirect handling for those requests.
    pub redirect: ScriptRedirect,
    /// Transmission allowance for each network operation.
    pub allowance: ScriptAllowance,
    /// Host pacing is not exposed to plugins; always sent as `null`.
    #[serde(rename = "pacing")]
    _pacing: Option<()>,
}

impl ScriptNetwork {
    /// Creates a policy that follows redirects within the requesting site.
    #[must_use]
    pub const fn new(max_requests: u8, allowance: ScriptAllowance) -> Self {
        Self {
            max_requests,
            redirect: ScriptRedirect::WithinSite,
            allowance,
            _pacing: None,
        }
    }

    fn within_limits(&self) -> bool {
        // Mirrors the v3 network allowance bounds that the host enforces.
        self.max_requests <= V2_MAX_REQUESTS
            && (1..=6).contains(&self.allowance.transmissions)
            && self.allowance.rate_limit_retries <= 2
            && self.allowance.challenge_recoveries <= 1
    }
}

/// Host-measured counters for one completed v2 script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptStats {
    /// Wall-clock milliseconds the run took.
    pub wall_ms: u32,
    /// JavaScript CPU milliseconds the run used.
    pub cpu_ms: u32,
    /// Network requests the run issued.
    pub requests: u32,
}

/// Successful output of a v2 script run.
#[derive(Clone, PartialEq, Eq)]
pub struct ScriptOutput {
    /// Primitive-string result text, potentially containing derived secret material.
    pub text: String,
    /// Host-measured counters for the run.
    pub stats: ScriptStats,
}

impl fmt::Debug for ScriptOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptOutput")
            .field("text", &"[REDACTED]")
            .field("stats", &self.stats)
            .finish()
    }
}

/// A v2 script request in its `js_runtime_v1` wire form; build one with [`Script`].
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptRequestV2 {
    /// Protocol version, always 2.
    pub v: u8,
    /// Evaluation kind.
    pub kind: ScriptKind,
    /// Complete program text.
    pub source: String,
    /// Origin the script sees as its `location`.
    pub origin: String,
    /// Wall-clock deadline in milliseconds.
    pub timeout_ms: u32,
    /// JavaScript CPU budget in milliseconds.
    pub cpu_ms: u32,
    /// Heap limit in bytes.
    pub heap_bytes: u32,
    /// Maximum UTF-8 result length.
    pub max_output_bytes: u32,
    /// Network policy; `None` is sent as `null` and means no network.
    pub net: Option<ScriptNetwork>,
    /// In-memory modules keyed by specifier.
    pub modules: BTreeMap<String, String>,
}

impl fmt::Debug for ScriptRequestV2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptRequestV2")
            .field("v", &self.v)
            .field("kind", &self.kind)
            .field("source", &"[REDACTED]")
            .field("origin", &self.origin)
            .field("timeout_ms", &self.timeout_ms)
            .field("cpu_ms", &self.cpu_ms)
            .field("heap_bytes", &self.heap_bytes)
            .field("max_output_bytes", &self.max_output_bytes)
            .field("net", &self.net)
            .field("modules", &self.modules.len())
            .finish()
    }
}

impl ScriptRequestV2 {
    fn validate(&self) -> Result<(), ScriptError> {
        let valid = self.v == 2
            && self.source.len() <= MAX_SOURCE_BYTES
            && !self.origin.is_empty()
            && (1..=V2_MAX_TIMEOUT_MS).contains(&self.timeout_ms)
            && (1..=V2_MAX_CPU_MS).contains(&self.cpu_ms)
            && (V2_MIN_HEAP_BYTES..=V2_MAX_HEAP_BYTES).contains(&self.heap_bytes)
            && (1..=MAX_OUTPUT_BYTES).contains(&self.max_output_bytes)
            && self.modules.keys().all(|specifier| !specifier.is_empty())
            && self.net.as_ref().is_none_or(ScriptNetwork::within_limits);
        if valid {
            Ok(())
        } else {
            Err(ScriptError::new(ScriptErrorCode::InvalidRequest))
        }
    }
}

/// Encodes a validated v2 script request within the shared request bound.
///
/// # Errors
/// Returns `InvalidRequest` when a field is out of range or the encoded request exceeds 4 MiB.
pub fn encode_request_v2(request: &ScriptRequestV2) -> Result<Vec<u8>, ScriptError> {
    request.validate()?;
    let bytes = serde_json::to_vec(request)
        .map_err(|_| ScriptError::new(ScriptErrorCode::InvalidRequest))?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(ScriptError::new(ScriptErrorCode::InvalidRequest));
    }
    Ok(bytes)
}

/// Successful v2 result body.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptResultV2 {
    /// Fixed discriminator identifying a primitive-string result.
    pub kind: String,
    /// Result text, potentially containing derived secret material.
    pub text: String,
    /// Host-measured counters for the run.
    pub stats: ScriptStats,
}

impl fmt::Debug for ScriptResultV2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptResultV2")
            .field("kind", &self.kind)
            .field("text", &"[REDACTED]")
            .field("stats", &self.stats)
            .finish()
    }
}

/// Frozen v2 script response envelope; `value` on success, `error` on failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptResponseV2 {
    /// Protocol version, always 2.
    pub v: u8,
    /// Whether the run succeeded.
    pub ok: bool,
    /// Successful result with counters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<ScriptResultV2>,
    /// Stable failure code, present only on failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ScriptErrorBodyV1>,
}

/// Decodes a v2 response and validates its mutually exclusive envelope fields and bounds.
///
/// # Errors
/// Returns `UnsupportedVersion` for a non-v2 envelope and `UnknownProtocol` for any malformed body,
/// including unknown error codes.
pub fn decode_response_v2(bytes: &[u8]) -> Result<ScriptResponseV2, ScriptError> {
    if bytes.len() > MAX_RESPONSE_BYTES {
        return Err(ScriptError::new(ScriptErrorCode::UnknownProtocol));
    }
    let response: ScriptResponseV2 = serde_json::from_slice(bytes)
        .map_err(|_| ScriptError::new(ScriptErrorCode::UnknownProtocol))?;
    if response.v != 2 {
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

/// Builder for one `js_runtime_v1` run. Limits default to the `V2_DEFAULT_*` values and the output
/// bound; the origin has no default and must be set.
pub struct Script {
    kind: ScriptKind,
    source: String,
    origin: Option<String>,
    timeout_ms: u32,
    cpu_ms: u32,
    heap_bytes: u32,
    max_output_bytes: u32,
    network: Option<ScriptNetwork>,
    modules: BTreeMap<String, String>,
}

impl fmt::Debug for Script {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Script")
            .field("kind", &self.kind)
            .field("source", &"[REDACTED]")
            .field("origin", &self.origin)
            .field("timeout_ms", &self.timeout_ms)
            .field("cpu_ms", &self.cpu_ms)
            .field("heap_bytes", &self.heap_bytes)
            .field("max_output_bytes", &self.max_output_bytes)
            .field("network", &self.network)
            .field("modules", &self.modules.len())
            .finish()
    }
}

impl Script {
    /// Starts a classic script whose completion value is the result.
    #[must_use]
    #[allow(clippy::self_named_constructors)]
    pub fn script(source: impl Into<String>) -> Self {
        Self::with_kind(ScriptKind::Script, source.into())
    }

    /// Starts an ES module whose awaited `default` export is the result.
    #[must_use]
    pub fn module(source: impl Into<String>) -> Self {
        Self::with_kind(ScriptKind::Module, source.into())
    }

    fn with_kind(kind: ScriptKind, source: String) -> Self {
        Self {
            kind,
            source,
            origin: None,
            timeout_ms: V2_DEFAULT_TIMEOUT_MS,
            cpu_ms: V2_DEFAULT_CPU_MS,
            heap_bytes: V2_DEFAULT_HEAP_BYTES,
            max_output_bytes: MAX_OUTPUT_BYTES,
            network: None,
            modules: BTreeMap::new(),
        }
    }

    /// Sets the origin the script sees as `location`. Required.
    #[must_use]
    pub fn origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = Some(origin.into());
        self
    }

    /// Sets the wall-clock deadline in milliseconds, 1 to 60,000.
    #[must_use]
    pub fn timeout_ms(mut self, timeout_ms: u32) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    /// Sets the JavaScript CPU budget in milliseconds, 1 to 15,000.
    #[must_use]
    pub fn cpu_ms(mut self, cpu_ms: u32) -> Self {
        self.cpu_ms = cpu_ms;
        self
    }

    /// Sets the heap limit in bytes, from 4 MiB to 64 MiB.
    #[must_use]
    pub fn heap_bytes(mut self, heap_bytes: u32) -> Self {
        self.heap_bytes = heap_bytes;
        self
    }

    /// Sets the maximum UTF-8 result length, 1 to 65,536 bytes.
    #[must_use]
    pub fn max_output_bytes(mut self, max_output_bytes: u32) -> Self {
        self.max_output_bytes = max_output_bytes;
        self
    }

    /// Sets the network policy. Without one the script has no network.
    #[must_use]
    pub fn network(mut self, network: ScriptNetwork) -> Self {
        self.network = Some(network);
        self
    }

    /// Adds an in-memory module under `specifier`, replacing an earlier module with that name.
    #[must_use]
    pub fn module_source(
        mut self,
        specifier: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        self.modules.insert(specifier.into(), source.into());
        self
    }

    /// Runs the script through the host's `js_runtime_v1` capability.
    ///
    /// # Errors
    /// Returns `InvalidRequest` for out-of-range fields before any host call, and otherwise the
    /// host's stable failure code or `CapabilityUnavailable` when the host import is absent.
    pub fn run(self) -> Result<ScriptOutput, ScriptError> {
        let request = self.into_request();
        let bytes = encode_request_v2(&request)?;
        let response = decode_response_v2(&exchange(&bytes)?)?;
        if !response.ok {
            return Err(ScriptError::new(
                response
                    .error
                    .map_or(ScriptErrorCode::UnknownProtocol, |error| error.code),
            ));
        }
        match response.value {
            Some(value) if value.text.len() <= request.max_output_bytes as usize => {
                Ok(ScriptOutput {
                    text: value.text,
                    stats: value.stats,
                })
            }
            _ => Err(ScriptError::new(ScriptErrorCode::UnknownProtocol)),
        }
    }

    fn into_request(self) -> ScriptRequestV2 {
        ScriptRequestV2 {
            v: 2,
            kind: self.kind,
            source: self.source,
            origin: self.origin.unwrap_or_default(),
            timeout_ms: self.timeout_ms,
            cpu_ms: self.cpu_ms,
            heap_bytes: self.heap_bytes,
            max_output_bytes: self.max_output_bytes,
            net: self.network,
            modules: self.modules,
        }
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

#[cfg(test)]
mod v2_tests {
    use super::*;

    fn encoded(configure: impl FnOnce(Script) -> Script) -> Result<Vec<u8>, ScriptError> {
        encode_request_v2(
            &configure(Script::script("1").origin("https://example.site/")).into_request(),
        )
    }

    fn rejected(configure: impl FnOnce(Script) -> Script) -> bool {
        encoded(configure).is_err_and(|error| error.code() == ScriptErrorCode::InvalidRequest)
    }

    fn allowance(
        transmissions: u8,
        rate_limit_retries: u8,
        challenge_recoveries: u8,
    ) -> ScriptAllowance {
        ScriptAllowance {
            transmissions,
            rate_limit_retries,
            challenge_recoveries,
        }
    }

    #[test]
    fn request_matches_the_v2_wire_contract() {
        let network = ScriptNetwork::new(8, allowance(1, 1, 0));
        let bytes = encoded(|script| {
            script
                .network(network)
                .module_source("ito:app/helpers.js", "export const x = 1;")
        })
        .expect("valid request");
        assert_eq!(
            String::from_utf8(bytes).expect("utf-8"),
            r#"{"v":2,"kind":"script","source":"1","origin":"https://example.site/","timeout_ms":10000,"cpu_ms":5000,"heap_bytes":33554432,"max_output_bytes":65536,"net":{"max_requests":8,"redirect":"within_site","allowance":{"transmissions":1,"rate_limit_retries":1,"challenge_recoveries":0},"pacing":null},"modules":{"ito:app/helpers.js":"export const x = 1;"}}"#
        );
    }

    #[test]
    fn absent_network_is_null_and_limit_defaults_are_sent() {
        let text =
            String::from_utf8(encoded(|script| script).expect("valid request")).expect("utf-8");
        assert!(text.contains(r#""net":null,"modules":{}"#));
        assert!(text.contains(
            r#""timeout_ms":10000,"cpu_ms":5000,"heap_bytes":33554432,"max_output_bytes":65536"#
        ));
    }

    #[test]
    fn module_kind_is_sent_on_the_wire() {
        let bytes = encode_request_v2(
            &Script::module("export default 'x';")
                .origin("https://example.site/")
                .into_request(),
        )
        .expect("valid request");
        assert!(
            String::from_utf8(bytes)
                .expect("utf-8")
                .starts_with(r#"{"v":2,"kind":"module","#)
        );
    }

    #[test]
    fn limits_accept_exact_bounds_and_reject_one_past_them() {
        assert!(encoded(|s| s.timeout_ms(1)).is_ok());
        assert!(encoded(|s| s.timeout_ms(V2_MAX_TIMEOUT_MS)).is_ok());
        assert!(rejected(|s| s.timeout_ms(0)));
        assert!(rejected(|s| s.timeout_ms(V2_MAX_TIMEOUT_MS + 1)));
        assert!(encoded(|s| s.cpu_ms(1)).is_ok());
        assert!(encoded(|s| s.cpu_ms(V2_MAX_CPU_MS)).is_ok());
        assert!(rejected(|s| s.cpu_ms(0)));
        assert!(rejected(|s| s.cpu_ms(V2_MAX_CPU_MS + 1)));
        assert!(encoded(|s| s.heap_bytes(V2_MIN_HEAP_BYTES)).is_ok());
        assert!(encoded(|s| s.heap_bytes(V2_MAX_HEAP_BYTES)).is_ok());
        assert!(rejected(|s| s.heap_bytes(V2_MIN_HEAP_BYTES - 1)));
        assert!(rejected(|s| s.heap_bytes(V2_MAX_HEAP_BYTES + 1)));
        assert!(encoded(|s| s.max_output_bytes(1)).is_ok());
        assert!(encoded(|s| s.max_output_bytes(MAX_OUTPUT_BYTES)).is_ok());
        assert!(rejected(|s| s.max_output_bytes(0)));
        assert!(rejected(|s| s.max_output_bytes(MAX_OUTPUT_BYTES + 1)));
        assert!(encoded(|s| s.network(ScriptNetwork::new(0, allowance(1, 0, 0)))).is_ok());
        assert!(
            encoded(|s| s.network(ScriptNetwork::new(V2_MAX_REQUESTS, allowance(6, 2, 1)))).is_ok()
        );
        assert!(rejected(|s| s.network(ScriptNetwork::new(
            V2_MAX_REQUESTS + 1,
            allowance(1, 0, 0)
        ))));
        assert!(rejected(
            |s| s.network(ScriptNetwork::new(8, allowance(0, 0, 0)))
        ));
        assert!(rejected(
            |s| s.network(ScriptNetwork::new(8, allowance(7, 0, 0)))
        ));
        assert!(rejected(
            |s| s.network(ScriptNetwork::new(8, allowance(1, 3, 0)))
        ));
        assert!(rejected(
            |s| s.network(ScriptNetwork::new(8, allowance(1, 0, 2)))
        ));
        assert!(rejected(|s| s.module_source("", "export default 'x';")));
        assert!(rejected(|s| s.origin("")));
        let source_limit = |len: usize| {
            encode_request_v2(
                &Script::script("x".repeat(len))
                    .origin("https://example.site/")
                    .into_request(),
            )
        };
        assert!(source_limit(MAX_SOURCE_BYTES).is_ok());
        assert!(source_limit(MAX_SOURCE_BYTES + 1).is_err());
        assert_eq!(
            encode_request_v2(&Script::script("1").into_request())
                .expect_err("origin is required")
                .code(),
            ScriptErrorCode::InvalidRequest
        );
    }

    #[test]
    fn decodes_success_with_stats() {
        let response = decode_response_v2(
            br#"{"v":2,"ok":true,"value":{"kind":"script_result","text":"hi","stats":{"wall_ms":3,"cpu_ms":2,"requests":1}}}"#,
        )
        .expect("valid success");
        let value = response.value.expect("success carries a value");
        assert_eq!(value.text, "hi");
        assert_eq!(
            value.stats,
            ScriptStats {
                wall_ms: 3,
                cpu_ms: 2,
                requests: 1,
            }
        );
    }

    #[test]
    fn decodes_new_error_codes_and_rejects_unknown_ones() {
        let expected = [
            ("cpu_limit", ScriptErrorCode::CpuLimit),
            ("unsettled", ScriptErrorCode::Unsettled),
            ("module_load_failed", ScriptErrorCode::ModuleLoadFailed),
            ("request_limit", ScriptErrorCode::RequestLimit),
            ("network_refused", ScriptErrorCode::NetworkRefused),
            ("capacity_exceeded", ScriptErrorCode::CapacityExceeded),
        ];
        for (wire, code) in expected {
            let body = format!(r#"{{"v":2,"ok":false,"error":{{"code":"{wire}"}}}}"#);
            let response = decode_response_v2(body.as_bytes()).expect("valid error");
            assert_eq!(response.error.map(|error| error.code), Some(code));
        }
        assert_eq!(
            decode_response_v2(br#"{"v":2,"ok":false,"error":{"code":"made_up"}}"#)
                .expect_err("unknown code")
                .code(),
            ScriptErrorCode::UnknownProtocol
        );
    }

    #[test]
    fn rejects_v1_envelopes_extra_stats_missing_stats_and_oversized_text() {
        assert_eq!(
            decode_response_v2(br#"{"v":1,"ok":false,"error":{"code":"invalid_request"}}"#)
                .expect_err("v1 envelope")
                .code(),
            ScriptErrorCode::UnsupportedVersion
        );
        assert_eq!(
            decode_response_v2(
                br#"{"v":2,"ok":true,"value":{"kind":"script_result","text":"x","stats":{"wall_ms":1,"cpu_ms":1,"requests":0,"extra":1}}}"#,
            )
            .expect_err("extra stats field")
            .code(),
            ScriptErrorCode::UnknownProtocol
        );
        assert_eq!(
            decode_response_v2(br#"{"v":2,"ok":true,"value":{"kind":"script_result","text":"x"}}"#)
                .expect_err("missing stats")
                .code(),
            ScriptErrorCode::UnknownProtocol
        );
        let oversized = format!(
            r#"{{"v":2,"ok":true,"value":{{"kind":"script_result","text":"{}","stats":{{"wall_ms":1,"cpu_ms":1,"requests":0}}}}}}"#,
            "x".repeat(MAX_OUTPUT_BYTES as usize + 1)
        );
        assert_eq!(
            decode_response_v2(oversized.as_bytes())
                .expect_err("oversized text")
                .code(),
            ScriptErrorCode::UnknownProtocol
        );
    }

    #[test]
    fn run_fails_closed_without_host_and_validates_first() {
        assert!(!runtime_available());
        assert_eq!(
            Script::script("1")
                .origin("https://example.site/")
                .run()
                .expect_err("no host import")
                .code(),
            ScriptErrorCode::CapabilityUnavailable
        );
        assert_eq!(
            Script::script("1")
                .run()
                .expect_err("origin is required")
                .code(),
            ScriptErrorCode::InvalidRequest
        );
    }

    const GOLDEN_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/script_v2");
    const GOLDEN_ORIGIN: &str = "https://example.site/";

    fn golden_requests() -> Vec<(&'static str, Vec<u8>)> {
        let cases = [
            (
                "script_no_network",
                Script::script("1").origin(GOLDEN_ORIGIN),
            ),
            (
                "module_in_memory_modules",
                Script::module("import { x } from 'ito:app/helpers.js'; export default String(x);")
                    .origin(GOLDEN_ORIGIN)
                    .module_source("ito:app/helpers.js", "export const x = 1;"),
            ),
            (
                "network_zero_requests",
                Script::script("1")
                    .origin(GOLDEN_ORIGIN)
                    .network(ScriptNetwork::new(0, allowance(1, 0, 0))),
            ),
            (
                "network_max_requests_full_allowance",
                Script::script("1")
                    .origin(GOLDEN_ORIGIN)
                    .network(ScriptNetwork::new(V2_MAX_REQUESTS, allowance(6, 2, 1))),
            ),
            (
                "every_limit_at_maximum",
                Script::script("1")
                    .origin(GOLDEN_ORIGIN)
                    .timeout_ms(V2_MAX_TIMEOUT_MS)
                    .cpu_ms(V2_MAX_CPU_MS)
                    .heap_bytes(V2_MAX_HEAP_BYTES)
                    .max_output_bytes(MAX_OUTPUT_BYTES)
                    .network(ScriptNetwork::new(V2_MAX_REQUESTS, allowance(6, 2, 1))),
            ),
        ];
        cases
            .into_iter()
            .map(|(name, script)| {
                let bytes =
                    encode_request_v2(&script.into_request()).expect("golden request is valid");
                (name, bytes)
            })
            .collect()
    }

    fn golden_path(name: &str) -> std::path::PathBuf {
        std::path::Path::new(GOLDEN_DIR).join(format!("{name}.json"))
    }

    #[test]
    #[ignore = "regenerates the golden fixtures; run with --ignored when the wire changes"]
    fn write_golden_fixtures() {
        std::fs::create_dir_all(GOLDEN_DIR).expect("create golden fixture dir");
        for (name, bytes) in golden_requests() {
            std::fs::write(golden_path(name), bytes).expect("write golden fixture");
        }
    }

    #[test]
    fn golden_fixtures_match_the_encoder() {
        for (name, bytes) in golden_requests() {
            let stored = std::fs::read(golden_path(name))
                .expect("golden fixture exists; run write_golden_fixtures with --ignored");
            assert!(
                stored == bytes,
                "golden fixture {name} drifted from encode_request_v2"
            );
        }
    }
}
