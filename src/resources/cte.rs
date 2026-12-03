//! CT-e (road freight, model 57): 13 ops, plus the service code suggestion
//! (preview). CT-e works in homologação (test) only for now.

use serde_json::json;

use crate::error::ArquivixError;
use crate::resources::companies::encode;
use crate::transport::{push_query, DownloadedFile, Paginator, RequestSpec, Unwrap};
use crate::types::common::Paginated;
use crate::types::nfe::{CteListParams, CteReadiness, Document, ServiceCodeSuggestion};

/// CT-e resource, obtained via [`Arquivix::cte()`](crate::Arquivix::cte).
pub struct Cte<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

fn cte_path(id: &str) -> String {
    format!("/cte/{}", encode(id))
}

fn list_query(params: &CteListParams) -> Vec<(String, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "companyId", params.company_id.clone());
    push_query(&mut query, "status", params.status.clone());
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    push_query(&mut query, "cursor", params.cursor.clone());
    query
}

impl<'c> Cte<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Whether the carrier is credentialed for CT-e at the SVRS
    /// (`GET /cte/readiness?companyId=`).
    pub async fn readiness(&self, company_id: &str) -> Result<CteReadiness, ArquivixError> {
        let spec = RequestSpec::get("/cte/readiness")
            .query(vec![("companyId".to_owned(), company_id.to_owned())]);
        self.transport.request_json(&spec).await
    }

    /// Issue a CT-e (`POST /cte`) with the `CteRequest` body of the contract.
    pub async fn create(
        &self,
        params: &Document,
        idempotency_key: Option<&str>,
    ) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post("/cte")
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// List CT-e (`GET /cte`).
    pub async fn list(&self, params: &CteListParams) -> Result<Paginated<Document>, ArquivixError> {
        self.transport
            .list_page("/cte", &list_query(params), Unwrap::None)
            .await
    }

    /// Iterate every CT-e across pages.
    pub fn iterate(&self, params: &CteListParams) -> Paginator<'c, Document> {
        Paginator::new(
            self.transport,
            "/cte",
            list_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// Get a CT-e (`GET /cte/:id`).
    pub async fn get(&self, id: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::get(&cte_path(id));
        self.transport.request_json(&spec).await
    }

    /// Send the corrected body of a rejected CT-e (`PUT /cte/:id`).
    pub async fn resubmit(&self, id: &str, params: &Document) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::put(&cte_path(id)).json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Cancel an authorized CT-e; justification of 15 to 255 characters
    /// (`POST /cte/:id/cancel`).
    pub async fn cancel(&self, id: &str, justification: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post(&format!("{}/cancel", cte_path(id)))
            .json(&json!({ "justification": justification }))?;
        self.transport.request_json(&spec).await
    }

    /// Correction letter: 1 to 20 `CteCorrection` items
    /// (`{ group, field, value, item? }`) (`POST /cte/:id/correction`).
    pub async fn correct(
        &self,
        id: &str,
        corrections: &[Document],
    ) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post(&format!("{}/correction", cte_path(id)))
            .json(&json!({ "corrections": corrections }))?;
        self.transport.request_json(&spec).await
    }

    /// Give up on a rejected CT-e (`POST /cte/:id/discard`).
    pub async fn discard(&self, id: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post(&format!("{}/discard", cte_path(id)));
        self.transport.request_json(&spec).await
    }

    /// Ask the SEFAZ for the final answer (`POST /cte/:id/sync`).
    pub async fn sync(&self, id: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post(&format!("{}/sync", cte_path(id)));
        self.transport.request_json(&spec).await
    }

    /// Events of a CT-e (`GET /cte/:id/events`).
    pub async fn list_events(&self, id: &str) -> Result<Vec<Document>, ArquivixError> {
        let spec = RequestSpec::get(&format!("{}/events", cte_path(id)));
        self.transport.request_json(&spec).await
    }

    /// XML of an event (`GET /cte/:id/events/:eventId/xml`).
    pub async fn event_xml(
        &self,
        id: &str,
        event_id: &str,
    ) -> Result<DownloadedFile, ArquivixError> {
        let spec = RequestSpec::get(&format!("{}/events/{}/xml", cte_path(id), encode(event_id)));
        self.transport.request_raw(&spec).await
    }

    /// DACTE in PDF (`GET /cte/:id/pdf`).
    pub async fn pdf(&self, id: &str) -> Result<DownloadedFile, ArquivixError> {
        let spec = RequestSpec::get(&format!("{}/pdf", cte_path(id)));
        self.transport.request_raw(&spec).await
    }

    /// Authorized XML (`GET /cte/:id/xml`).
    pub async fn xml(&self, id: &str) -> Result<DownloadedFile, ArquivixError> {
        let spec = RequestSpec::get(&format!("{}/xml", cte_path(id)));
        self.transport.request_raw(&spec).await
    }
}

/// Service code suggestion, obtained via
/// [`Arquivix::service_codes()`](crate::Arquivix::service_codes).
///
/// Preview: `GET /service-codes/suggest` is not in the published contract
/// yet; until it is, the API may answer `404`.
pub struct ServiceCodes<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> ServiceCodes<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Suggest national service codes for a description
    /// (`GET /service-codes/suggest?q=&company_id=`).
    pub async fn suggest(
        &self,
        q: &str,
        company_id: Option<&str>,
    ) -> Result<ServiceCodeSuggestion, ArquivixError> {
        let mut query = vec![("q".to_owned(), q.to_owned())];
        push_query(&mut query, "company_id", company_id.map(str::to_owned));
        let spec = RequestSpec::get("/service-codes/suggest").query(query);
        self.transport.request_json(&spec).await
    }
}
