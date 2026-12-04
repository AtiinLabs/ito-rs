//! Foreground verification leases and one-use Turnstile tokens.

use crate::cookies::{self, validate_requirement, validate_url};
use crate::protected::{
    ProtectedError, ProtectedErrorCode, invalid, unknown, validate_id, validate_site,
};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

/// Maximum verification lease lifetime in milliseconds.
pub const MAX_LEASE_MS: u64 = 300_000;
/// Opaque host publication generation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Generation(String);
impl Generation {
    /// Returns the opaque generation identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
/// A one-use token. Do not log it or reuse it for another verification.
#[derive(PartialEq, Eq)]
pub struct Token(String);
impl Token {
    /// Borrows the token for the source's verification POST.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// Consumes the token for the source's verification POST.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}
impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token([REDACTED])")
    }
}
/// A newer publication or exclusive verification ownership.
#[derive(Debug)]
#[non_exhaustive]
pub enum Access {
    Verified(Generation),
    Lease(Lease),
}
/// Exclusive verification ownership, released by the host at invocation end if unfinished.
#[derive(PartialEq, Eq)]
pub struct Lease {
    id: String,
    expires_in_ms: u64,
}
impl fmt::Debug for Lease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lease")
            .field("id", &"[REDACTED]")
            .field("expires_in_ms", &self.expires_in_ms)
            .finish()
    }
}
/// Widget parameters from the source's challenge response.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnstileRequest {
    /// HTTPS challenge URL within the acquired site partition.
    pub challenge_url: String,
    /// Cloudflare Turnstile site key.
    pub site_key: String,
    /// Optional widget action: at most 32 bytes of `[A-Za-z0-9_-]`.
    #[serde(deserialize_with = "nullable")]
    pub action: Option<String>,
    /// Optional widget custom data: at most 255 bytes of `[A-Za-z0-9_-]`.
    #[serde(deserialize_with = "nullable")]
    pub cdata: Option<String>,
}
impl fmt::Debug for TurnstileRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TurnstileRequest([REDACTED])")
    }
}
/// Source acknowledgment required before publishing verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyAck {
    /// Successful HTTP status (200 through 299).
    pub status: u16,
    /// Source acknowledgment, which must be true.
    pub success: bool,
}
/// A matching cookie must have been written during this lease, not merely pre-exist.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CookieRequirement {
    /// HTTPS URL used to match the required cookie.
    pub url: String,
    /// RFC 9110 token cookie name.
    pub name: String,
}
impl fmt::Debug for CookieRequirement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CookieRequirement([REDACTED])")
    }
}
/// Acknowledged verification and whether cookie storage persisted successfully.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// Newly published generation.
    pub generation: Generation,
    /// False indicates a persistence failure, not a rollback of verification.
    pub persisted: bool,
}
/// Explicit failures establish the fixed verification cooldown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum FailReason {
    ChallengeUnparseable,
    VerifyRejected,
    VerifyTransportFailed,
    CookieMissing,
}

fn nullable<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(d)
}
/// Cloudflare's documented widget `action`/`cData` grammar: `[A-Za-z0-9_-]` up to `max` bytes.
fn widget_text(value: &str, max: usize) -> bool {
    value.len() <= max
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}
/// Frozen operation-specific verification requests.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum VerificationRequestV1 {
    Status {
        v: u8,
        site: String,
        scope: String,
    },
    Acquire {
        v: u8,
        site: String,
        scope: String,
        #[serde(deserialize_with = "nullable")]
        observed: Option<String>,
    },
    SolveTurnstile {
        v: u8,
        lease: String,
        challenge_url: String,
        site_key: String,
        #[serde(deserialize_with = "nullable")]
        action: Option<String>,
        #[serde(deserialize_with = "nullable")]
        cdata: Option<String>,
    },
    Complete {
        v: u8,
        lease: String,
        ack: VerifyAck,
        require_cookie: CookieRequirement,
    },
    Fail {
        v: u8,
        lease: String,
        reason: FailReason,
    },
}
impl fmt::Debug for VerificationRequestV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VerificationRequestV1([REDACTED])")
    }
}
fn persisted<'de, D: Deserializer<'de>>(d: D) -> Result<Option<bool>, D::Error> {
    bool::deserialize(d).map(Some)
}
/// Frozen verification success values.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum VerificationValueV1 {
    Status {
        #[serde(deserialize_with = "nullable")]
        generation: Option<String>,
    },
    Verified {
        generation: String,
        #[serde(
            default,
            deserialize_with = "persisted",
            skip_serializing_if = "Option::is_none"
        )]
        persisted: Option<bool>,
    },
    Lease {
        lease: String,
        expires_in_ms: u64,
    },
    TurnstileToken {
        token: String,
    },
    Released {},
}
impl fmt::Debug for VerificationValueV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VerificationValueV1([REDACTED])")
    }
}
/// Encodes a request after validating fixed protocol limits.
pub fn encode_request(request: &VerificationRequestV1) -> Result<Vec<u8>, ProtectedError> {
    let v = match request {
        VerificationRequestV1::Status { v, .. }
        | VerificationRequestV1::Acquire { v, .. }
        | VerificationRequestV1::SolveTurnstile { v, .. }
        | VerificationRequestV1::Complete { v, .. }
        | VerificationRequestV1::Fail { v, .. } => *v,
    };
    if v != 1 {
        return Err(ProtectedError::new(ProtectedErrorCode::UnsupportedVersion));
    }
    match request {
        VerificationRequestV1::Status { site, scope, .. }
        | VerificationRequestV1::Acquire { site, scope, .. } => {
            validate_site(site)?;
            validate_url(site)?;
            if !(1..=32).contains(&scope.len())
                || !scope
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
            {
                return Err(invalid());
            }
        }
        VerificationRequestV1::SolveTurnstile {
            lease,
            challenge_url,
            site_key,
            action,
            cdata,
            ..
        } => {
            validate_id(lease)?;
            validate_url(challenge_url)?;
            if !(1..=128).contains(&site_key.len())
                || !site_key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
                || action.as_deref().is_some_and(|v| !widget_text(v, 32))
                || cdata.as_deref().is_some_and(|v| !widget_text(v, 255))
            {
                return Err(invalid());
            }
        }
        VerificationRequestV1::Complete {
            lease,
            ack,
            require_cookie,
            ..
        } => {
            validate_id(lease)?;
            if !ack.success || !(200..=299).contains(&ack.status) {
                return Err(invalid());
            }
            validate_requirement(&require_cookie.url, &require_cookie.name)?;
        }
        VerificationRequestV1::Fail { lease, .. } => validate_id(lease)?,
    }
    if let VerificationRequestV1::Acquire {
        observed: Some(id), ..
    } = request
    {
        validate_id(id)?;
    }
    cookies::encode(request)
}
/// Decodes a strict bounded response, rejecting invalid IDs and oversized tokens.
pub fn decode_response(bytes: &[u8]) -> Result<VerificationValueV1, ProtectedError> {
    let value = cookies::decode(bytes)?;
    match &value {
        VerificationValueV1::Status {
            generation: Some(id),
        } => {
            validate_id(id).map_err(|_| unknown())?;
        }
        VerificationValueV1::Verified { generation, .. } => {
            validate_id(generation).map_err(|_| unknown())?
        }
        VerificationValueV1::Lease {
            lease,
            expires_in_ms,
        } => {
            validate_id(lease).map_err(|_| unknown())?;
            if !(1..=MAX_LEASE_MS).contains(expires_in_ms) {
                return Err(unknown());
            }
        }
        VerificationValueV1::TurnstileToken { token } if token.is_empty() || token.len() > 4096 => {
            return Err(unknown());
        }
        _ => (),
    }
    Ok(value)
}
fn interpret_response(
    request: &VerificationRequestV1,
    bytes: &[u8],
) -> Result<VerificationValueV1, ProtectedError> {
    let value = decode_response(bytes)?;
    let matches = matches!(
        (request, &value),
        (
            VerificationRequestV1::Status { .. },
            VerificationValueV1::Status { .. }
        ) | (
            VerificationRequestV1::Acquire { .. },
            VerificationValueV1::Verified {
                persisted: None,
                ..
            } | VerificationValueV1::Lease { .. }
        ) | (
            VerificationRequestV1::SolveTurnstile { .. },
            VerificationValueV1::TurnstileToken { .. }
        ) | (
            VerificationRequestV1::Complete { .. },
            VerificationValueV1::Verified {
                persisted: Some(_),
                ..
            }
        ) | (
            VerificationRequestV1::Fail { .. },
            VerificationValueV1::Released {}
        )
    );
    if !matches {
        return Err(unknown());
    }
    Ok(value)
}
/// Calls the host and checks the response kind against the operation.
/// # Errors
/// Returns stable protocol errors for host failures or malformed responses.
pub fn call(request: &VerificationRequestV1) -> Result<VerificationValueV1, ProtectedError> {
    interpret_response(
        request,
        &cookies::invoke::<true>(&encode_request(request)?)?,
    )
}
/// Reads the last published verification generation.
/// # Errors
/// Returns a stable host or protocol error.
pub fn status(site: &str, scope: &str) -> Result<Option<Generation>, ProtectedError> {
    match call(&VerificationRequestV1::Status {
        v: 1,
        site: site.into(),
        scope: scope.into(),
    })? {
        VerificationValueV1::Status { generation } => Ok(generation.map(Generation)),
        _ => Err(unknown()),
    }
}
/// Joins verification or acquires exclusive foreground ownership.
/// # Errors
/// May return `ForegroundRequired`, `VerificationCooldown`, or a stable host/protocol error.
pub fn acquire(
    site: &str,
    scope: &str,
    observed: Option<&Generation>,
) -> Result<Access, ProtectedError> {
    match call(&VerificationRequestV1::Acquire {
        v: 1,
        site: site.into(),
        scope: scope.into(),
        observed: observed.map(|g| g.0.clone()),
    })? {
        VerificationValueV1::Verified {
            generation,
            persisted: None,
        } => Ok(Access::Verified(Generation(generation))),
        VerificationValueV1::Lease {
            lease,
            expires_in_ms,
        } => Ok(Access::Lease(Lease {
            id: lease,
            expires_in_ms,
        })),
        _ => Err(unknown()),
    }
}
impl Lease {
    /// Returns the host-reported remaining lease lifetime.
    #[must_use]
    pub const fn expires_in_ms(&self) -> u64 {
        self.expires_in_ms
    }
    /// Solves the widget headlessly first, escalating to an in-app sheet if required.
    /// # Errors
    /// Returns a stable solver or protocol error; pinned sources cannot use WebKit verification.
    pub fn solve_turnstile(&self, r: &TurnstileRequest) -> Result<Token, ProtectedError> {
        match call(&VerificationRequestV1::SolveTurnstile {
            v: 1,
            lease: self.id.clone(),
            challenge_url: r.challenge_url.clone(),
            site_key: r.site_key.clone(),
            action: r.action.clone(),
            cdata: r.cdata.clone(),
        })? {
            VerificationValueV1::TurnstileToken { token } => Ok(Token(token)),
            _ => Err(unknown()),
        }
    }
    /// Publishes verification only after source acknowledgment and a fresh matching cookie write.
    /// # Errors
    /// Returns a stable host/protocol error, including `CookieRequirementUnmet`.
    pub fn complete(
        self,
        ack: VerifyAck,
        require: CookieRequirement,
    ) -> Result<Receipt, ProtectedError> {
        match call(&VerificationRequestV1::Complete {
            v: 1,
            lease: self.id,
            ack,
            require_cookie: require,
        })? {
            VerificationValueV1::Verified {
                generation,
                persisted: Some(persisted),
            } => Ok(Receipt {
                generation: Generation(generation),
                persisted,
            }),
            _ => Err(unknown()),
        }
    }
    /// Releases ownership and establishes the verification cooldown.
    /// # Errors
    /// Returns a stable host/protocol error.
    pub fn fail(self, reason: FailReason) -> Result<(), ProtectedError> {
        match call(&VerificationRequestV1::Fail {
            v: 1,
            lease: self.id,
            reason,
        })? {
            VerificationValueV1::Released {} => Ok(()),
            _ => Err(unknown()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "0123456789abcdef0123456789abcdef";
    #[test]
    fn all_operations_match_frozen_json_both_directions() {
        let requests = [
            r#"{"op":"status","v":1,"site":"https://example.test","scope":"waf"}"#.to_string(),
            r#"{"op":"acquire","v":1,"site":"https://example.test","scope":"waf","observed":null}"#
                .to_string(),
            format!(
                r#"{{"op":"solve_turnstile","v":1,"lease":"{ID}","challenge_url":"https://example.test/challenge","site_key":"site-key","action":null,"cdata":null}}"#
            ),
            format!(
                r#"{{"op":"complete","v":1,"lease":"{ID}","ack":{{"status":200,"success":true}},"require_cookie":{{"url":"https://example.test/","name":"waf_pass"}}}}"#
            ),
            format!(r#"{{"op":"fail","v":1,"lease":"{ID}","reason":"verify_rejected"}}"#),
        ];
        let values = [
            r#"{"kind":"status","generation":null}"#.to_string(),
            format!(r#"{{"kind":"lease","lease":"{ID}","expires_in_ms":300000}}"#),
            r#"{"kind":"turnstile_token","token":"secret-token"}"#.to_string(),
            format!(r#"{{"kind":"verified","generation":"{ID}","persisted":false}}"#),
            r#"{"kind":"released"}"#.to_string(),
        ];
        for (request, value) in requests.iter().zip(&values) {
            let decoded: VerificationRequestV1 = serde_json::from_str(request).expect("request");
            assert_eq!(
                encode_request(&decoded).expect("encode"),
                request.as_bytes()
            );
            let response = format!(r#"{{"v":1,"ok":true,"value":{value}}}"#);
            let decoded_value =
                interpret_response(&decoded, response.as_bytes()).expect("matching result");
            assert_eq!(
                serde_json::to_string(&decoded_value).expect("encode"),
                *value
            );
            assert!(!format!("{decoded:?}").contains("example.test"));
            assert!(!format!("{decoded_value:?}").contains("secret-token"));
        }
        for value in [
            format!(r#"{{"kind":"status","generation":"{ID}"}}"#),
            format!(r#"{{"kind":"verified","generation":"{ID}"}}"#),
        ] {
            let response = format!(r#"{{"v":1,"ok":true,"value":{value}}}"#);
            assert_eq!(
                serde_json::to_string(&decode_response(response.as_bytes()).expect("value"))
                    .expect("encode"),
                value
            );
        }
    }
    #[test]
    fn rejects_unknown_duplicate_missing_and_mismatched_fields() {
        for fixture in [
            r#"{"kind":"released","extra":true}"#,
            r#"{"kind":"released","kind":"released"}"#,
            r#"{"kind":"status"}"#,
            r#"{"kind":"status","generation":null,"generation":null}"#,
            r#"{"kind":"turnstile_token","token":"x","token":"y"}"#,
        ] {
            let response = format!(r#"{{"v":1,"ok":true,"value":{fixture}}}"#);
            assert!(decode_response(response.as_bytes()).is_err(), "{fixture}");
        }
        for fixture in [
            r#"{"op":"status","v":1,"site":"https://example.test","scope":"waf","extra":true}"#,
            r#"{"op":"acquire","v":1,"site":"https://example.test","scope":"waf"}"#,
            r#"{"op":"acquire","v":1,"site":"https://example.test","scope":"waf","observed":null,"observed":null}"#,
        ] {
            assert!(serde_json::from_str::<VerificationRequestV1>(fixture).is_err());
        }
        let request = VerificationRequestV1::Complete {
            v: 1,
            lease: ID.into(),
            ack: VerifyAck {
                status: 200,
                success: true,
            },
            require_cookie: CookieRequirement {
                url: "https://example.test/".into(),
                name: "waf_pass".into(),
            },
        };
        let response =
            format!(r#"{{"v":1,"ok":true,"value":{{"kind":"verified","generation":"{ID}"}}}}"#);
        assert!(interpret_response(&request, response.as_bytes()).is_err());
    }
    #[test]
    fn error_codes_and_cooldown_are_preserved() {
        for code in [
            "site_not_permitted",
            "cookie_store_unavailable",
            "foreground_required",
            "verification_cooldown",
            "cookie_requirement_unmet",
            "interaction_dismissed",
            "solve_timeout",
            "solve_failed",
            "renderer_crashed",
            "navigation_refused",
            "verification_unavailable_pinned",
        ] {
            let fixture = format!(r#"{{"v":1,"ok":false,"error":{{"code":"{code}"}}}}"#);
            let error = decode_response(fixture.as_bytes()).expect_err("host error");
            assert_eq!(
                serde_json::to_string(&error.code()).expect("code"),
                format!("\"{code}\"")
            );
        }
        let failure = decode_response(br#"{"v":1,"ok":false,"error":{"code":"verification_cooldown","retry_after_ms":30000}}"#).expect_err("cooldown");
        assert_eq!(failure.code(), ProtectedErrorCode::VerificationCooldown);
        assert_eq!(failure.retry_after_ms(), Some(30_000));
        assert!(
            decode_response(
                br#"{"v":1,"ok":false,"error":{"code":"solve_failed","retry_after_ms":1}}"#
            )
            .is_err()
        );
    }
    #[test]
    fn secrets_are_redacted_and_limits_fail_closed() {
        let token = Token("secret-token".into());
        assert!(!format!("{token:?}").contains("secret-token"));
        assert_eq!(token.as_str(), "secret-token");
        assert_eq!(token.into_string(), "secret-token");
        let requirement = CookieRequirement {
            url: "https://example.test/?secret-url".into(),
            name: "cookie".into(),
        };
        assert!(!format!("{requirement:?}").contains("secret-url"));
        let request = TurnstileRequest {
            challenge_url: requirement.url.clone(),
            site_key: "key".into(),
            action: None,
            cdata: None,
        };
        assert!(!format!("{request:?}").contains("secret-url"));
        for token in [String::new(), "x".repeat(4097)] {
            let fixture = serde_json::json!({"v":1,"ok":true,"value":{"kind":"turnstile_token","token":token}});
            assert!(decode_response(&serde_json::to_vec(&fixture).expect("JSON")).is_err());
        }
        for scope in ["", "Uppercase", "bad scope"] {
            assert!(
                encode_request(&VerificationRequestV1::Status {
                    v: 1,
                    site: "https://example.test".into(),
                    scope: scope.into()
                })
                .is_err()
            );
        }
    }
}

#[cfg(test)]
mod additional_fixtures {
    use super::*;
    #[test]
    fn optional_values_and_every_failure_reason_match_wire() {
        let id = "0123456789abcdef0123456789abcdef";
        let fixture = format!(
            r#"{{"op":"acquire","v":1,"site":"https://example.test","scope":"waf","observed":"{id}"}}"#
        );
        let request: VerificationRequestV1 =
            serde_json::from_str(&fixture).expect("observed generation");
        assert_eq!(
            encode_request(&request).expect("request"),
            fixture.as_bytes()
        );
        for reason in [
            "challenge_unparseable",
            "verify_rejected",
            "verify_transport_failed",
            "cookie_missing",
        ] {
            let fixture = format!(r#"{{"op":"fail","v":1,"lease":"{id}","reason":"{reason}"}}"#);
            let request: VerificationRequestV1 = serde_json::from_str(&fixture).expect("reason");
            assert_eq!(
                encode_request(&request).expect("request"),
                fixture.as_bytes()
            );
        }
        let fixture = format!(
            r#"{{"op":"solve_turnstile","v":1,"lease":"{id}","challenge_url":"https://example.test/challenge","site_key":"key","action":"action","cdata":"data"}}"#
        );
        let mut request: VerificationRequestV1 = serde_json::from_str(&fixture).expect("widget");
        assert_eq!(
            encode_request(&request).expect("request"),
            fixture.as_bytes()
        );
        if let VerificationRequestV1::SolveTurnstile { action, .. } = &mut request {
            *action = Some("x".repeat(33));
        }
        assert!(encode_request(&request).is_err());
        for (action, cdata, ok) in [
            (Some("a".repeat(32)), Some("c".repeat(255)), true),
            (Some("a".repeat(32)), Some("c".repeat(256)), false),
            (Some("a b".into()), None, false),
            (None, Some("data/slash".into()), false),
            (Some("é".into()), None, false),
        ] {
            let candidate = VerificationRequestV1::SolveTurnstile {
                v: 1,
                lease: id.into(),
                challenge_url: "https://example.test/challenge".into(),
                site_key: "key".into(),
                action,
                cdata,
            };
            assert_eq!(encode_request(&candidate).is_ok(), ok, "{candidate:?}");
        }
        for value in [
            r#"{"kind":"verified","generation":"0123456789abcdef0123456789abcdef","persisted":null}"#,
            r#"{"kind":"verified","generation":"bad"}"#,
            r#"{"kind":"lease","lease":"0123456789abcdef0123456789abcdef","expires_in_ms":300001}"#,
        ] {
            let fixture = format!(r#"{{"v":1,"ok":true,"value":{value}}}"#);
            assert!(decode_response(fixture.as_bytes()).is_err());
        }
    }
}
