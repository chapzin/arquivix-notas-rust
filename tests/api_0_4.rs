//! Operations added by API contract 0.4.0, with a mocked HTTP server:
//! method, path, query, headers, body and parsing.

use std::collections::BTreeMap;

use arquivix_notas::*;
use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "arquivix_test_0123456789abcdef0123456789abcdef01234567";
const UUID: &str = "11111111-1111-4111-8111-111111111111";

async fn setup(verb: &str, p: &str, status: u16, body: Value) -> (MockServer, Arquivix) {
    let server = MockServer::start().await;
    let template = if body.is_null() {
        ResponseTemplate::new(status)
    } else {
        ResponseTemplate::new(status).set_body_json(body)
    };
    Mock::given(method(verb))
        .and(path(p))
        .respond_with(template)
        .mount(&server)
        .await;
    let arquivix = Arquivix::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    (server, arquivix)
}

async fn sent(server: &MockServer) -> (wiremock::Request, Value) {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1, "exactly one request");
    let request = requests.into_iter().next().unwrap();
    let body = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
    (request, body)
}

fn query(request: &wiremock::Request) -> BTreeMap<String, String> {
    request.url.query_pairs().into_owned().collect()
}

fn page(items: Value) -> Value {
    json!({ "data": items, "pagination": { "limit": 50, "hasMore": false, "nextCursor": null } })
}

#[tokio::test]
async fn revenue_summary_sends_the_year_and_parses_snake_case() {
    let (server, arquivix) = setup(
        "GET",
        &format!("/v1/companies/{UUID}/revenue-summary"),
        200,
        json!({ "data": {
            "company_id": UUID, "year": 2026, "regime": "mei",
            "faturado_ano": 65000.5, "por_mes": [0,0,0,0,0,0,0,0,0,0,0,65000.5],
            "limite_vigente": 81000, "limite_regra": "MEI: R$ 81.000,00",
            "percentual_usado": 80.2, "projecao_ano": 70000, "faixa": "atencao",
            "top_clientes": [{ "nome": "Cliente", "total": 1000 }],
            "top_servicos": [{ "codigo": null, "descricao": "Site", "total": 1000 }]
        } }),
    )
    .await;
    let r = arquivix
        .companies()
        .revenue_summary(UUID, Some(2026))
        .await
        .unwrap();
    assert_eq!(r.faixa.as_deref(), Some("atencao"));
    assert_eq!(r.por_mes.len(), 12);
    assert_eq!(r.top_servicos[0].codigo, None);
    assert_eq!(query(&sent(&server).await.0)["year"], "2026");
}

#[tokio::test]
async fn revenue_summary_without_year_sends_no_query() {
    let (server, arquivix) = setup(
        "GET",
        &format!("/v1/companies/{UUID}/revenue-summary"),
        200,
        json!({ "data": {
            "company_id": UUID, "year": 2026, "regime": null, "faturado_ano": 0,
            "por_mes": [], "limite_vigente": null, "limite_regra": "-",
            "percentual_usado": null, "projecao_ano": null, "faixa": null,
            "top_clientes": [], "top_servicos": []
        } }),
    )
    .await;
    let r = arquivix
        .companies()
        .revenue_summary(UUID, None)
        .await
        .unwrap();
    assert_eq!(r.limite_vigente, None);
    assert!(query(&sent(&server).await.0).is_empty());
}

#[tokio::test]
async fn dps_check_and_procurador() {
    let (server, arquivix) = setup(
        "POST",
        &format!("/v1/companies/{UUID}/dps-sequence/check"),
        200,
        json!({ "data": { "series": "00001", "nextNumber": 10, "usedNumbers": [10, 11],
            "suggestedNext": 12, "moreMayBeUsed": false, "checkedAt": null } }),
    )
    .await;
    let c = arquivix.dps_sequence().check(UUID).await.unwrap();
    assert_eq!(c.suggested_next, 12);
    sent(&server).await;

    let (_server, arquivix) = setup(
        "GET",
        &format!("/v1/companies/{UUID}/certificates/procurador"),
        200,
        json!({ "data": { "available": true, "taxId": "12345678000199", "companyProxy": false } }),
    )
    .await;
    let p = arquivix.certificates().procurador(UUID).await.unwrap();
    assert!(p.available);
}

#[tokio::test]
async fn dps_confirm_sends_the_last_number() {
    let (server, arquivix) = setup(
        "POST",
        &format!("/v1/companies/{UUID}/dps-sequence/confirm"),
        200,
        json!({ "data": { "lastNumber": 41, "series": "00001" } }),
    )
    .await;
    let params = DpsSequenceSetParams {
        last_number: Some(41),
    };
    let d = arquivix
        .dps_sequence()
        .confirm(UUID, &params)
        .await
        .unwrap();
    assert_eq!(d.last_number, 41);
    assert_eq!(sent(&server).await.1, json!({ "lastNumber": 41 }));
}

#[tokio::test]
async fn nfe_settings_check_sefaz() {
    let (server, arquivix) = setup(
        "GET",
        &format!("/v1/companies/{UUID}/nfe-settings"),
        200,
        json!({ "data": { "companyId": UUID } }),
    )
    .await;
    let s = arquivix
        .companies()
        .get_nfe_settings(UUID, Some("sefaz"))
        .await
        .unwrap();
    assert_eq!(s["companyId"], UUID);
    assert_eq!(query(&sent(&server).await.0)["check"], "sefaz");
}

#[tokio::test]
async fn validate_with_xml_sends_the_body() {
    let (server, arquivix) = setup(
        "POST",
        "/v1/invoices/validate",
        200,
        json!({ "data": { "valid": true } }),
    )
    .await;
    let body = json!({ "type": "nfe", "companyId": UUID });
    let v = arquivix.invoices().validate(&body, true).await.unwrap();
    assert_eq!(v["valid"], true);
    let (request, sent_body) = sent(&server).await;
    assert_eq!(query(&request)["includeXml"], "true");
    assert_eq!(sent_body, body);
}

#[tokio::test]
async fn create_nfe_sends_the_idempotency_key() {
    let (server, arquivix) = setup(
        "POST",
        "/v1/invoices",
        202,
        json!({ "data": { "id": UUID, "status": "queued" } }),
    )
    .await;
    let body = json!({ "type": "nfce", "companyId": UUID });
    arquivix
        .invoices()
        .create_nfe(&body, Some("pedido-1"))
        .await
        .unwrap();
    let (request, _) = sent(&server).await;
    assert_eq!(
        request
            .headers
            .get("idempotency-key")
            .unwrap()
            .to_str()
            .unwrap(),
        "pedido-1"
    );
}

#[tokio::test]
async fn numbering_and_gaps_send_the_type() {
    let (server, arquivix) = setup(
        "GET",
        "/v1/invoices/number-gaps",
        200,
        json!({ "data": [{ "companyId": UUID, "series": 1, "start": 3, "end": 5 }] }),
    )
    .await;
    let params = NfeNumberingParams {
        r#type: NfeType::Nfce,
        company_id: Some(UUID.to_owned()),
    };
    let gaps = arquivix.invoices().number_gaps(&params).await.unwrap();
    assert_eq!(gaps[0].end, 5);
    let q = query(&sent(&server).await.0);
    assert_eq!(q["type"], "nfce");
    assert_eq!(q["companyId"], UUID);

    let (_s, arquivix) = setup(
        "GET",
        "/v1/invoices/numbering",
        200,
        json!({ "data": [{ "companyId": UUID, "series": 1, "lastNumber": 9 }] }),
    )
    .await;
    let n = arquivix.invoices().numbering(&params).await.unwrap();
    assert_eq!(n[0].last_number, 9);
}

#[tokio::test]
async fn inutilizations_list_and_create() {
    let (server, arquivix) = setup(
        "GET",
        "/v1/invoices/inutilizations",
        200,
        page(json!([{ "id": UUID, "status": "completed" }])),
    )
    .await;
    let params = NfeInutilizationListParams {
        r#type: NfeType::Nfe,
        company_id: None,
        status: None,
        limit: Some(10),
        cursor: None,
    };
    let p = arquivix
        .invoices()
        .list_inutilizations(&params)
        .await
        .unwrap();
    assert_eq!(p.data[0]["status"], "completed");
    let q = query(&sent(&server).await.0);
    assert_eq!(q["type"], "nfe");
    assert_eq!(q["limit"], "10");

    let (server, arquivix) = setup(
        "POST",
        "/v1/invoices/inutilizations",
        202,
        json!({ "data": { "id": UUID } }),
    )
    .await;
    let create = NfeInutilizationCreateParams {
        r#type: NfeType::Nfe,
        company_id: UUID.to_owned(),
        series: 1,
        start: 10,
        end: 12,
        justification: "Numeração pulada por falha".to_owned(),
    };
    arquivix
        .invoices()
        .create_inutilization(&create, Some("inut-1"))
        .await
        .unwrap();
    let (_, body) = sent(&server).await;
    assert_eq!(body["type"], "nfe");
    assert_eq!(body["companyId"], UUID);
    assert_eq!(body["end"], 12);
}

#[tokio::test]
async fn correct_discard_sync_and_external_id() {
    let (server, arquivix) = setup(
        "POST",
        &format!("/v1/invoices/{UUID}/corrections"),
        200,
        json!({ "data": { "id": UUID } }),
    )
    .await;
    arquivix
        .invoices()
        .correct(UUID, "Corrige o endereço do destinatário")
        .await
        .unwrap();
    assert_eq!(
        sent(&server).await.1,
        json!({ "correction": "Corrige o endereço do destinatário" })
    );

    for (verb, p) in [
        ("POST", format!("/v1/invoices/{UUID}/discard")),
        ("POST", format!("/v1/invoices/{UUID}/sync")),
        ("GET", "/v1/invoices/external/pedido-9".to_owned()),
        ("PUT", format!("/v1/invoices/{UUID}")),
    ] {
        let (server, arquivix) = setup(verb, &p, 200, json!({ "data": { "id": UUID } })).await;
        let inv = arquivix.invoices();
        let doc = match verb {
            "PUT" => inv.resubmit(UUID, &json!({ "type": "nfe" })).await,
            _ if p.ends_with("discard") => inv.discard(UUID).await,
            _ if p.ends_with("sync") => inv.sync(UUID).await,
            _ => inv.get_by_external_id("pedido-9").await,
        }
        .unwrap();
        assert_eq!(doc["id"], UUID);
        sent(&server).await;
    }
}

#[tokio::test]
async fn downloads_with_layout_and_event_xml() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/invoices/{UUID}/pdf")))
        .respond_with(ResponseTemplate::new(200).set_body_raw(b"%PDF".to_vec(), "application/pdf"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/invoices/{UUID}/events/ev1/xml")))
        .respond_with(ResponseTemplate::new(200).set_body_raw(b"<x/>".to_vec(), "application/xml"))
        .mount(&server)
        .await;
    let arquivix = Arquivix::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap();
    let pdf = arquivix
        .invoices()
        .pdf_with_layout(UUID, PdfLayout::Mm80)
        .await
        .unwrap();
    assert_eq!(pdf.bytes, b"%PDF");
    let xml = arquivix.invoices().event_xml(UUID, "ev1").await.unwrap();
    assert_eq!(xml.bytes, b"<x/>");
    let requests = server.received_requests().await.unwrap();
    assert_eq!(query(&requests[0])["layout"], "80mm");
}

#[tokio::test]
async fn cte_readiness_list_and_events() {
    let (server, arquivix) = setup(
        "GET",
        "/v1/cte/readiness",
        200,
        json!({ "data": { "status": "ready", "message": "ok", "credential": "yes",
            "checkedAt": "2026-12-03T00:00:00Z" } }),
    )
    .await;
    let r = arquivix.cte().readiness(UUID).await.unwrap();
    assert_eq!(r.status, "ready");
    assert_eq!(query(&sent(&server).await.0)["companyId"], UUID);

    let (server, arquivix) = setup("GET", "/v1/cte", 200, page(json!([{ "id": UUID }]))).await;
    let params = CteListParams {
        company_id: Some(UUID.to_owned()),
        ..Default::default()
    };
    let p = arquivix.cte().list(&params).await.unwrap();
    assert_eq!(p.data.len(), 1);
    sent(&server).await;

    let (_s, arquivix) = setup(
        "GET",
        &format!("/v1/cte/{UUID}/events"),
        200,
        json!({ "data": [{ "id": "ev1" }, { "id": "ev2" }] }),
    )
    .await;
    assert_eq!(arquivix.cte().list_events(UUID).await.unwrap().len(), 2);
}

#[tokio::test]
async fn cte_cancel_and_correct_bodies() {
    let (server, arquivix) = setup(
        "POST",
        &format!("/v1/cte/{UUID}/cancel"),
        200,
        json!({ "data": { "id": UUID } }),
    )
    .await;
    arquivix
        .cte()
        .cancel(UUID, "Frete cancelado pelo tomador")
        .await
        .unwrap();
    assert_eq!(
        sent(&server).await.1,
        json!({ "justification": "Frete cancelado pelo tomador" })
    );

    let (server, arquivix) = setup(
        "POST",
        &format!("/v1/cte/{UUID}/correction"),
        200,
        json!({ "data": { "id": UUID } }),
    )
    .await;
    let item = json!({ "group": "ide", "field": "natOp", "value": "Transporte" });
    arquivix
        .cte()
        .correct(UUID, std::slice::from_ref(&item))
        .await
        .unwrap();
    assert_eq!(sent(&server).await.1, json!({ "corrections": [item] }));
}

#[tokio::test]
async fn integration_operations_pending_ignore_and_resolve() {
    let (server, arquivix) = setup(
        "POST",
        &format!("/v1/integrations/operations/{UUID}/ignore"),
        200,
        json!({ "data": { "id": UUID } }),
    )
    .await;
    let _ = arquivix
        .integration_operations()
        .ignore(UUID, "venda de teste")
        .await;
    assert_eq!(sent(&server).await.1, json!({ "reason": "venda de teste" }));

    let (server, arquivix) = setup(
        "POST",
        &format!("/v1/integrations/operations/{UUID}/resolve"),
        200,
        json!({ "data": { "id": UUID } }),
    )
    .await;
    let params = IntegrationOperationResolveParams {
        send_email: Some(true),
        ..Default::default()
    };
    arquivix
        .integration_operations()
        .resolve(UUID, &params)
        .await
        .unwrap();
    assert_eq!(sent(&server).await.1, json!({ "sendEmail": true }));

    let (server, arquivix) = setup(
        "GET",
        "/v1/integrations/operations",
        200,
        json!({ "data": [] }),
    )
    .await;
    let params = IntegrationOperationListParams {
        environment: Some(Environment::Test),
        limit: Some(5),
    };
    let list = arquivix
        .integration_operations()
        .list_pending(&params)
        .await
        .unwrap();
    assert!(list.is_empty());
    let q = query(&sent(&server).await.0);
    assert_eq!(q["environment"], "test");
    assert_eq!(q["limit"], "5");
}

#[tokio::test]
async fn new_list_filters_reach_the_query() {
    let (server, arquivix) = setup("GET", "/v1/invoices", 200, page(json!([]))).await;
    let params = InvoiceListParams {
        r#type: Some("nfe".to_owned()),
        origin: Some("api".to_owned()),
        ..Default::default()
    };
    arquivix.invoices().list(&params).await.unwrap();
    let q = query(&sent(&server).await.0);
    assert_eq!(q["type"], "nfe");
    assert_eq!(q["origin"], "api");

    let (server, arquivix) = setup("GET", "/v1/webhooks/deliveries", 200, page(json!([]))).await;
    let params = WebhookDeliveryListParams {
        invoice_id: Some(UUID.to_owned()),
        event_type: Some("nfe.document.authorized".to_owned()),
        status: Some("failed".to_owned()),
        ..Default::default()
    };
    arquivix.webhooks().deliveries().list(params).await.unwrap();
    let q = query(&sent(&server).await.0);
    assert_eq!(q["invoice_id"], UUID);
    assert_eq!(q["event_type"], "nfe.document.authorized");
    assert_eq!(q["status"], "failed");

    let (server, arquivix) = setup(
        "GET",
        &format!("/v1/companies/{UUID}/service-favorites"),
        200,
        json!({ "data": [] }),
    )
    .await;
    arquivix
        .service_favorites()
        .list_kind(UUID, "product")
        .await
        .unwrap();
    assert_eq!(query(&sent(&server).await.0)["kind"], "product");
}

#[tokio::test]
async fn service_code_suggest_preview() {
    let (server, arquivix) = setup(
        "GET",
        "/v1/service-codes/suggest",
        200,
        json!({ "data": {
            "candidatos": [{ "cTribNac": "010701", "item_lc116": "1.07",
                "descricao": "Suporte técnico", "motivo": "texto", "confianca": "alta" }],
            "aviso_mei": null
        } }),
    )
    .await;
    let s = arquivix
        .service_codes()
        .suggest("criação de sites", Some(UUID))
        .await
        .unwrap();
    assert_eq!(s.candidatos[0].c_trib_nac, "010701");
    let q = query(&sent(&server).await.0);
    assert_eq!(q["q"], "criação de sites");
    assert_eq!(q["company_id"], UUID);
}
