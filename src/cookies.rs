//! Presence-only cookie queries; cookie values never cross this interface.

use crate::protected::{
    MAX_MESSAGE_BYTES, ProtectedError, ProtectedErrorBodyV1, ProtectedErrorCode, invalid, unknown,
};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Frozen presence query.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum CookieRequestV1 {
    /// Checks request-matching cookie presence.
    Contains { v: u8, url: String, name: String },
}
impl fmt::Debug for CookieRequestV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CookieRequestV1([REDACTED])")
    }
}
/// Frozen presence result without cookie content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum CookieValueV1 {
    /// Whether a cookie matches the request.
    CookiePresence { present: bool },
}

/// Returns whether the host jar contains a cookie matching this HTTPS request.
///
/// # Errors
/// Returns a stable host error, including `CookieStoreUnavailable` rather than false on unreadable storage.
pub fn contains(url: &str, name: &str) -> Result<bool, ProtectedError> {
    let request = CookieRequestV1::Contains {
        v: 1,
        url: url.into(),
        name: name.into(),
    };
    let bytes = encode_request(&request)?;
    let result: CookieValueV1 = decode_response(&invoke::<false>(&bytes)?)?;
    let CookieValueV1::CookiePresence { present } = result;
    Ok(present)
}
/// Encodes a bounded, validated cookie query.
pub fn encode_request(request: &CookieRequestV1) -> Result<Vec<u8>, ProtectedError> {
    let CookieRequestV1::Contains { v, url, name } = request;
    if *v != 1 {
        return Err(ProtectedError::new(ProtectedErrorCode::UnsupportedVersion));
    }
    validate_requirement(url, name)?;
    encode(request)
}
/// Decodes a strict cookie response envelope.
pub fn decode_response(bytes: &[u8]) -> Result<CookieValueV1, ProtectedError> {
    decode(bytes)
}

pub(crate) fn validate_requirement(url: &str, name: &str) -> Result<(), ProtectedError> {
    validate_url(url)?;
    if !(1..=128).contains(&name.len())
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
    {
        return Err(invalid());
    }
    Ok(())
}
pub(crate) fn validate_url(url: &str) -> Result<(), ProtectedError> {
    let authority = url
        .strip_prefix("https://")
        .ok_or_else(invalid)?
        .split(['/', '?', '#'])
        .next()
        .ok_or_else(invalid)?;
    if authority.is_empty()
        || authority.contains('@')
        || !authority.is_ascii()
        || url.bytes().any(|b| b <= 0x20 || b == 0x7f || b == b'\\')
    {
        return Err(invalid());
    }
    let (host, port) = if let Some(ipv6) = authority.strip_prefix('[') {
        let (host, suffix) = ipv6.split_once(']').ok_or_else(invalid)?;
        host.parse::<std::net::Ipv6Addr>().map_err(|_| invalid())?;
        (
            host,
            if suffix.is_empty() {
                None
            } else {
                Some(suffix.strip_prefix(':').ok_or_else(invalid)?)
            },
        )
    } else {
        let (host, port) = authority
            .split_once(':')
            .map_or((authority, None), |(h, p)| (h, Some(p)));
        if !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
        {
            return Err(invalid());
        }
        (host, port)
    };
    if host.is_empty()
        || port.is_some_and(|p| {
            p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) || p.parse::<u16>().is_err()
        })
    {
        return Err(invalid());
    }
    Ok(())
}
pub(crate) fn encode<T: Serialize>(request: &T) -> Result<Vec<u8>, ProtectedError> {
    let bytes = serde_json::to_vec(request).map_err(|_| invalid())?;
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(invalid());
    }
    Ok(bytes)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<T> {
    v: u8,
    ok: bool,
    value: Option<T>,
    error: Option<ProtectedErrorBodyV1>,
}
pub(crate) fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, ProtectedError> {
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(unknown());
    }
    let response: Envelope<T> = serde_json::from_slice(bytes).map_err(|_| unknown())?;
    if response.v != 1 {
        return Err(ProtectedError::new(ProtectedErrorCode::UnsupportedVersion));
    }
    match (response.ok, response.value, response.error) {
        (true, Some(value), None) => Ok(value),
        (false, None, Some(error)) => {
            let failure = match (error.code, error.retry_after_ms) {
                (ProtectedErrorCode::CacheCooldown, Some(ms)) if ms <= 60_000 => {
                    ProtectedError::cooldown(ms)
                }
                (ProtectedErrorCode::VerificationCooldown, Some(ms)) if ms <= 30_000 => {
                    ProtectedError::verification_cooldown(ms)
                }
                (code, None) => ProtectedError::new(code),
                _ => return Err(unknown()),
            };
            Err(failure)
        }
        _ => Err(unknown()),
    }
}
pub(crate) fn invoke<const VERIFICATION: bool>(bytes: &[u8]) -> Result<Vec<u8>, ProtectedError> {
    #[cfg(target_arch = "wasm32")]
    {
        let len = i32::try_from(bytes.len()).map_err(|_| invalid())?;
        // SAFETY: the host consumes this live request synchronously.
        let size = unsafe {
            if VERIFICATION {
                crate::host::verify::call_v1(bytes.as_ptr() as i32, len)
            } else {
                crate::host::cookies::call_v1(bytes.as_ptr() as i32, len)
            }
        };
        if size <= 0 || size as usize > MAX_MESSAGE_BYTES {
            return Err(unknown());
        }
        let mut response = vec![0; size as usize];
        // SAFETY: the destination is writable for exactly the validated response length.
        let read = unsafe {
            if VERIFICATION {
                crate::host::verify::read_v1(response.as_mut_ptr() as i32, size)
            } else {
                crate::host::cookies::read_v1(response.as_mut_ptr() as i32, size)
            }
        };
        if read != size {
            return Err(unknown());
        }
        Ok(response)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = bytes;
        Err(ProtectedError::new(
            ProtectedErrorCode::CapabilityUnavailable,
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_presence_fixtures() {
        let fixture = r#"{"op":"contains","v":1,"url":"https://example.test/","name":"waf_pass"}"#;
        let request: CookieRequestV1 = serde_json::from_str(fixture).expect("request");
        assert_eq!(
            encode_request(&request).expect("encode"),
            fixture.as_bytes()
        );
        for present in [true, false] {
            let fixture = format!(
                r#"{{"v":1,"ok":true,"value":{{"kind":"cookie_presence","present":{present}}}}}"#
            );
            let value = decode_response(fixture.as_bytes()).expect("presence");
            assert_eq!(value, CookieValueV1::CookiePresence { present });
            assert_eq!(
                serde_json::to_string(&value).expect("encode"),
                format!(r#"{{"kind":"cookie_presence","present":{present}}}"#)
            );
        }
        assert!(!format!("{request:?}").contains("example.test"));
    }
    #[test]
    fn rejects_malformed_fields_and_preserves_errors() {
        for fixture in [
            r#"{"v":1,"ok":true,"value":{"kind":"cookie_presence","present":true,"extra":0}}"#,
            r#"{"v":1,"ok":true,"value":{"kind":"cookie_presence","present":true,"present":false}}"#,
            r#"{"v":1,"v":1,"ok":true,"value":{"kind":"cookie_presence","present":true}}"#,
            r#"{"v":1,"ok":false,"error":{"code":"new_code"}}"#,
        ] {
            assert_eq!(
                decode_response(fixture.as_bytes())
                    .expect_err("invalid")
                    .code(),
                ProtectedErrorCode::UnknownProtocol
            );
        }
        let error =
            decode_response(br#"{"v":1,"ok":false,"error":{"code":"cookie_store_unavailable"}}"#)
                .expect_err("unavailable");
        assert_eq!(error.code(), ProtectedErrorCode::CookieStoreUnavailable);
        for name in ["", "a b", "a:b", "a=b", "é"] {
            assert!(validate_requirement("https://example.test/", name).is_err());
        }
        for url in [
            "http://example.test",
            "https:///x",
            "https://user@example.test/",
            "https://example.test/\n",
        ] {
            assert!(validate_url(url).is_err());
        }
    }
}
