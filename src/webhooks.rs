//! Webhook signature verification (HMAC-SHA256, constant-time compare).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// How far `X-Arquivix-Timestamp` may be from now before
/// [`verify_signature_v1`] rejects the delivery.
pub const DEFAULT_WEBHOOK_TOLERANCE: Duration = Duration::from_secs(300);

/// Verify `X-Arquivix-Timestamp` + `X-Arquivix-Signature-V1: v1=<hex>`, the
/// HMAC-SHA256 of `<timestamp>.<raw body>`, against the current clock with
/// [`DEFAULT_WEBHOOK_TOLERANCE`] (5 minutes), so a captured request cannot be
/// replayed. Returns `false` — never panics — for missing/malformed headers,
/// an empty secret, a stale timestamp or a mismatch. Comparison is
/// constant-time.
///
/// ```
/// use arquivix_notas::verify_signature_v1;
///
/// # fn handle(raw_body: &[u8], timestamp: Option<&str>, signature: Option<&str>) -> bool {
/// verify_signature_v1(raw_body, timestamp, signature, "whsec_…")
/// # }
/// ```
pub fn verify_signature_v1(
    raw_body: impl AsRef<[u8]>,
    timestamp_header: Option<&str>,
    signature_header: Option<&str>,
    secret: &str,
) -> bool {
    verify_signature_v1_at(
        raw_body,
        timestamp_header,
        signature_header,
        secret,
        SystemTime::now(),
        DEFAULT_WEBHOOK_TOLERANCE,
    )
}

/// [`verify_signature_v1`] with an explicit clock and tolerance.
///
/// ```
/// use std::time::{Duration, UNIX_EPOCH};
/// use arquivix_notas::verify_signature_v1_at;
///
/// let body = r#"{"id":"evt_1","type":"nfse.invoice.authorized"}"#;
/// let signature = "v1=426d10cefb4f5edfa3120727c67d6553affe160f8a5a86551f93e20c04b7f2a5";
/// let now = UNIX_EPOCH + Duration::from_secs(1_797_528_000);
/// let tolerance = Duration::from_secs(300);
/// assert!(verify_signature_v1_at(body, Some("1797528000"), Some(signature), "whsec_test_123", now, tolerance));
/// ```
pub fn verify_signature_v1_at(
    raw_body: impl AsRef<[u8]>,
    timestamp_header: Option<&str>,
    signature_header: Option<&str>,
    secret: &str,
    now: SystemTime,
    tolerance: Duration,
) -> bool {
    if secret.is_empty() {
        return false;
    }
    let Some(timestamp) = timestamp_header.map(str::trim) else {
        return false;
    };
    if timestamp.is_empty()
        || timestamp.len() > 12
        || !timestamp.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let Ok(sent) = timestamp.parse::<u64>() else {
        return false;
    };
    let now_secs = match now.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs(),
        Err(_) => return false,
    };
    if now_secs.abs_diff(sent) > tolerance.as_secs() {
        return false;
    }
    let Some(received) = signature_header
        .and_then(|header| header.trim().strip_prefix("v1="))
        .and_then(decode_lower_hex_sha256)
    else {
        return false;
    };
    let mut mac = match HmacSha256::new_from_slice(secret.as_bytes()) {
        Ok(mac) => mac,
        Err(_) => return false,
    };
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(raw_body.as_ref());
    mac.verify_slice(&received).is_ok()
}

/// Decode 64 lowercase hex digits (a SHA-256 tag); `None` otherwise.
fn decode_lower_hex_sha256(hex: &str) -> Option<Vec<u8>> {
    if hex.len() != 64
        || !hex
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return None;
    }
    decode_hex(hex)
}

/// Verify a `sha256=<hex>` webhook signature against the raw body and secret.
///
/// Accepts the raw request body exactly as received (no re-serialization) and
/// the `X-Arquivix-Signature` header value. Returns `false` — never panics — for
/// missing/malformed headers, an empty secret, or a mismatched signature.
/// Comparison is constant-time.
///
/// ```
/// # #![allow(deprecated)]
/// use arquivix_notas::verify_signature;
///
/// let body = r#"{"type":"nfse.invoice.authorized","data":{"id":"inv_1"}}"#;
/// let header = "sha256=8f9bd040d8f717b19618ab3395ddfa4b8c176b8dc863195227b88dd85426bbbc";
/// assert!(verify_signature(body, Some(header), "whsec_test_123"));
/// assert!(!verify_signature(body, Some(header), "whsec_other"));
/// ```
#[deprecated(
    since = "0.9.0",
    note = "use verify_signature_v1: X-Arquivix-Signature has no timestamp and is sent only until 2027-06-30"
)]
pub fn verify_signature(
    raw_body: impl AsRef<[u8]>,
    signature_header: Option<&str>,
    secret: &str,
) -> bool {
    if secret.is_empty() {
        return false;
    }
    let Some(header) = signature_header else {
        return false;
    };
    let Some(hex) = header.trim().strip_prefix("sha256=") else {
        return false;
    };
    if hex.len() != 64
        || !hex
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return false;
    }
    let Some(received) = decode_hex(hex) else {
        return false;
    };
    let mut mac = match HmacSha256::new_from_slice(secret.as_bytes()) {
        Ok(mac) => mac,
        // HMAC accepts keys of any length; this is unreachable in practice.
        Err(_) => return false,
    };
    mac.update(raw_body.as_ref());
    // verify_slice performs a constant-time comparison of the tags.
    mac.verify_slice(&received).is_ok()
}

/// Decode an ASCII hex string into bytes; `None` on odd length or bad digits.
fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    let bytes = hex.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    bytes
        .chunks_exact(2)
        .map(|pair| Some((hex_val(pair[0])? << 4) | hex_val(pair[1])?))
        .collect::<Option<Vec<u8>>>()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::*;

    const BODY: &str = r#"{"type":"nfse.invoice.authorized","data":{"id":"inv_1"}}"#;
    const SECRET: &str = "whsec_test_123";
    const SIGNATURE: &str =
        "sha256=8f9bd040d8f717b19618ab3395ddfa4b8c176b8dc863195227b88dd85426bbbc";

    #[test]
    fn accepts_known_vector() {
        assert!(verify_signature(BODY, Some(SIGNATURE), SECRET));
        assert!(verify_signature(BODY.as_bytes(), Some(SIGNATURE), SECRET));
    }

    #[test]
    fn rejects_tampered_body() {
        assert!(!verify_signature(
            BODY.replace("inv_1", "inv_2").as_str(),
            Some(SIGNATURE),
            SECRET
        ));
    }

    #[test]
    fn rejects_wrong_secret() {
        assert!(!verify_signature(BODY, Some(SIGNATURE), "whsec_other"));
    }

    #[test]
    fn rejects_malformed_headers() {
        assert!(!verify_signature(BODY, None, SECRET));
        assert!(!verify_signature(BODY, Some(""), SECRET));
        assert!(!verify_signature(
            BODY,
            Some("8f9bd040d8f717b19618ab3395ddfa4b8c176b8dc863195227b88dd85426bbbc"),
            SECRET
        ));
        assert!(!verify_signature(BODY, Some("sha256=zzzz"), SECRET));
        assert!(!verify_signature(BODY, Some(SIGNATURE), ""));
    }
}
