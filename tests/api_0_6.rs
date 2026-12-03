//! Contract 0.6.0: payment reminder, push devices and preferences, NFS-e
//! imported from the national portal, overview `source` and revenue `origem`,
//! with a mocked HTTP server.

use arquivix_notas::*;
use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "arquivix_test_0123456789abcdef0123456789abcdef01234567";
const UUID: &str = "11111111-1111-4111-8111-111111111111";

async fn client(server: &MockServer) -> Arquivix {
    Arquivix::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap()
}

async fn setup(verb: &str, p: &str, status: u16, body: Value) -> (MockServer, Arquivix) {
    let server = MockServer::start().await;
    Mock::given(method(verb))
        .and(path(p))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    let arquivix = client(&server).await;
    (server, arquivix)
}

async fn sent_body(server: &MockServer) -> Value {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1, "exactly one request");
    serde_json::from_slice(&requests[0].body).unwrap_or(Value::Null)
}

fn external() -> Value {
    json!({ "id": UUID, "type": "nfse", "source": "external", "readOnly": true, "notice": null,
        "companyId": UUID, "environment": "live", "direction": "issued", "status": "authorized",
        "accessKey": "23071082200000000000000000000000000000000000000000", "nfseNumber": "42",
        "issuedAt": "2026-11-24T13:00:00.000Z", "competenceDate": "2026-11-24", "amount": 150.0,
        "providerTaxId": "41834687000148", "providerName": "Ana Doces", "takerTaxId": null,
        "takerName": "Cliente", "serviceCode": "010701", "serviceDescription": "Bolo",
        "cancelledAt": null, "importedAt": "2026-11-25T03:00:00.000Z" })
}

#[tokio::test]
async fn set_payment_reminder_sends_only_the_fields_given() {
    let p = format!("/v1/companies/{UUID}/payment-reminder");
    let (server, arquivix) = setup(
        "PUT",
        &p,
        200,
        json!({ "data": { "enabled": true, "daysAfterIssue": 5, "maxReminders": 2, "replyTo": null,
            "enabledAt": "2026-12-03T12:00:00.000Z", "updatedAt": "2026-12-03T12:00:00.000Z" } }),
    )
    .await;
    let reminder = arquivix
        .companies()
        .set_payment_reminder(
            UUID,
            &SetPaymentReminderParams {
                enabled: Some(true),
                days_after_issue: Some(5),
                reply_to: Some(None),
            },
        )
        .await
        .unwrap();
    assert!(reminder.enabled);
    assert_eq!(reminder.max_reminders, 2);
    assert_eq!(reminder.reply_to, None);
    assert_eq!(
        sent_body(&server).await,
        json!({ "enabled": true, "daysAfterIssue": 5, "replyTo": null })
    );
}

#[tokio::test]
async fn get_payment_reminder_reads_the_off_state() {
    let p = format!("/v1/companies/{UUID}/payment-reminder");
    let (_server, arquivix) = setup(
        "GET",
        &p,
        200,
        json!({ "data": { "enabled": false, "daysAfterIssue": 3, "maxReminders": 2, "replyTo": null,
            "enabledAt": null, "updatedAt": null } }),
    )
    .await;
    let reminder = arquivix
        .companies()
        .get_payment_reminder(UUID)
        .await
        .unwrap();
    assert!(!reminder.enabled);
    assert_eq!(reminder.days_after_issue, 3);
    assert_eq!(reminder.enabled_at, None);
}

#[tokio::test]
async fn payment_reminder_days_out_of_range_is_an_api_error() {
    let p = format!("/v1/companies/{UUID}/payment-reminder");
    let (_server, arquivix) = setup(
        "PUT",
        &p,
        422,
        json!({ "code": "ERROR_PAYMENT_REMINDER_DAYS_INVALID", "message": "1 a 30 dias." }),
    )
    .await;
    let err = arquivix
        .companies()
        .set_payment_reminder(
            UUID,
            &SetPaymentReminderParams {
                days_after_issue: Some(31),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(err.status(), 422);
    assert_eq!(err.code(), "ERROR_PAYMENT_REMINDER_DAYS_INVALID");
}

#[tokio::test]
async fn register_device_sends_token_and_platform() {
    let (server, arquivix) = setup(
        "POST",
        "/v1/devices",
        201,
        json!({ "data": { "id": UUID, "platform": "android",
            "createdAt": "2026-12-03T12:00:00.000Z", "updatedAt": "2026-12-03T12:00:00.000Z" } }),
    )
    .await;
    let device = arquivix
        .devices()
        .register(&RegisterDeviceParams {
            token: "fcm-token".into(),
            platform: DevicePlatform::Android,
        })
        .await
        .unwrap();
    assert_eq!(device.platform, DevicePlatform::Android);
    assert_eq!(
        sent_body(&server).await,
        json!({ "token": "fcm-token", "platform": "android" })
    );
}

#[tokio::test]
async fn devices_with_an_api_key_answer_user_required() {
    let (_server, arquivix) = setup(
        "POST",
        "/v1/devices",
        403,
        json!({ "code": "ERROR_USER_REQUIRED", "message": "Somente com sessão." }),
    )
    .await;
    let err = arquivix
        .devices()
        .register(&RegisterDeviceParams {
            token: "t".into(),
            platform: DevicePlatform::Ios,
        })
        .await
        .unwrap_err();
    assert_eq!(err.code(), "ERROR_USER_REQUIRED");
}

#[tokio::test]
async fn delete_device_answers_deleted() {
    let p = format!("/v1/devices/{UUID}");
    let (_server, arquivix) =
        setup("DELETE", &p, 200, json!({ "data": { "deleted": true } })).await;
    assert!(arquivix.devices().delete(UUID).await.unwrap().deleted);
}

#[tokio::test]
async fn update_notification_preferences_sends_only_what_changes() {
    let (server, arquivix) = setup(
        "PUT",
        "/v1/notification-preferences",
        200,
        json!({ "data": { "push": { "invoiceAuthorized": true, "invoiceRejected": true,
            "invoiceViewed": false, "invoicePaid": true, "dasMeiReminder": true } } }),
    )
    .await;
    let prefs = arquivix
        .notification_preferences()
        .update(&UpdateNotificationPreferencesParams {
            push: PushPreferencesUpdate {
                invoice_viewed: Some(false),
                ..Default::default()
            },
        })
        .await
        .unwrap();
    assert!(!prefs.push.invoice_viewed);
    assert!(prefs.push.das_mei_reminder);
    assert_eq!(
        sent_body(&server).await,
        json!({ "push": { "invoiceViewed": false } })
    );
}

#[tokio::test]
async fn get_notification_preferences() {
    let (_server, arquivix) = setup(
        "GET",
        "/v1/notification-preferences",
        200,
        json!({ "data": { "push": { "invoiceAuthorized": true, "invoiceRejected": true,
            "invoiceViewed": true, "invoicePaid": true, "dasMeiReminder": false } } }),
    )
    .await;
    let prefs = arquivix.notification_preferences().get().await.unwrap();
    assert!(!prefs.push.das_mei_reminder);
}

#[tokio::test]
async fn list_external_invoices_sends_the_filters() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/external-invoices"))
        .and(query_param("company_id", UUID))
        .and(query_param("direction", "received"))
        .and(query_param("year", "2026"))
        .and(query_param("limit", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [external()],
            "pagination": { "nextCursor": null, "hasMore": false, "limit": 10 } })))
        .mount(&server)
        .await;
    let page = client(&server)
        .await
        .external_invoices()
        .list(&ExternalInvoiceListParams {
            company_id: Some(UUID.into()),
            direction: Some(ExternalInvoiceDirection::Received),
            year: Some(2026),
            limit: Some(10),
            cursor: None,
        })
        .await
        .unwrap();
    assert_eq!(page.data.len(), 1);
    assert!(page.data[0].read_only);
    assert_eq!(page.data[0].direction, ExternalInvoiceDirection::Issued);
}

#[tokio::test]
async fn get_external_invoice() {
    let p = format!("/v1/external-invoices/{UUID}");
    let (_server, arquivix) = setup("GET", &p, 200, json!({ "data": external() })).await;
    let note = arquivix.external_invoices().get(UUID).await.unwrap();
    assert_eq!(note.nfse_number, "42");
    assert_eq!(note.amount, 150.0);
}

#[tokio::test]
async fn cancelling_an_external_invoice_is_read_only() {
    let p = format!("/v1/invoices/{UUID}/cancel");
    let (_server, arquivix) = setup(
        "POST",
        &p,
        409,
        json!({ "code": "ERROR_EXTERNAL_INVOICE_READ_ONLY", "message": "Somente leitura." }),
    )
    .await;
    let err = arquivix
        .invoices()
        .cancel(
            UUID,
            &InvoiceCancelParams::new(InvoiceCancellationReason::IssueError)
                .description("Cancelamento de teste da nota"),
        )
        .await
        .unwrap_err();
    assert_eq!(err.status(), 409);
    assert_eq!(err.code(), "ERROR_EXTERNAL_INVOICE_READ_ONLY");
}

#[tokio::test]
async fn overview_with_source_reads_external_and_nfe_lines() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/invoices/overview"))
        .and(query_param("source", "all"))
        .and(query_param("period", "30d"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {
            "period": "30d", "source": "all", "from": "2026-11-04", "to": "2026-12-03",
            "timezone": "America/Sao_Paulo",
            "counts": { "authorized": 2, "rejected": 0, "processing": 0, "viewed": 0, "paid": 0 },
            "dailyActivity": [],
            "recentInvoices": [
                { "id": UUID, "type": "nfse", "source": "external", "readOnly": true,
                  "companyId": UUID, "environment": "live", "status": "authorized", "number": 42,
                  "accessKey": "k", "amount": "150.00", "recipientName": "Cliente",
                  "authorizedAt": "2026-11-24T13:00:00.000Z", "createdAt": "2026-11-24T13:00:00.000Z" },
                { "id": UUID, "type": "nfe", "companyId": UUID, "environment": "test",
                  "status": "authorized", "number": 7, "accessKey": null, "amount": "10.00",
                  "recipientName": null, "externalId": null, "authorizedAt": null,
                  "createdAt": "2026-11-24T13:00:00.000Z" }
            ] } })))
        .mount(&server)
        .await;
    let overview = client(&server)
        .await
        .invoices()
        .overview_with(&OverviewParams {
            period: Some(OverviewPeriod::ThirtyDays),
            source: Some(OverviewSource::All),
        })
        .await
        .unwrap();
    assert_eq!(overview.source.as_deref(), Some("all"));
    match &overview.recent_invoices[0] {
        OverviewRecentInvoice::External(item) => assert_eq!(item.amount, "150.00"),
        other => panic!("expected an external line, got {other:?}"),
    }
    assert!(matches!(
        overview.recent_invoices[1],
        OverviewRecentInvoice::Nfe(_)
    ));
}

#[tokio::test]
async fn revenue_summary_by_origin_reads_both_totals() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/companies/{UUID}/revenue-summary")))
        .and(query_param("origem", "externa"))
        .and(query_param("year", "2026"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {
            "company_id": UUID, "year": 2026, "regime": "MEI", "origem": "externa",
            "faturado_ano": 150.0, "por_mes": [0,0,0,0,0,0,0,0,0,0,150,0],
            "faturado_por_origem": { "arquivix": 1000.0, "externa": 150.0 },
            "limite_base": "producao",
            "limite_vigente": 81000.0, "limite_regra": "R$ 81.000,00", "percentual_usado": 1.42,
            "projecao_ano": null, "faixa": "ok", "excesso": null, "excesso_efeito": null,
            "aviso_ano_anterior": null, "top_clientes": [], "top_servicos": [] } })))
        .mount(&server)
        .await;
    let summary = client(&server)
        .await
        .companies()
        .revenue_summary_by_origin(UUID, Some(2026), Some(RevenueOrigin::Externa))
        .await
        .unwrap();
    assert_eq!(summary.origem.as_deref(), Some("externa"));
    let by_origin = summary.faturado_por_origem.unwrap();
    assert_eq!(by_origin.arquivix, 1000.0);
    assert_eq!(by_origin.externa, 150.0);
    assert_eq!(summary.limite_base.as_deref(), Some("producao"));
}

#[test]
fn explained_error_reads_screen_and_where_to_fix() {
    let explained: arquivix_notas::types::receivables::ExplainedError =
        serde_json::from_value(json!({
            "codigo": "E0014", "mensagem_leiga": "Número já usado", "campo": "numeracao",
            "tela": "empresa.numeracao", "onde_corrigir": "Empresa > Numeração",
            "acao": "falar_com_suporte", "reconhecido": true, "mensagem_original": null
        }))
        .unwrap();
    assert_eq!(explained.tela.as_deref(), Some("empresa.numeracao"));
    assert_eq!(
        explained.onde_corrigir.as_deref(),
        Some("Empresa > Numeração")
    );
    assert_eq!(explained.acao, "falar_com_suporte");
}
