//! Contract 0.8.0: a payment marks the invoice as paid, payments without an
//! invoice and the pick of the invoice, with a mocked HTTP server.

use arquivix_notas::*;
use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "arquivix_test_0123456789abcdef0123456789abcdef01234567";
const UUID: &str = "11111111-1111-4111-8111-111111111111";
const INVOICE: &str = "22222222-2222-4222-8222-222222222222";

async fn setup(verb: &str, p: &str, status: u16, body: Value) -> (MockServer, Arquivix) {
    let server = MockServer::start().await;
    Mock::given(method(verb))
        .and(path(p))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    let arquivix = Arquivix::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    (server, arquivix)
}

fn connection(issue_on_payment: bool) -> Value {
    json!({
        "id": UUID, "provider": "asaas", "environment": "test", "companyId": INVOICE,
        "state": "active", "externalAccountId": "acc", "activeFrom": null,
        "webhookUrl": "https://api-notas.arquivix.com/v1/integrations/inbound/x",
        "createdAt": "2026-12-03T00:00:00Z", "issueOnPayment": issue_on_payment,
        "credentialHints": { "access_token": "WXYZ", "webhookToken": null }
    })
}

fn operation(payment_match: &str, paid_invoice_id: Value) -> Value {
    json!({
        "id": UUID, "amountCents": 100000, "blockReason": null, "commercialState": "paid",
        "currency": "BRL", "customer": { "name": "Ana", "email": null, "taxId": "52998224725", "taxIdMasked": false },
        "fiscalStatus": "blocked", "invoiceId": null, "operationKey": "asaas:pay_1",
        "paidAt": "2026-12-03T15:00:00Z", "createdAt": "2026-12-03T15:00:00Z",
        "updatedAt": "2026-12-03T15:00:00Z", "paymentMatch": payment_match,
        "paidInvoiceId": paid_invoice_id
    })
}

async fn sent_body(server: &MockServer) -> Value {
    let requests = server.received_requests().await.unwrap();
    serde_json::from_slice(&requests[0].body).unwrap()
}

#[tokio::test]
async fn update_sends_issue_on_payment_and_reads_credential_hints() {
    let p = format!("/v1/integrations/connections/{UUID}");
    let (server, arquivix) = setup("PATCH", &p, 200, json!({ "data": connection(false) })).await;
    let conn = arquivix
        .integration_connections()
        .update(
            UUID,
            &IntegrationConnectionUpdateParams {
                issue_on_payment: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(sent_body(&server).await, json!({ "issueOnPayment": false }));
    assert!(!conn.issue_on_payment);
    assert_eq!(
        conn.credential_hints.get("access_token"),
        Some(&Some("WXYZ".to_owned()))
    );
    assert_eq!(conn.credential_hints.get("webhookToken"), Some(&None));
}

#[tokio::test]
async fn issue_on_payment_in_live_is_locked() {
    let p = format!("/v1/integrations/connections/{UUID}");
    let body = json!({
        "code": "ERROR_INTEGRATION_ISSUE_ON_PAYMENT_LOCKED",
        "message": "Issuing on payment is coming soon in live"
    });
    let (_server, arquivix) = setup("PATCH", &p, 409, body).await;
    let err = arquivix
        .integration_connections()
        .update(
            UUID,
            &IntegrationConnectionUpdateParams {
                issue_on_payment: true,
            },
        )
        .await
        .unwrap_err();
    assert_eq!(err.status(), 409);
    assert_eq!(err.code(), "ERROR_INTEGRATION_ISSUE_ON_PAYMENT_LOCKED");
}

#[tokio::test]
async fn create_sends_issue_on_payment_only_when_given() {
    let created = json!({ "data": { "connection": connection(true), "secrets": {} } });
    let (server, arquivix) = setup("POST", "/v1/integrations/connections", 201, created).await;
    let _ = arquivix
        .integration_connections()
        .create(&IntegrationConnectionCreateParams {
            provider: "asaas".into(),
            company_id: INVOICE.into(),
            credentials: Default::default(),
            environment: Some(Environment::Test),
            active_from: None,
            issue_on_payment: Some(true),
        })
        .await;
    let body = sent_body(&server).await;
    assert_eq!(body["issueOnPayment"], json!(true));
}

#[tokio::test]
async fn list_unmatched_sends_filters_and_reads_candidates() {
    let server = MockServer::start().await;
    let row = {
        let mut row = operation("ambiguous", Value::Null);
        row["candidates"] = json!([
            { "invoiceId": INVOICE, "nfseNumber": "7", "amountCents": 100000,
              "issuedAt": "2026-12-01T00:00:00Z", "paidAt": null },
            { "invoiceId": UUID, "nfseNumber": null, "amountCents": 100000,
              "issuedAt": "2026-12-02T00:00:00Z", "paidAt": null }
        ]);
        row
    };
    Mock::given(method("GET"))
        .and(path("/v1/integrations/payments/unmatched"))
        .and(query_param("environment", "test"))
        .and(query_param("limit", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [row] })))
        .mount(&server)
        .await;
    let arquivix = Arquivix::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    let rows = arquivix
        .integration_payments()
        .list_unmatched(&IntegrationUnmatchedListParams {
            environment: Some(Environment::Test),
            limit: Some(10),
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].operation.payment_match.as_deref(),
        Some("ambiguous")
    );
    assert_eq!(rows[0].candidates.len(), 2);
    assert_eq!(rows[0].candidates[0].nfse_number.as_deref(), Some("7"));
    assert_eq!(rows[0].candidates[1].nfse_number, None);
}

#[tokio::test]
async fn match_payment_sends_the_invoice() {
    let p = format!("/v1/integrations/operations/{UUID}/match");
    let (server, arquivix) = setup(
        "POST",
        &p,
        200,
        json!({ "data": operation("matched", json!(INVOICE)) }),
    )
    .await;
    let op = arquivix
        .integration_operations()
        .match_payment(UUID, INVOICE)
        .await
        .unwrap();
    assert_eq!(sent_body(&server).await, json!({ "invoiceId": INVOICE }));
    assert_eq!(op.payment_match.as_deref(), Some("matched"));
    assert_eq!(op.paid_invoice_id.as_deref(), Some(INVOICE));
}

#[tokio::test]
async fn unknown_payment_match_passes_through() {
    let p = format!("/v1/integrations/operations/{UUID}/match");
    let (_server, arquivix) = setup(
        "POST",
        &p,
        200,
        json!({ "data": operation("future_state", Value::Null) }),
    )
    .await;
    let op = arquivix
        .integration_operations()
        .match_payment(UUID, INVOICE)
        .await
        .unwrap();
    assert_eq!(op.payment_match.as_deref(), Some("future_state"));
}
