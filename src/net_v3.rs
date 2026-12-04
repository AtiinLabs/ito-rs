//! Versioned Postcard network requests with redirect policy and final-response URL metadata.

#[cfg(target_arch = "wasm32")]
use crate::host;
use crate::net::{MAX_BATCH, NetRequest};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};
use std::{collections::HashMap, fmt};

/// Capability name advertised for final-URL-aware v3 network operations.
pub const FEATURE_NET_V3: &str = "net_v3";
/// Host-enforced maximum redirect hops in the v3 protocol.
pub const MAX_REDIRECTS: u8 = 10;

/// Fetch-kind wire values. Non-default profiles require the `request_profile_v1` host capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(i32)]
#[non_exhaustive]
pub enum FetchKindV3 {
    None = 0,
    Document = 1,
    Script = 2,
    Xhr = 3,
    Image = 4,
}

/// Referrer-policy wire values. Non-default profiles require the `request_profile_v1` capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(i32)]
#[non_exhaustive]
pub enum ReferrerPolicyV3 {
    BrowserDefault = 0,
    NoReferrer = 1,
    OriginOnly = 2,
}

/// Redirect-policy wire values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(i32)]
#[non_exhaustive]
pub enum RedirectV3 {
    FollowWithinSite = 0,
    Refuse = 1,
    FollowAny = 2,
}

/// Stable host failure codes in the v3 response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(i32)]
#[non_exhaustive]
pub enum NetFailureV3 {
    Network = 1,
    Cancelled = 2,
    TimedOut = 3,
    AdmissionRefused = 4,
    BudgetExhausted = 5,
    QueueDeadline = 6,
    ResponseTooLarge = 7,
    InvalidRequest = 8,
    ForegroundRequired = 9,
    RedirectRefused = 10,
    PacingUnavailable = 11,
}

/// Request transmission allowance encoded in the v3 request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllowanceV3 {
    /// Maximum network transmissions.
    pub transmissions: u8,
    /// Maximum rate-limit retry count.
    pub rate_limit_retries: u8,
    /// Maximum challenge recovery count.
    pub challenge_recoveries: u8,
}

/// Optional host pacing parameters. Requires the `pacing_v1` capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacingV3 {
    /// Concurrent admission permits.
    pub permits: u32,
    /// Admission window in milliseconds.
    pub window_ms: u32,
    /// Minimum gap between transmissions in milliseconds.
    pub min_gap_ms: u32,
    /// Maximum jitter in milliseconds.
    pub jitter_ms: u32,
    /// Maximum time queued for admission in milliseconds.
    pub max_queue_wait_ms: u32,
}

/// Frozen v3 request policy, serialized in declared field order.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestPolicyV3 {
    /// Request fetch kind.
    pub fetch_kind: FetchKindV3,
    /// Optional script initiator URL.
    pub initiator: Option<String>,
    /// Referrer policy.
    pub referrer_policy: ReferrerPolicyV3,
    /// Redirect handling mode.
    pub redirect: RedirectV3,
    /// Maximum redirect hops, at most ten.
    pub max_redirects: u8,
    /// Optional scheduler policy.
    pub pacing: Option<PacingV3>,
    /// Per-operation retry/transmission allowance.
    pub allowance: AllowanceV3,
}

impl fmt::Debug for RequestPolicyV3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RequestPolicyV3")
            .field("fetch_kind", &self.fetch_kind)
            .field("initiator", &self.initiator.as_ref().map(|_| "[REDACTED]"))
            .field("referrer_policy", &self.referrer_policy)
            .field("redirect", &self.redirect)
            .field("max_redirects", &self.max_redirects)
            .field("pacing", &self.pacing)
            .field("allowance", &self.allowance)
            .finish()
    }
}

impl RequestPolicyV3 {
    /// Constructs a default-profile policy with an explicit redirect mode and allowance.
    #[must_use]
    pub fn new(redirect: RedirectV3, max_redirects: u8, allowance: AllowanceV3) -> Self {
        Self {
            fetch_kind: FetchKindV3::None,
            initiator: None,
            referrer_policy: ReferrerPolicyV3::BrowserDefault,
            redirect,
            max_redirects,
            pacing: None,
            allowance,
        }
    }

    /// Validates fixed v3 limits; the host decides whether optional capabilities are supported.
    ///
    /// # Errors
    /// Returns [`Error::Unsupported`] for invalid policy fields.
    pub fn validate(&self) -> Result<()> {
        if self.max_redirects > MAX_REDIRECTS
            || self.allowance.transmissions > 6
            || self.allowance.rate_limit_retries > 2
            || self.allowance.challenge_recoveries > 1
            || self
                .initiator
                .as_deref()
                .is_some_and(|url| crate::cookies::validate_url(url).is_err())
            || self.pacing.is_some_and(|p| {
                !(1..=10).contains(&p.permits)
                    || !(100..=60_000).contains(&p.window_ms)
                    || p.min_gap_ms > 60_000
                    || p.jitter_ms > 60_000
                    || p.max_queue_wait_ms > 60_000
            })
            || self.allowance.transmissions == 0
        {
            return Err(Error::Unsupported);
        }
        Ok(())
    }
}

/// Frozen v3 network request wrapping the unchanged ABI3 request model.
#[derive(Clone, Serialize, Deserialize)]
pub struct NetRequestV3 {
    /// Existing request without modifying its wire layout.
    pub request: NetRequest,
    /// Versioned policy for this operation.
    pub policy: RequestPolicyV3,
}

impl NetRequestV3 {
    /// Creates a v3 request from the unchanged ABI3 request and its operation policy.
    #[must_use]
    pub fn new(request: NetRequest, policy: RequestPolicyV3) -> Self {
        Self { request, policy }
    }
}

impl fmt::Debug for NetRequestV3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetRequestV3")
            .field("request", &"[REDACTED]")
            .field("policy", &self.policy)
            .finish()
    }
}

/// Host-observed operation metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetaV3 {
    /// Total transmissions across retries.
    pub transmissions: u8,
    /// Rate-limit retries used.
    pub rate_limit_retries_used: u8,
    /// Challenge recoveries used.
    pub challenge_recoveries_used: u8,
    /// Redirect hops followed.
    pub redirects: u8,
    /// Time spent waiting for request admission.
    pub queue_wait_ms: u32,
}

/// Frozen v3 response. Request/response bodies, headers, and URLs are redacted in diagnostics.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetResponseV3 {
    /// HTTP status code, or host status when no HTTP response was received.
    pub status: i32,
    /// Response headers.
    pub headers: HashMap<String, String>,
    /// Response body bytes.
    #[serde(with = "serde_bytes")]
    pub body: Vec<u8>,
    /// Actual URL of the last response, or empty when no response was received.
    pub final_url: String,
    /// Host-observed request metadata.
    pub meta: MetaV3,
    /// Stable host failure code when no response was received.
    pub failure: Option<NetFailureV3>,
}

impl fmt::Debug for NetResponseV3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetResponseV3")
            .field("status", &self.status)
            .field("headers", &"[REDACTED]")
            .field("body", &"[REDACTED]")
            .field("final_url", &"[REDACTED]")
            .field("meta", &self.meta)
            .field("failure", &self.failure)
            .finish()
    }
}

/// Sends one validated v3 request through `ito:core/net.fetch_v3`.
///
/// # Errors
/// Returns an SDK/host error, or an error if the response cannot be decoded or is inconsistent.
pub fn fetch(request: &NetRequestV3) -> Result<NetResponseV3> {
    fetch_parts(&request.request, &request.policy)
}

/// Sends the request without cloning its existing headers or body.
pub(crate) fn fetch_parts(request: &NetRequest, policy: &RequestPolicyV3) -> Result<NetResponseV3> {
    validate_request(request, policy)?;
    let request_bytes = postcard::to_allocvec(&NetRequestV3Ref { request, policy })?;
    let response_bytes = invoke(&request_bytes, false)?;
    decode_response(&response_bytes)
}

#[derive(Serialize)]
struct NetRequestV3Ref<'a> {
    request: &'a NetRequest,
    policy: &'a RequestPolicyV3,
}

fn validate_request(request: &NetRequest, policy: &RequestPolicyV3) -> Result<()> {
    policy.validate()?;
    let safe_method = ["GET", "HEAD", "OPTIONS"]
        .iter()
        .any(|method| request.method.eq_ignore_ascii_case(method));
    if !safe_method
        && (policy.allowance.transmissions > 1
            || policy.allowance.rate_limit_retries > 0
            || policy.allowance.challenge_recoveries > 0)
    {
        return Err(Error::Unsupported);
    }
    Ok(())
}

/// Sends a bounded batch of independent v3 requests through `fetch_batch_v3`.
///
/// # Errors
/// Returns an SDK/host error for invalid batches, incomplete results, or malformed responses.
pub fn fetch_batch(requests: &[NetRequestV3]) -> Result<Vec<NetResponseV3>> {
    if requests.is_empty() {
        return Ok(Vec::new());
    }
    if requests.len() > MAX_BATCH {
        return Err(Error::Host("v3 batch exceeds host limit".to_string()));
    }
    validate_batch(requests)?;
    let request_bytes = postcard::to_allocvec(requests)?;
    let response_bytes = invoke(&request_bytes, true)?;
    let responses: Vec<NetResponseV3> = postcard::from_bytes(&response_bytes)?;
    if responses.len() != requests.len() {
        return Err(Error::Host("v3 batch response count mismatch".to_string()));
    }
    for response in &responses {
        validate_response(response)?;
    }
    Ok(responses)
}

/// Longest total queue wait a batch may request, inside the host's 120 s network watchdog.
const MAX_BATCH_QUEUE_WAIT_MS: u64 = 90_000;

/// Checks every batch member and the summed queue wait before any host call.
fn validate_batch(requests: &[NetRequestV3]) -> Result<()> {
    let queue_wait: u64 = requests
        .iter()
        .filter_map(|r| r.policy.pacing)
        .map(|p| u64::from(p.max_queue_wait_ms))
        .sum();
    if queue_wait > MAX_BATCH_QUEUE_WAIT_MS {
        return Err(Error::Unsupported);
    }
    for request in requests {
        if !request.request.method.eq_ignore_ascii_case("GET") || request.request.body.is_some() {
            return Err(Error::Unsupported);
        }
        validate_request(&request.request, &request.policy)?;
    }
    Ok(())
}

/// Decodes a v3 response and enforces final-URL/failure consistency.
pub fn decode_response(bytes: &[u8]) -> Result<NetResponseV3> {
    let response: NetResponseV3 = postcard::from_bytes(bytes)?;
    validate_response(&response)?;
    Ok(response)
}

fn validate_response(response: &NetResponseV3) -> Result<()> {
    if response.failure.is_some() == !response.final_url.is_empty() {
        return Err(Error::Host("v3 response URL/failure mismatch".to_string()));
    }
    Ok(())
}

fn invoke(bytes: &[u8], batch: bool) -> Result<Vec<u8>> {
    #[cfg(target_arch = "wasm32")]
    {
        let request_len = i32::try_from(bytes.len())
            .map_err(|_| Error::Host("v3 request is too large".to_string()))?;
        // SAFETY: the host consumes this live serialized slice synchronously.
        let response_len = unsafe {
            if batch {
                host::fetch_batch_v3(bytes.as_ptr() as i32, request_len)
            } else {
                host::fetch_v3(bytes.as_ptr() as i32, request_len)
            }
        };
        if response_len <= 0 {
            return Err(Error::Host("v3 host request failed".to_string()));
        }
        let response_len = usize::try_from(response_len)
            .map_err(|_| Error::Host("invalid v3 response length".to_string()))?;
        let mut response_bytes = vec![0; response_len];
        // SAFETY: fetch_read writes the host-reported positive byte count into this exact allocation.
        unsafe { host::fetch_read(response_bytes.as_mut_ptr() as i32) };
        return Ok(response_bytes);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (bytes, batch);
        Err(Error::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> RequestPolicyV3 {
        RequestPolicyV3::new(
            RedirectV3::FollowWithinSite,
            3,
            AllowanceV3 {
                transmissions: 1,
                rate_limit_retries: 0,
                challenge_recoveries: 0,
            },
        )
    }

    #[test]
    fn frozen_v3_request_round_trips_and_keeps_i32_enum_discriminants() {
        let request = NetRequestV3 {
            request: NetRequest {
                url: "https://example.test/".into(),
                method: "GET".into(),
                headers: HashMap::new(),
                body: None,
            },
            policy: policy(),
        };
        let bytes = postcard::to_allocvec(&request).expect("request encodes");
        let decoded: NetRequestV3 = postcard::from_bytes(&bytes).expect("request decodes");
        assert_eq!(
            postcard::to_allocvec(&decoded).expect("decoded request encodes"),
            bytes
        );
        assert_eq!(
            postcard::to_allocvec(&FetchKindV3::Image).expect("enum encodes"),
            [8]
        );
        let fixture = NetRequestV3::new(
            decoded.request,
            RequestPolicyV3::new(
                RedirectV3::FollowAny,
                3,
                AllowanceV3 {
                    transmissions: 6,
                    rate_limit_retries: 2,
                    challenge_recoveries: 1,
                },
            ),
        );
        assert_eq!(
            postcard::to_allocvec(&fixture).expect("fixture encodes"),
            [
                &[0x15][..],
                b"https://example.test/",
                &[3],
                b"GET",
                &[0, 0, 0, 0, 0, 4, 3, 0, 6, 2, 1],
            ]
            .concat()
        );
    }

    #[test]
    fn response_and_failure_fixtures_match_swift_bytes() {
        let ok = [
            &[0x90, 3, 0, 2][..],
            b"ok",
            &[0x1a],
            b"https://example.test/final",
            &[1, 0, 0, 2, 0, 0],
        ]
        .concat();
        let decoded = decode_response(&ok).expect("success fixture decodes");
        assert_eq!(decoded.final_url, "https://example.test/final");
        assert_eq!(decoded.meta.redirects, 2);
        let failure = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0x14];
        let decoded = decode_response(&failure).expect("failure fixture decodes");
        assert_eq!(decoded.failure, Some(NetFailureV3::RedirectRefused));
    }

    #[test]
    fn batch_is_get_only_without_bodies_before_transmission() {
        let mut request = NetRequest {
            url: "https://example.test/".into(),
            method: "POST".into(),
            headers: HashMap::new(),
            body: None,
        };
        let item = NetRequestV3::new(request.clone(), policy());
        assert!(matches!(fetch_batch(&[item]), Err(Error::Unsupported)));
        request.method = "GET".into();
        request.body = Some(vec![1]);
        assert!(matches!(
            fetch_batch(&[NetRequestV3::new(request, policy())]),
            Err(Error::Unsupported)
        ));
    }

    #[test]
    fn profiles_and_pacing_are_accepted_within_limits() {
        let mut policy = policy();
        policy.fetch_kind = FetchKindV3::Script;
        assert!(policy.validate().is_ok());
        policy.fetch_kind = FetchKindV3::None;
        policy.pacing = Some(PacingV3 {
            permits: 1,
            window_ms: 1_000,
            min_gap_ms: 0,
            jitter_ms: 0,
            max_queue_wait_ms: 1_000,
        });
        assert!(policy.validate().is_ok());
        policy.pacing = None;
        policy.max_redirects = 11;
        assert!(policy.validate().is_err());
    }

    #[test]
    fn fixed_policy_limits_and_batch_wait_are_enforced() {
        let mut p = policy();
        p.initiator = Some("https://example.test/path?token=secret".into());
        p.referrer_policy = ReferrerPolicyV3::OriginOnly;
        let pacing = PacingV3 {
            permits: 10,
            window_ms: 60_000,
            min_gap_ms: 60_000,
            jitter_ms: 60_000,
            max_queue_wait_ms: 60_000,
        };
        p.pacing = Some(pacing);
        p.validate().expect("boundary policy");
        for bad in [
            PacingV3 {
                permits: 0,
                ..pacing
            },
            PacingV3 {
                permits: 11,
                ..pacing
            },
            PacingV3 {
                window_ms: 99,
                ..pacing
            },
            PacingV3 {
                window_ms: 60_001,
                ..pacing
            },
            PacingV3 {
                min_gap_ms: 60_001,
                ..pacing
            },
            PacingV3 {
                jitter_ms: 60_001,
                ..pacing
            },
            PacingV3 {
                max_queue_wait_ms: 60_001,
                ..pacing
            },
        ] {
            p.pacing = Some(bad);
            assert!(p.validate().is_err(), "{bad:?}");
        }
        p.pacing = Some(pacing);
        p.initiator = Some("http://example.test".into());
        assert!(p.validate().is_err());
        p.initiator = None;
        for allowance in [
            AllowanceV3 {
                transmissions: 0,
                rate_limit_retries: 0,
                challenge_recoveries: 0,
            },
            AllowanceV3 {
                transmissions: 7,
                rate_limit_retries: 0,
                challenge_recoveries: 0,
            },
            AllowanceV3 {
                transmissions: 1,
                rate_limit_retries: 3,
                challenge_recoveries: 0,
            },
            AllowanceV3 {
                transmissions: 1,
                rate_limit_retries: 0,
                challenge_recoveries: 2,
            },
        ] {
            p.allowance = allowance;
            assert!(p.validate().is_err());
        }
        p.allowance = policy().allowance;
        let request = NetRequestV3::new(
            NetRequest {
                url: "https://example.test/".into(),
                method: "GET".into(),
                headers: HashMap::new(),
                body: None,
            },
            p,
        );
        assert!(matches!(
            validate_batch(&[request.clone(), request]),
            Err(Error::Unsupported)
        ));
    }

    #[test]
    fn batch_queue_wait_sum_boundary_is_checked_before_host_call() {
        let with_wait = |max_queue_wait_ms| {
            let mut p = policy();
            p.pacing = Some(PacingV3 {
                permits: 1,
                window_ms: 1_000,
                min_gap_ms: 0,
                jitter_ms: 0,
                max_queue_wait_ms,
            });
            NetRequestV3::new(
                NetRequest {
                    url: "https://example.test/".into(),
                    method: "GET".into(),
                    headers: HashMap::new(),
                    body: None,
                },
                p,
            )
        };
        validate_batch(&[with_wait(45_000), with_wait(45_000)]).expect("sum at the limit");
        assert!(matches!(
            validate_batch(&[with_wait(45_000), with_wait(45_001)]),
            Err(Error::Unsupported)
        ));
        assert!(matches!(
            fetch_batch(&[with_wait(45_000), with_wait(45_001)]),
            Err(Error::Unsupported)
        ));
    }

    #[test]
    fn response_preserves_actual_url_and_rejects_missing_or_inconsistent_url() {
        let response = NetResponseV3 {
            status: 200,
            headers: HashMap::new(),
            body: b"ok".to_vec(),
            final_url: "https://example.test/final".into(),
            meta: MetaV3 {
                transmissions: 1,
                rate_limit_retries_used: 0,
                challenge_recoveries_used: 0,
                redirects: 2,
                queue_wait_ms: 0,
            },
            failure: None,
        };
        let bytes = postcard::to_allocvec(&response).expect("response encodes");
        assert_eq!(decode_response(&bytes).expect("valid response"), response);
        let mut invalid = response;
        invalid.final_url.clear();
        let bytes = postcard::to_allocvec(&invalid).expect("invalid fixture encodes");
        assert!(decode_response(&bytes).is_err());
    }

    #[test]
    fn policy_and_request_debug_redact_tokenized_initiator() {
        let secret = "https://example.test/script?token=secret-initiator";
        let mut policy = policy();
        policy.initiator = Some(secret.into());
        let policy_debug = format!("{policy:?}");
        assert!(!policy_debug.contains(secret));
        assert!(!policy_debug.contains("secret-initiator"));
        assert!(policy_debug.contains("[REDACTED]"));
        let request = NetRequestV3::new(
            NetRequest {
                url: secret.into(),
                method: "GET".into(),
                headers: HashMap::new(),
                body: None,
            },
            policy,
        );
        let request_debug = format!("{request:?}");
        assert!(!request_debug.contains(secret));
        assert!(!request_debug.contains("secret-initiator"));
        assert!(request_debug.contains("[REDACTED]"));
    }
}
