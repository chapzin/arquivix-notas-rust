//! Pix of the company and of the note, the manual payment mark and the
//! e-mail preferences, with a mocked HTTP server.

use arquivix_notas::*;
use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "arquivix_test_0123456789abcdef0123456789abcdef01234567";
const UUID: &str = "11111111-1111-4111-8111-111111111111";

async fn setup(verb: &str, p: &str, body: Value) -> (MockServer, Arquivix) {
    let server = MockServer::start().await;
    Mock::given(method(verb))
        .and(path(p))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(&server)
        .await;
    let arquivix = Arquivix::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    (server, arquivix)
}

async fn sent_body(server: &MockServer) -> Value {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1, "exactly one request");
    serde_json::from_slice(&requests[0].body).unwrap_or(Value::Null)
}

#[tokio::test]
async fn set_pix_key_sends_the_declaration() {
    let p = format!("/v1/companies/{UUID}/pix-key");
    let (server, arquivix) = setup(
        "PUT",
        &p,
        json!({ "data": { "type": "email", "key": "financeiro@example.com", "declaredByOwner": true,
            "matchesCompanyTaxId": false, "warning": "Quem paga vê o nome do titular.",
            "updatedAt": "2026-12-01T12:00:00.000Z" } }),
    )
    .await;
    let key = arquivix
        .companies()
        .set_pix_key(
            UUID,
            &SetPixKeyParams {
                key_type: PixKeyType::Email,
                key: "financeiro@example.com".into(),
                declared_by_owner: Some(true),
            },
        )
        .await
        .unwrap();
    assert_eq!(key.key_type, PixKeyType::Email);
    assert!(!key.matches_company_tax_id);
    assert_eq!(
        sent_body(&server).await,
        json!({ "type": "email", "key": "financeiro@example.com", "declaredByOwner": true })
    );
}

#[tokio::test]
async fn get_pix_key_is_none_without_a_key() {
    let p = format!("/v1/companies/{UUID}/pix-key");
    let (_server, arquivix) = setup("GET", &p, json!({ "data": null })).await;
    assert_eq!(arquivix.companies().get_pix_key(UUID).await.unwrap(), None);
}

#[tokio::test]
async fn invoice_pix_reads_the_code() {
    let p = format!("/v1/invoices/{UUID}/pix");
    let (_server, arquivix) = setup(
        "GET",
        &p,
        json!({ "data": { "invoiceId": UUID, "copiaECola": "000201...6304ABCD", "amount": 950.5 } }),
    )
    .await;
    let pix = arquivix.invoices().pix(UUID).await.unwrap();
    assert_eq!(pix.amount, Some(950.5));
    assert_eq!(pix.copia_e_cola.as_deref(), Some("000201...6304ABCD"));
}

#[tokio::test]
async fn email_preferences_update_sends_the_flag() {
    let (server, arquivix) = setup(
        "PUT",
        "/v1/email-preferences",
        json!({ "data": { "dasMeiReminder": false } }),
    )
    .await;
    let prefs = arquivix
        .email_preferences()
        .update(&EmailPreferences {
            das_mei_reminder: false,
        })
        .await
        .unwrap();
    assert!(!prefs.das_mei_reminder);
    assert_eq!(sent_body(&server).await, json!({ "dasMeiReminder": false }));
}

#[test]
fn viewed_event_is_listed() {
    assert!(WEBHOOK_EVENTS.contains(&"nfse.invoice.viewed"));
}
