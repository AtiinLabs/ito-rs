//! Versioned protected-source requests, snapshots, and lease operations.

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

/// Maximum encoded protected-source request and response size.
pub const MAX_MESSAGE_BYTES: usize = 4 * 1024 * 1024;
/// Maximum opaque decoded payload size.
pub const MAX_PAYLOAD_BYTES: usize = 8 * 1024;
/// Maximum lifetime for an acquired lease.
pub const MAX_LEASE_MS: u64 = 120_000;

/// Optional host features; import registration alone does not advertise support.
pub mod features {
    /// Cookie-presence queries.
    pub const COOKIE_QUERY_V1: &str = "cookie_query_v1";
    /// Foreground verification leases.
    pub const VERIFICATION_V1: &str = "verification_v1";
    /// Host request scheduling.
    pub const PACING_V1: &str = "pacing_v1";
    /// Browser request-profile synthesis.
    pub const REQUEST_PROFILE_V1: &str = "request_profile_v1";
}

/// A stable protected-source failure code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ProtectedErrorCode {
    UnsupportedVersion,
    UnsupportedOperation,
    InvalidRequest,
    CapabilityUnavailable,
    MissingContext,
    StaleContext,
    Cancelled,
    DeadlineExceeded,
    CapacityExceeded,
    CacheCooldown,
    LeaseStale,
    LeaseReentrant,
    CandidateInvalid,
    BuildTooOld,
    SiteNotPermitted,
    CookieStoreUnavailable,
    ForegroundRequired,
    VerificationCooldown,
    CookieRequirementUnmet,
    InteractionDismissed,
    SolveTimeout,
    SolveFailed,
    RendererCrashed,
    NavigationRefused,
    VerificationUnavailablePinned,
    #[serde(skip)]
    UnknownProtocol,
}

/// A protected-source error with no secret-bearing diagnostic text.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ProtectedError {
    code: ProtectedErrorCode,
    retry_after_ms: Option<u64>,
}
impl ProtectedError {
    /// Creates an error from its stable protocol code.
    #[must_use]
    pub const fn new(code: ProtectedErrorCode) -> Self {
        Self {
            code,
            retry_after_ms: None,
        }
    }
    /// Creates a cooldown error carrying the protocol-approved retry delay.
    #[must_use]
    pub const fn cooldown(retry_after_ms: u64) -> Self {
        Self {
            code: ProtectedErrorCode::CacheCooldown,
            retry_after_ms: Some(retry_after_ms),
        }
    }
    /// Creates a verification cooldown carrying its retry delay.
    #[must_use]
    pub const fn verification_cooldown(retry_after_ms: u64) -> Self {
        Self {
            code: ProtectedErrorCode::VerificationCooldown,
            retry_after_ms: Some(retry_after_ms),
        }
    }
    /// Returns the stable protocol code.
    #[must_use]
    pub const fn code(self) -> ProtectedErrorCode {
        self.code
    }
    /// Returns a cooldown delay, if this error is a cache cooldown.
    #[must_use]
    pub const fn retry_after_ms(self) -> Option<u64> {
        self.retry_after_ms
    }
}
impl fmt::Debug for ProtectedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProtectedError")
            .field("code", &self.code)
            .field("retry_after_ms", &self.retry_after_ms)
            .finish()
    }
}
impl fmt::Display for ProtectedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "protected-source operation failed ({:?})", self.code)
    }
}
impl std::error::Error for ProtectedError {}

/// A validated generic resource identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource(String);
impl Resource {
    /// Validates a resource name against the v1 identifier grammar.
    /// # Errors
    /// Returns `InvalidRequest` when the name is outside the v1 identifier grammar.
    pub fn new(value: impl Into<String>) -> Result<Self, ProtectedError> {
        let value = value.into();
        validate_resource(&value)?;
        Ok(Self(value))
    }
    /// Returns the resource identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Candidate material supplied when committing a refresh lease.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateV1 {
    /// Build identifier.
    pub build_id: String,
    /// Canonical build-order bytes encoded as lowercase hex; required even when null.
    #[serde(deserialize_with = "deserialize_build_order")]
    pub build_order: Option<String>,
    /// Canonical padded standard Base64 opaque payload.
    pub payload_b64: String,
}
impl fmt::Debug for CandidateV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CandidateV1")
            .field("build_id", &self.build_id)
            .field("build_order", &self.build_order)
            .field("payload_b64", &"[REDACTED]")
            .finish()
    }
}
impl CandidateV1 {
    /// Checks candidate fields and decoded payload size before transmission.
    pub fn validate(&self) -> Result<(), ProtectedError> {
        validate_build_id(&self.build_id)?;
        validate_order(self.build_order.as_deref())?;
        validate_base64(&self.payload_b64)?;
        Ok(())
    }
}

/// Immutable published protected material; payload diagnostics are always redacted.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotV1 {
    /// Opaque publication generation.
    pub generation: String,
    /// Build identifier.
    pub build_id: String,
    /// Canonical build-order bytes encoded as lowercase hex; required even when null.
    #[serde(deserialize_with = "deserialize_build_order")]
    pub build_order: Option<String>,
    /// Canonical padded standard Base64 opaque payload.
    pub payload_b64: String,
    /// Host-computed remaining lifetime.
    pub expires_in_ms: u64,
}
impl fmt::Debug for SnapshotV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SnapshotV1")
            .field("generation", &self.generation)
            .field("build_id", &self.build_id)
            .field("build_order", &self.build_order)
            .field("payload_b64", &"[REDACTED]")
            .field("expires_in_ms", &self.expires_in_ms)
            .finish()
    }
}
impl SnapshotV1 {
    /// Validates host snapshot fields and the opaque payload's bounded canonical encoding.
    pub fn validate(&self) -> Result<(), ProtectedError> {
        validate_id(&self.generation)?;
        validate_build_id(&self.build_id)?;
        validate_order(self.build_order.as_deref())?;
        validate_base64(&self.payload_b64)?;
        if !(1..=21_600_000).contains(&self.expires_in_ms) {
            return Err(invalid());
        }
        Ok(())
    }
}

fn deserialize_build_order<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)
}

/// Frozen v1 operation request, with distinct typed layouts per operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", deny_unknown_fields, rename_all = "snake_case")]
#[non_exhaustive]
pub enum ProtectedRequestV1 {
    Capabilities {
        v: u8,
    },
    Acquire {
        v: u8,
        site: String,
        resource: String,
    },
    Commit {
        v: u8,
        lease: String,
        candidate: CandidateV1,
    },
    Fail {
        v: u8,
        lease: String,
        reason: ExtractionFailureV1,
    },
    Invalidate {
        v: u8,
        site: String,
        resource: String,
        generation: String,
        reason: InvalidationReasonV1,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        build_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        build_order: Option<String>,
    },
}

/// Explicit extraction failures which establish the fixed cooldown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ExtractionFailureV1 {
    DiscoveryFailed,
    ModuleUnsupported,
    ScriptFailed,
    InvalidMaterial,
    TransportFailed,
}
/// Reason for invalidating a published generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvalidationReasonV1 {
    /// The server rejected the published material.
    Rejected,
    /// Discovery found a newer ordered build.
    NewBuild,
}

impl ProtectedRequestV1 {
    /// Creates a capabilities query.
    #[must_use]
    pub const fn capabilities() -> Self {
        Self::Capabilities { v: 1 }
    }
    /// Creates a resource acquisition request.
    pub fn acquire(site: impl Into<String>, resource: impl Into<String>) -> Self {
        Self::Acquire {
            v: 1,
            site: site.into(),
            resource: resource.into(),
        }
    }
    /// Creates a lease commit request.
    pub fn commit(lease: impl Into<String>, candidate: CandidateV1) -> Self {
        Self::Commit {
            v: 1,
            lease: lease.into(),
            candidate,
        }
    }
    /// Creates an explicit extraction failure request.
    pub fn fail(lease: impl Into<String>, reason: ExtractionFailureV1) -> Self {
        Self::Fail {
            v: 1,
            lease: lease.into(),
            reason,
        }
    }
    /// Creates an invalidation after rejecting a specific generation.
    pub fn invalidate_rejected(
        site: impl Into<String>,
        resource: impl Into<String>,
        generation: impl Into<String>,
    ) -> Self {
        Self::Invalidate {
            v: 1,
            site: site.into(),
            resource: resource.into(),
            generation: generation.into(),
            reason: InvalidationReasonV1::Rejected,
            build_id: None,
            build_order: None,
        }
    }
    /// Creates an invalidation hint for a strictly newer build.
    pub fn invalidate_new_build(
        site: impl Into<String>,
        resource: impl Into<String>,
        generation: impl Into<String>,
        build_id: impl Into<String>,
        build_order: impl Into<String>,
    ) -> Self {
        Self::Invalidate {
            v: 1,
            site: site.into(),
            resource: resource.into(),
            generation: generation.into(),
            reason: InvalidationReasonV1::NewBuild,
            build_id: Some(build_id.into()),
            build_order: Some(build_order.into()),
        }
    }
}

/// Typed operation-specific success returned in a v1 envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProtectedValueV1 {
    Capabilities { features: Vec<String> },
    Ready { snapshot: SnapshotV1 },
    Lease { lease: String, expires_in_ms: u64 },
    Released,
    Invalidated { changed: bool },
}

impl<'de> Deserialize<'de> for ProtectedValueV1 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ValueVisitor;
        impl<'de> Visitor<'de> for ValueVisitor {
            type Value = ProtectedValueV1;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a strict protected-source v1 success value")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut kind: Option<String> = None;
                let mut features = None;
                let mut snapshot = None;
                let mut lease = None;
                let mut expires_in_ms = None;
                let mut changed = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "kind" if kind.is_none() => kind = Some(map.next_value()?),
                        "features" if features.is_none() => features = Some(map.next_value()?),
                        "snapshot" if snapshot.is_none() => snapshot = Some(map.next_value()?),
                        "lease" if lease.is_none() => lease = Some(map.next_value()?),
                        "expires_in_ms" if expires_in_ms.is_none() => {
                            expires_in_ms = Some(map.next_value()?)
                        }
                        "changed" if changed.is_none() => changed = Some(map.next_value()?),
                        "kind" | "features" | "snapshot" | "lease" | "expires_in_ms"
                        | "changed" => {
                            return Err(de::Error::custom("duplicate protected value field"));
                        }
                        _ => return Err(de::Error::custom("unknown protected value field")),
                    }
                }
                let kind = kind.ok_or_else(|| de::Error::missing_field("kind"))?;
                let extra =
                    |used_features, used_snapshot, used_lease, used_expires, used_changed| {
                        features.is_some() != used_features
                            || snapshot.is_some() != used_snapshot
                            || lease.is_some() != used_lease
                            || expires_in_ms.is_some() != used_expires
                            || changed.is_some() != used_changed
                    };
                match kind.as_str() {
                    "capabilities" if !extra(true, false, false, false, false) => {
                        Ok(ProtectedValueV1::Capabilities {
                            features: features
                                .ok_or_else(|| de::Error::missing_field("features"))?,
                        })
                    }
                    "ready" if !extra(false, true, false, false, false) => {
                        Ok(ProtectedValueV1::Ready {
                            snapshot: snapshot
                                .ok_or_else(|| de::Error::missing_field("snapshot"))?,
                        })
                    }
                    "lease" if !extra(false, false, true, true, false) => {
                        Ok(ProtectedValueV1::Lease {
                            lease: lease.ok_or_else(|| de::Error::missing_field("lease"))?,
                            expires_in_ms: expires_in_ms
                                .ok_or_else(|| de::Error::missing_field("expires_in_ms"))?,
                        })
                    }
                    "released" if !extra(false, false, false, false, false) => {
                        Ok(ProtectedValueV1::Released)
                    }
                    "invalidated" if !extra(false, false, false, false, true) => {
                        Ok(ProtectedValueV1::Invalidated {
                            changed: changed.ok_or_else(|| de::Error::missing_field("changed"))?,
                        })
                    }
                    _ => Err(de::Error::custom("invalid protected value fields")),
                }
            }
        }
        deserializer.deserialize_map(ValueVisitor)
    }
}
/// Frozen protected failure body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtectedErrorBodyV1 {
    /// Stable error code.
    pub code: ProtectedErrorCode,
    /// Present only for cache cooldown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after_ms: Option<u64>,
}
/// Frozen JSON response envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtectedResponseV1 {
    /// Protocol version.
    pub v: u8,
    /// Whether operation succeeded.
    pub ok: bool,
    /// Success value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<ProtectedValueV1>,
    /// Failure value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ProtectedErrorBodyV1>,
}

/// Encodes a typed request after enforcing its version and operation-specific constraints.
pub fn encode_request(request: &ProtectedRequestV1) -> Result<Vec<u8>, ProtectedError> {
    let version = match request {
        ProtectedRequestV1::Capabilities { v }
        | ProtectedRequestV1::Acquire { v, .. }
        | ProtectedRequestV1::Commit { v, .. }
        | ProtectedRequestV1::Fail { v, .. }
        | ProtectedRequestV1::Invalidate { v, .. } => *v,
    };
    if version != 1 {
        return Err(ProtectedError::new(ProtectedErrorCode::UnsupportedVersion));
    }
    match request {
        ProtectedRequestV1::Acquire { site, resource, .. }
        | ProtectedRequestV1::Invalidate { site, resource, .. } => {
            validate_site(site)?;
            validate_resource(resource)?;
        }
        _ => (),
    }
    match request {
        ProtectedRequestV1::Commit {
            lease, candidate, ..
        } => {
            validate_id(lease)?;
            candidate.validate()?;
        }
        ProtectedRequestV1::Fail { lease, .. } => validate_id(lease)?,
        ProtectedRequestV1::Invalidate { generation, .. } => validate_id(generation)?,
        _ => (),
    }
    if let ProtectedRequestV1::Invalidate {
        reason,
        build_id,
        build_order,
        ..
    } = request
    {
        match (reason, build_id.as_deref(), build_order.as_deref()) {
            (InvalidationReasonV1::Rejected, None, None) => (),
            (InvalidationReasonV1::NewBuild, Some(build_id), Some(build_order)) => {
                validate_build_id(build_id)?;
                validate_order(Some(build_order))?;
            }
            _ => return Err(invalid()),
        }
    }
    let bytes = serde_json::to_vec(request).map_err(|_| invalid())?;
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(invalid());
    }
    Ok(bytes)
}

/// Decodes and validates a frozen v1 envelope, rejecting unknown/duplicate fields and codes.
pub fn decode_response(bytes: &[u8]) -> Result<ProtectedResponseV1, ProtectedError> {
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(unknown());
    }
    let response: ProtectedResponseV1 = serde_json::from_slice(bytes).map_err(|_| unknown())?;
    if response.v != 1 {
        return Err(ProtectedError::new(ProtectedErrorCode::UnsupportedVersion));
    }
    match (response.ok, response.value.as_ref(), response.error) {
        (true, Some(value), None) => {
            if let ProtectedValueV1::Ready { snapshot } = value {
                snapshot.validate()?;
            }
            if let ProtectedValueV1::Lease {
                lease,
                expires_in_ms,
            } = value
            {
                validate_id(lease)?;
                if *expires_in_ms == 0 || *expires_in_ms > MAX_LEASE_MS {
                    return Err(unknown());
                }
            }
            Ok(response)
        }
        (false, None, Some(error))
            if (error.retry_after_ms.is_none()
                || error.code == ProtectedErrorCode::CacheCooldown)
                && error.retry_after_ms.is_none_or(|ms| ms <= 60_000) =>
        {
            Ok(response)
        }
        _ => Err(unknown()),
    }
}

/// Calls the v1 host protected-source import and returns its typed success or stable error.
///
/// # Errors
/// Returns a stable typed error for an unavailable capability, host failure, or malformed response.
pub fn call(request: &ProtectedRequestV1) -> Result<ProtectedValueV1, ProtectedError> {
    let bytes = encode_request(request)?;
    #[cfg(target_arch = "wasm32")]
    {
        let len = i32::try_from(bytes.len()).map_err(|_| invalid())?;
        // SAFETY: the host consumes this live byte slice synchronously during call_v1.
        let response_len = unsafe { crate::host::protected::call_v1(bytes.as_ptr() as i32, len) };
        if response_len <= 0 || response_len as usize > MAX_MESSAGE_BYTES {
            return Err(unknown());
        }
        let mut response_bytes = vec![0; response_len as usize];
        // SAFETY: response_bytes is writable for exactly the validated response length.
        let read = unsafe {
            crate::host::protected::read_v1(response_bytes.as_mut_ptr() as i32, response_len)
        };
        if read != response_len {
            return Err(unknown());
        }
        return interpret_response(request, &response_bytes);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = bytes;
        Err(ProtectedError::new(
            ProtectedErrorCode::CapabilityUnavailable,
        ))
    }
}

/// Returns the host's advertised protected-source feature names; unknown names may be ignored.
///
/// # Errors
/// Returns a stable typed error when the host lacks the protected-source capability.
pub fn features() -> Result<Vec<String>, ProtectedError> {
    match call(&ProtectedRequestV1::capabilities())? {
        ProtectedValueV1::Capabilities { features } => Ok(features),
        _ => Err(unknown()),
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn interpret_response(
    request: &ProtectedRequestV1,
    bytes: &[u8],
) -> Result<ProtectedValueV1, ProtectedError> {
    let response = decode_response(bytes)?;
    if !response.ok {
        let error = response.error.ok_or_else(unknown)?;
        return Err(if let Some(ms) = error.retry_after_ms {
            ProtectedError::cooldown(ms)
        } else {
            ProtectedError::new(error.code)
        });
    }
    let value = response.value.ok_or_else(unknown)?;
    if !response_matches(request, &value) {
        return Err(unknown());
    }
    Ok(value)
}

#[cfg(any(target_arch = "wasm32", test))]
fn response_matches(request: &ProtectedRequestV1, value: &ProtectedValueV1) -> bool {
    match request {
        ProtectedRequestV1::Capabilities { .. } => {
            matches!(value, ProtectedValueV1::Capabilities { .. })
        }
        ProtectedRequestV1::Acquire { .. } => matches!(
            value,
            ProtectedValueV1::Ready { .. } | ProtectedValueV1::Lease { .. }
        ),
        ProtectedRequestV1::Commit { .. } => matches!(value, ProtectedValueV1::Ready { .. }),
        ProtectedRequestV1::Fail { .. } => matches!(value, ProtectedValueV1::Released),
        ProtectedRequestV1::Invalidate { .. } => {
            matches!(value, ProtectedValueV1::Invalidated { .. })
        }
    }
}

/// Acquires material, refreshes only when elected leader, and releases failed leases.
pub fn get_or_refresh<A, X, C, F>(
    mut acquire: A,
    mut extract: X,
    mut commit: C,
    mut fail: F,
) -> Result<SnapshotV1, ProtectedError>
where
    A: FnMut() -> Result<ProtectedValueV1, ProtectedError>,
    X: FnMut() -> Result<CandidateV1, (ExtractionFailureV1, ProtectedError)>,
    C: FnMut(&str, CandidateV1) -> Result<ProtectedValueV1, ProtectedError>,
    F: FnMut(&str, ExtractionFailureV1) -> Result<ProtectedValueV1, ProtectedError>,
{
    match acquire()? {
        ProtectedValueV1::Ready { snapshot } => {
            snapshot.validate()?;
            Ok(snapshot)
        }
        ProtectedValueV1::Lease {
            lease,
            expires_in_ms,
        } => {
            validate_id(&lease)?;
            if expires_in_ms == 0 || expires_in_ms > MAX_LEASE_MS {
                return Err(unknown());
            }
            match extract() {
                Ok(candidate) => match commit(&lease, candidate)? {
                    ProtectedValueV1::Ready { snapshot } => {
                        snapshot.validate()?;
                        Ok(snapshot)
                    }
                    _ => Err(unknown()),
                },
                Err((reason, error)) => {
                    if matches!(
                        error.code(),
                        ProtectedErrorCode::Cancelled | ProtectedErrorCode::DeadlineExceeded
                    ) {
                        return Err(error);
                    }
                    match fail(&lease, reason)? {
                        ProtectedValueV1::Released => Err(error),
                        _ => Err(unknown()),
                    }
                }
            }
        }
        _ => Err(unknown()),
    }
}

/// Runs production acquisition and release using the host imports.
pub fn get_or_refresh_with<X>(
    request: &ProtectedRequestV1,
    extract: X,
) -> Result<SnapshotV1, ProtectedError>
where
    X: FnMut() -> Result<CandidateV1, (ExtractionFailureV1, ProtectedError)>,
{
    get_or_refresh(
        || call(request),
        extract,
        |lease, candidate| call(&ProtectedRequestV1::commit(lease, candidate)),
        |lease, reason| call(&ProtectedRequestV1::fail(lease, reason)),
    )
}

pub(crate) fn invalid() -> ProtectedError {
    ProtectedError::new(ProtectedErrorCode::InvalidRequest)
}
pub(crate) fn unknown() -> ProtectedError {
    ProtectedError::new(ProtectedErrorCode::UnknownProtocol)
}
pub(crate) fn validate_site(site: &str) -> Result<(), ProtectedError> {
    let Some(authority) = site.strip_prefix("https://") else {
        return Err(invalid());
    };
    if authority.is_empty()
        || authority
            .bytes()
            .any(|b| matches!(b, b'@' | b'?' | b'#' | b'\\'))
        || !authority.is_ascii()
    {
        return Err(invalid());
    }
    if let Some(path_start) = authority.find('/')
        && &authority[path_start..] != "/"
    {
        return Err(invalid());
    }
    Ok(())
}
pub(crate) fn validate_id(id: &str) -> Result<(), ProtectedError> {
    if id.len() != 32
        || !id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(invalid());
    }
    Ok(())
}
fn validate_resource(resource: &str) -> Result<(), ProtectedError> {
    if !(1..=64).contains(&resource.len())
        || !resource
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(invalid());
    }
    Ok(())
}
fn validate_build_id(build_id: &str) -> Result<(), ProtectedError> {
    if !(1..=128).contains(&build_id.len())
        || !build_id.bytes().all(|byte| (0x20..=0x7e).contains(&byte))
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_order(order: Option<&str>) -> Result<(), ProtectedError> {
    if let Some(order) = order
        && (order.is_empty()
            || order.len() > 64
            || !order.len().is_multiple_of(2)
            || !order
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            || (order.len() > 2 && order.starts_with("00")))
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_base64(value: &str) -> Result<(), ProtectedError> {
    if !value.len().is_multiple_of(4) || value.len() > MAX_PAYLOAD_BYTES.div_ceil(3) * 4 {
        return Err(invalid());
    }
    let bytes = value.as_bytes();
    let padding = bytes.iter().rev().take_while(|b| **b == b'=').count();
    if padding > 2
        || bytes[..bytes.len().saturating_sub(padding)]
            .iter()
            .any(|b| !(b.is_ascii_alphanumeric() || *b == b'+' || *b == b'/'))
    {
        return Err(invalid());
    }
    let decoded = value.len() / 4 * 3 - padding;
    if decoded > MAX_PAYLOAD_BYTES {
        return Err(invalid());
    }
    if padding == 1 && bytes.len() >= 4 && !b"AEIMQUYcgkosw048".contains(&bytes[bytes.len() - 2]) {
        return Err(invalid());
    }
    if padding == 2 && bytes.len() >= 4 && !b"AQgw".contains(&bytes[bytes.len() - 3]) {
        return Err(invalid());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn invalidation_requests_match_frozen_json() {
        let rejected =
            ProtectedRequestV1::invalidate_rejected("https://comix.to", "comix.signing.v1", ID);
        let newer = ProtectedRequestV1::invalidate_new_build(
            "https://comix.to",
            "comix.signing.v1",
            ID,
            "abc124",
            "0123abce",
        );
        let fixtures = [
            (
                rejected,
                serde_json::json!({
                    "v": 1, "op": "invalidate", "site": "https://comix.to",
                    "resource": "comix.signing.v1", "generation": ID, "reason": "rejected"
                }),
            ),
            (
                newer,
                serde_json::json!({
                    "v": 1, "op": "invalidate", "site": "https://comix.to",
                    "resource": "comix.signing.v1", "generation": ID, "reason": "new_build",
                    "build_id": "abc124", "build_order": "0123abce"
                }),
            ),
        ];
        for (request, expected) in fixtures {
            let encoded = encode_request(&request).expect("valid invalidation");
            let actual: serde_json::Value = serde_json::from_slice(&encoded).expect("JSON request");
            assert_eq!(
                actual, expected,
                "invalidation must match the host's frozen layout"
            );
            assert_eq!(
                serde_json::from_value::<ProtectedRequestV1>(expected)
                    .expect("frozen fixture decodes"),
                request,
            );
        }
    }

    #[test]
    fn build_order_is_required_even_when_null() {
        let candidate_null = r#"{"build_id":"abc123","build_order":null,"payload_b64":"AQ=="}"#;
        let candidate_missing = r#"{"build_id":"abc123","payload_b64":"AQ=="}"#;
        assert_eq!(
            serde_json::from_str::<CandidateV1>(candidate_null)
                .expect("explicit null")
                .build_order,
            None,
        );
        assert!(serde_json::from_str::<CandidateV1>(candidate_missing).is_err());
        let snapshot_null = format!(
            r#"{{"generation":"{ID}","build_id":"abc123","build_order":null,"payload_b64":"AQ==","expires_in_ms":1000}}"#
        );
        let snapshot_missing = format!(
            r#"{{"generation":"{ID}","build_id":"abc123","payload_b64":"AQ==","expires_in_ms":1000}}"#
        );
        assert_eq!(
            serde_json::from_str::<SnapshotV1>(&snapshot_null)
                .expect("explicit null")
                .build_order,
            None,
        );
        assert!(serde_json::from_str::<SnapshotV1>(&snapshot_missing).is_err());
        let response = format!(
            r#"{{"v":1,"ok":true,"value":{{"kind":"ready","snapshot":{snapshot_missing}}}}}"#
        );
        assert!(decode_response(response.as_bytes()).is_err());
    }
    #[test]
    fn wire_validates_strict_envelopes_and_redacts_payload() {
        let snap = SnapshotV1 {
            generation: ID.into(),
            build_id: "build-1".into(),
            build_order: Some("00".into()),
            payload_b64: "c2VjcmV0".into(),
            expires_in_ms: 10,
        };
        snap.validate().expect("valid snapshot");
        assert!(!format!("{snap:?}").contains("c2VjcmV0"));
        assert!(decode_response(br#"{"v":1,"ok":true,"value":{"kind":"released"}}"#).is_ok());
        assert!(
            decode_response(br#"{"v":1,"ok":false,"error":{"code":"cache_cooldown"}}"#).is_ok()
        );
        assert!(
            decode_response(
                br#"{"v":1,"ok":false,"error":{"code":"invalid_request","retry_after_ms":1}}"#
            )
            .is_err()
        );
        assert!(
            decode_response(br#"{"v":1,"v":1,"ok":true,"value":{"kind":"released"},"error":null}"#)
                .is_err()
        );
        assert!(
            decode_response(
                br#"{"v":1,"ok":true,"value":{"kind":"released","extra":true},"error":null}"#
            )
            .is_err()
        );
        assert!(decode_response(&vec![b' '; MAX_MESSAGE_BYTES + 1]).is_err());
    }
    #[test]
    fn request_and_candidate_bounds_are_checked() {
        let mut candidate = CandidateV1 {
            build_id: "ok".into(),
            build_order: None,
            payload_b64: "!!!!".into(),
        };
        assert!(candidate.validate().is_err());
        candidate.payload_b64 = "c2VjcmV0".into();
        let bytes =
            encode_request(&ProtectedRequestV1::commit(ID, candidate)).expect("valid request");
        assert_eq!(
            serde_json::from_slice::<ProtectedRequestV1>(&bytes).expect("request decode"),
            serde_json::from_slice(&bytes).expect("same request")
        );
        assert!(
            serde_json::from_str::<ProtectedRequestV1>(
                r#"{"op":"capabilities","v":1,"extra":true}"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<ProtectedRequestV1>(r#"{"op":"capabilities","v":1,"v":1}"#)
                .is_err()
        );
    }
    #[test]
    fn leader_commits_and_extraction_failure_releases() {
        let candidate = CandidateV1 {
            build_id: "build".into(),
            build_order: Some("01".into()),
            payload_b64: "AQ==".into(),
        };
        let expected = SnapshotV1 {
            generation: ID.into(),
            build_id: "build".into(),
            build_order: Some("01".into()),
            payload_b64: "AQ==".into(),
            expires_in_ms: 1_000,
        };
        let got = get_or_refresh(
            || {
                Ok(ProtectedValueV1::Lease {
                    lease: ID.into(),
                    expires_in_ms: 1_000,
                })
            },
            || Ok(candidate.clone()),
            |lease, _| {
                assert_eq!(lease, ID);
                Ok(ProtectedValueV1::Ready {
                    snapshot: expected.clone(),
                })
            },
            |_, _| Ok(ProtectedValueV1::Released),
        )
        .expect("leader commits material");
        assert_eq!(got, expected);

        let failure = ProtectedError::new(ProtectedErrorCode::CandidateInvalid);
        let got = get_or_refresh(
            || {
                Ok(ProtectedValueV1::Lease {
                    lease: ID.into(),
                    expires_in_ms: 1_000,
                })
            },
            || Err((ExtractionFailureV1::DiscoveryFailed, failure)),
            |_, _| Ok(ProtectedValueV1::Released),
            |lease, reason| {
                assert_eq!(lease, ID);
                assert_eq!(reason, ExtractionFailureV1::DiscoveryFailed);
                Ok(ProtectedValueV1::Released)
            },
        )
        .expect_err("extraction error is returned after release");
        assert_eq!(got, failure);
    }
    #[test]
    fn cancellation_does_not_establish_failure_cooldown() {
        let cancelled = ProtectedError::new(ProtectedErrorCode::Cancelled);
        let got = get_or_refresh(
            || {
                Ok(ProtectedValueV1::Lease {
                    lease: ID.into(),
                    expires_in_ms: 1_000,
                })
            },
            || Err((ExtractionFailureV1::ScriptFailed, cancelled)),
            |_, _| Ok(ProtectedValueV1::Released),
            |_, _| Err(ProtectedError::new(ProtectedErrorCode::InvalidRequest)),
        )
        .expect_err("cancelled extraction remains cancelled");
        assert_eq!(got, cancelled);
    }

    #[test]
    fn host_responses_must_match_operation_and_preserve_cooldown() {
        let request = ProtectedRequestV1::fail(ID, ExtractionFailureV1::ScriptFailed);
        let released = br#"{"v":1,"ok":true,"value":{"kind":"released"}}"#;
        assert_eq!(
            interpret_response(&request, released).expect("matching response"),
            ProtectedValueV1::Released
        );
        let wrong = br#"{"v":1,"ok":true,"value":{"kind":"invalidated","changed":true}}"#;
        assert_eq!(
            interpret_response(&request, wrong)
                .expect_err("mismatched response")
                .code(),
            ProtectedErrorCode::UnknownProtocol
        );
        let cooldown =
            br#"{"v":1,"ok":false,"error":{"code":"cache_cooldown","retry_after_ms":42}}"#;
        let error = interpret_response(&request, cooldown).expect_err("cooldown");
        assert_eq!(error.retry_after_ms(), Some(42));
    }
}
