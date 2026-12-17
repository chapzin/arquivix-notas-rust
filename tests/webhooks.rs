//! Webhook signature verification — the shared HMAC-SHA256 known vector.

#![allow(deprecated)]

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use arquivix_notas::{verify_signature, verify_signature_v1_at, WEBHOOK_EVENTS};

const BODY: &str = r#"{"type":"nfse.invoice.authorized","data":{"id":"inv_1"}}"#;
const SECRET: &str = "whsec_test_123";
const SIGNATURE: &str = "sha256=8f9bd040d8f717b19618ab3395ddfa4b8c176b8dc863195227b88dd85426bbbc";

#[test]
fn accepts_known_hmac_vector() {
    assert!(verify_signature(BODY, Some(SIGNATURE), SECRET));
    assert!(verify_signature(BODY.as_bytes(), Some(SIGNATURE), SECRET));
}

#[test]
fn accepts_header_with_whitespace() {
    assert!(verify_signature(
        BODY,
        Some("  sha256=8f9bd040d8f717b19618ab3395ddfa4b8c176b8dc863195227b88dd85426bbbc  "),
        SECRET
    ));
}

#[test]
fn rejects_tampered_body() {
    let tampered = BODY.replace("inv_1", "inv_2");
    assert!(!verify_signature(
        tampered.as_str(),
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
    // Missing the sha256= prefix.
    assert!(!verify_signature(
        BODY,
        Some("8f9bd040d8f717b19618ab3395ddfa4b8c176b8dc863195227b88dd85426bbbc"),
        SECRET
    ));
    assert!(!verify_signature(BODY, Some("sha256=zzzz"), SECRET));
    // Empty secret.
    assert!(!verify_signature(BODY, Some(SIGNATURE), ""));
}

#[test]
fn webhook_events_list_is_complete() {
    assert_eq!(WEBHOOK_EVENTS.len(), 51);
    assert_eq!(WEBHOOK_EVENTS[49], "cte.document.corrected");
    assert!(WEBHOOK_EVENTS.contains(&"nfse.invoice.fiscal_discrepancy"));
    assert!(!WEBHOOK_EVENTS.contains(&"webhook.test"));
    assert!(WEBHOOK_EVENTS.contains(&"nfse.invoice.authorized"));
    assert!(WEBHOOK_EVENTS.contains(&"nfse.invoice.taker_rejected"));
}

const V1_SECRET: &str = "whsec_test_123";
const V1_TIMESTAMP: &str = "1797528000";
const V1_BODY: &str = r#"{"id":"evt_1","type":"nfse.invoice.authorized"}"#;
const V1_SIGNATURE: &str = "v1=426d10cefb4f5edfa3120727c67d6553affe160f8a5a86551f93e20c04b7f2a5";
const FIVE_MINUTES: Duration = Duration::from_secs(300);

fn v1_now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_797_528_000)
}

fn verify_v1(body: &str, timestamp: Option<&str>, signature: Option<&str>, secret: &str) -> bool {
    verify_signature_v1_at(body, timestamp, signature, secret, v1_now(), FIVE_MINUTES)
}

#[test]
fn v1_accepts_known_vector() {
    assert!(verify_v1(
        V1_BODY,
        Some(V1_TIMESTAMP),
        Some(V1_SIGNATURE),
        V1_SECRET
    ));
    assert!(verify_signature_v1_at(
        V1_BODY.as_bytes(),
        Some(" 1797528000 "),
        Some(V1_SIGNATURE),
        V1_SECRET,
        v1_now(),
        FIVE_MINUTES
    ));
}

#[test]
fn v1_tolerance_both_directions() {
    let at = |now: SystemTime, tolerance: Duration| {
        verify_signature_v1_at(
            V1_BODY,
            Some(V1_TIMESTAMP),
            Some(V1_SIGNATURE),
            V1_SECRET,
            now,
            tolerance,
        )
    };
    assert!(at(v1_now() + FIVE_MINUTES, FIVE_MINUTES));
    assert!(at(v1_now() - FIVE_MINUTES, FIVE_MINUTES));
    assert!(!at(v1_now() + Duration::from_secs(360), FIVE_MINUTES));
    assert!(!at(v1_now() - Duration::from_secs(360), FIVE_MINUTES));
    assert!(at(
        v1_now() + Duration::from_secs(360),
        Duration::from_secs(600)
    ));
}

#[test]
fn v1_rejects_tampered_body_or_wrong_secret() {
    let tampered = V1_BODY.replace("evt_1", "evt_2");
    assert!(!verify_v1(
        &tampered,
        Some(V1_TIMESTAMP),
        Some(V1_SIGNATURE),
        V1_SECRET
    ));
    assert!(!verify_v1(
        V1_BODY,
        Some(V1_TIMESTAMP),
        Some(V1_SIGNATURE),
        "whsec_other"
    ));
    assert!(!verify_v1(
        V1_BODY,
        Some(V1_TIMESTAMP),
        Some(V1_SIGNATURE),
        ""
    ));
}

#[test]
fn v1_rejects_missing_or_malformed_timestamp() {
    for timestamp in [
        None,
        Some(""),
        Some("abc"),
        Some("1797528000.5"),
        Some("1797528001"),
    ] {
        assert!(
            !verify_v1(V1_BODY, timestamp, Some(V1_SIGNATURE), V1_SECRET),
            "{timestamp:?}"
        );
    }
}

#[test]
fn v1_rejects_missing_or_malformed_signature() {
    let hex = &V1_SIGNATURE[3..];
    let upper = format!("v1={}", hex.to_uppercase());
    let sha = format!("sha256={hex}");
    let short = &V1_SIGNATURE[..V1_SIGNATURE.len() - 2];
    for signature in [
        None,
        Some(""),
        Some(hex),
        Some(sha.as_str()),
        Some(upper.as_str()),
        Some(short),
        Some("v1=zzzz"),
    ] {
        assert!(
            !verify_v1(V1_BODY, Some(V1_TIMESTAMP), signature, V1_SECRET),
            "{signature:?}"
        );
    }
}
