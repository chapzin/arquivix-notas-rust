//! Contract 0.7.0: due date and reminder per note, the receivable filter and
//! the Pix that is not available, with a mocked HTTP server.

use arquivix_notas::*;
use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "arquivix_test_0123456789abcdef0123456789abcdef01234567";
const UUID: &str = "11111111-1111-4111-8111-111111111111";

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

/// An authorized NFS-e as the API returns it, with the payment terms set.
fn invoice(due: Value, reminder: Value) -> Value {
    json!({
        "id": UUID, "companyId": "c_1", "tenantId": "ten_1", "environment": "test",
        "emailSnapshot": {}, "externalId": null, "idempotencyKey": null, "status": "authorized",
        "customerSnapshot": { "name": "Customer", "taxId": "52998224725" },
        "serviceSnapshot": { "code": "010101", "description": "Servico", "municipalityCode": "3550308" },
        "taxSnapshot": {}, "amount": 10.5, "currency": "BRL", "competenceDate": "2026-12-04",
        "dpsId": null, "dpsSeries": null, "dpsNumber": null, "accessKey": null, "nfseNumber": null,
        "fiscalProvider": "nacional", "fiscalSchemaVersion": "1.01", "issuedAt": null, "authorizedAt": null,
        "lastErrorCode": null, "lastErrorMessage": null, "lastErrorProvider": null, "documentsReadyAt": null,
        "lastEmailStatus": null, "lastEmailSentAt": null, "createdAt": "2026-12-04T00:00:00Z",
        "updatedAt": "2026-12-04T00:00:00Z", "documentsStatus": "ready", "emailStatus": null,
        "stage": "completed", "scheduledFor": null, "cancellationReason": null,
        "cancellationDescription": null, "cancelledAt": null, "cancellationRequestedAt": null,
        "paymentDueDate": due, "paymentReminder": reminder
    })
}

async fn sent_bodies(server: &MockServer) -> Vec<Value> {
    server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|r| serde_json::from_slice(&r.body).unwrap_or(Value::Null))
        .collect()
}

#[tokio::test]
async fn set_payment_terms_sends_both_keys_even_when_null() {
    let p = format!("/v1/invoices/{UUID}/payment-terms");
    let (server, arquivix) = setup(
        "PUT",
        &p,
        200,
        json!({ "data": invoice(json!("2026-12-20"), json!(true)) }),
    )
    .await;
    let params = PaymentTermsParams {
        due_date: Some("2026-12-20".into()),
        reminder: Some(true),
    };
    let invoice = arquivix
        .invoices()
        .set_payment_terms(UUID, &params)
        .await
        .unwrap();
    assert_eq!(invoice.payment_due_date.as_deref(), Some("2026-12-20"));
    assert_eq!(invoice.payment_reminder, Some(true));
    arquivix
        .invoices()
        .set_payment_terms(UUID, &PaymentTermsParams::default())
        .await
        .unwrap();
    let bodies = sent_bodies(&server).await;
    assert_eq!(
        bodies[0],
        json!({ "dueDate": "2026-12-20", "reminder": true })
    );
    assert_eq!(bodies[1], json!({ "dueDate": null, "reminder": null }));
}

#[tokio::test]
async fn set_payment_terms_reports_an_invalid_date() {
    let p = format!("/v1/invoices/{UUID}/payment-terms");
    let (_server, arquivix) = setup(
        "PUT",
        &p,
        422,
        json!({ "code": "ERROR_PAYMENT_DUE_DATE_INVALID", "message": "Vencimento inválido." }),
    )
    .await;
    let params = PaymentTermsParams {
        due_date: Some("2020-01-01".into()),
        reminder: None,
    };
    let err = arquivix
        .invoices()
        .set_payment_terms(UUID, &params)
        .await
        .unwrap_err();
    assert_eq!(err.status(), 422);
    assert_eq!(err.code(), "ERROR_PAYMENT_DUE_DATE_INVALID");
}

#[tokio::test]
async fn list_filters_by_payment() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/invoices"))
        .and(query_param("payment", "receivable"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [], "pagination": { "limit": 50, "hasMore": false, "nextCursor": null } })),
        )
        .expect(1)
        .mount(&server)
        .await;
    let arquivix = Arquivix::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    let params = InvoiceListParams {
        payment: Some("receivable".into()),
        ..Default::default()
    };
    arquivix.invoices().list(&params).await.unwrap();
}

#[tokio::test]
async fn pix_says_why_it_is_unavailable() {
    let p = format!("/v1/invoices/{UUID}/pix");
    let (_server, arquivix) = setup(
        "GET",
        &p,
        200,
        json!({ "data": { "invoiceId": UUID, "copiaECola": null, "amount": null,
            "unavailable": { "code": "ISS_WITHHELD_WITHOUT_AMOUNT", "message": "ISS retido sem o valor retido." } } }),
    )
    .await;
    let pix = arquivix.invoices().pix(UUID).await.unwrap();
    assert!(pix.copia_e_cola.is_none());
    assert_eq!(
        pix.unavailable.map(|u| u.code).as_deref(),
        Some("ISS_WITHHELD_WITHOUT_AMOUNT")
    );
}
