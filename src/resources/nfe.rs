//! Operations of contract 0.4.0 on existing resources: NF-e/NFC-e on
//! invoices (homologação only for now), revenue summary and NF-e settings on
//! companies, DPS numbering check, procurador certificate, pending sales of
//! integrations, and the new list filters.

use serde_json::json;

use crate::error::ArquivixError;
use crate::resources::companies::encode;
use crate::resources::{
    Certificates, Companies, DpsSequenceResource, IntegrationOperations, Invoices, Schedules,
    ServiceFavorites,
};
use crate::transport::{push_query, DownloadedFile, Paginator, RequestSpec, Unwrap};
use crate::types::common::Paginated;
use crate::types::fiscal::{DpsSequence, DpsSequenceSetParams};
use crate::types::integration::IntegrationOperation;
use crate::types::nfe::{
    Document, DpsNumberingCheck, IntegrationOperationListParams, IntegrationOperationResolveParams,
    NfeInutilizationCreateParams, NfeInutilizationListParams, NfeLastNumber, NfeNumberGap,
    NfeNumberingParams, NfeType, PdfLayout, ProcuradorCertificate, RevenueOrigin, RevenueSummary,
};
use crate::types::schedule::ScheduleRun;
use crate::types::service_favorite::ServiceFavorite;

impl<'c> Companies<'c> {
    /// Revenue of the year and how close it is to the regime limit
    /// (`GET /companies/:id/revenue-summary`). Without `year`, the current one.
    pub async fn revenue_summary(
        &self,
        id: &str,
        year: Option<i32>,
    ) -> Result<RevenueSummary, ArquivixError> {
        let mut query = Vec::new();
        push_query(&mut query, "year", year.map(|y| y.to_string()));
        let spec =
            RequestSpec::get(&format!("/companies/{}/revenue-summary", encode(id))).query(query);
        self.transport.request_json(&spec).await
    }

    /// Revenue summary of one origin (`GET /companies/:id/revenue-summary`):
    /// `origem` filters `faturado_ano`, `por_mes` and the tops; the limit
    /// fields always add both origins.
    pub async fn revenue_summary_by_origin(
        &self,
        id: &str,
        year: Option<i32>,
        origem: Option<RevenueOrigin>,
    ) -> Result<RevenueSummary, ArquivixError> {
        let mut query = Vec::new();
        push_query(&mut query, "year", year.map(|y| y.to_string()));
        push_query(&mut query, "origem", origem.map(|o| o.as_str().to_owned()));
        let spec =
            RequestSpec::get(&format!("/companies/{}/revenue-summary", encode(id))).query(query);
        self.transport.request_json(&spec).await
    }

    /// NF-e/NFC-e settings of a company (`GET /companies/:id/nfe-settings`).
    /// `check = Some("sefaz")` also asks the SEFAZ about the state registration.
    pub async fn get_nfe_settings(
        &self,
        id: &str,
        check: Option<&str>,
    ) -> Result<Document, ArquivixError> {
        let mut query = Vec::new();
        push_query(&mut query, "check", check.map(str::to_owned));
        let spec =
            RequestSpec::get(&format!("/companies/{}/nfe-settings", encode(id))).query(query);
        self.transport.request_json(&spec).await
    }

    /// Change the NF-e/NFC-e settings (`PUT /companies/:id/nfe-settings`).
    pub async fn update_nfe_settings(
        &self,
        id: &str,
        params: &Document,
    ) -> Result<Document, ArquivixError> {
        let spec =
            RequestSpec::put(&format!("/companies/{}/nfe-settings", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }
}

impl<'c> DpsSequenceResource<'c> {
    /// Ask the government whether the next DPS numbers were already used
    /// (`POST /companies/:id/dps-sequence/check`). Only reads.
    pub async fn check(&self, company_id: &str) -> Result<DpsNumberingCheck, ArquivixError> {
        let spec = RequestSpec::post(&format!(
            "/companies/{}/dps-sequence/check",
            encode(company_id)
        ));
        self.transport.request_json(&spec).await
    }

    /// Mark the numbering as checked, optionally moving it forward first
    /// (`POST /companies/:id/dps-sequence/confirm`).
    pub async fn confirm(
        &self,
        company_id: &str,
        params: &DpsSequenceSetParams,
    ) -> Result<DpsSequence, ArquivixError> {
        let spec = RequestSpec::post(&format!(
            "/companies/{}/dps-sequence/confirm",
            encode(company_id)
        ))
        .json(params)?;
        self.transport.request_json(&spec).await
    }
}

impl<'c> Certificates<'c> {
    /// Whether a procurador certificate can sign for the company
    /// (`GET /companies/:companyId/certificates/procurador`).
    pub async fn procurador(
        &self,
        company_id: &str,
    ) -> Result<ProcuradorCertificate, ArquivixError> {
        let spec = RequestSpec::get(&format!(
            "/companies/{}/certificates/procurador",
            encode(company_id)
        ));
        self.transport.request_json(&spec).await
    }
}

impl<'c> IntegrationOperations<'c> {
    /// Sales that wait for you (`GET /integrations/operations`).
    pub async fn list_pending(
        &self,
        params: &IntegrationOperationListParams,
    ) -> Result<Vec<IntegrationOperation>, ArquivixError> {
        let mut query = Vec::new();
        push_query(
            &mut query,
            "environment",
            params.environment.map(|e| e.as_str().to_owned()),
        );
        push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
        let spec = RequestSpec::get("/integrations/operations").query(query);
        self.transport.request_json(&spec).await
    }

    /// One operation with what it is missing (`GET /integrations/operations/:id`).
    pub async fn get(&self, id: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::get(&format!("/integrations/operations/{}", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Give up on a sale (`POST /integrations/operations/:id/ignore`).
    pub async fn ignore(
        &self,
        id: &str,
        reason: &str,
    ) -> Result<IntegrationOperation, ArquivixError> {
        let spec = RequestSpec::post(&format!("/integrations/operations/{}/ignore", encode(id)))
            .json(&json!({ "reason": reason }))?;
        self.transport.request_json(&spec).await
    }

    /// Complete the data of a sale and issue its invoice
    /// (`POST /integrations/operations/:id/resolve`). Safe to repeat.
    pub async fn resolve(
        &self,
        id: &str,
        params: &IntegrationOperationResolveParams,
    ) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post(&format!("/integrations/operations/{}/resolve", encode(id)))
            .json(params)?;
        self.transport.request_json(&spec).await
    }
}

impl<'c> ServiceFavorites<'c> {
    /// List favorites of one kind, `service` or `product`
    /// (`GET /companies/:company_id/service-favorites?kind=`).
    pub async fn list_kind(
        &self,
        company_id: &str,
        kind: &str,
    ) -> Result<Vec<ServiceFavorite>, ArquivixError> {
        let spec = RequestSpec::get(&format!(
            "/companies/{}/service-favorites",
            encode(company_id)
        ))
        .query(vec![("kind".to_owned(), kind.to_owned())]);
        self.transport.request_json(&spec).await
    }
}

impl<'c> Schedules<'c> {
    /// Runs of a schedule of one document type, `nfse` or `nfe`
    /// (`GET /schedules/:id/runs?type=`).
    pub async fn list_runs_of_type(
        &self,
        id: &str,
        r#type: &str,
        limit: Option<u16>,
        cursor: Option<&str>,
    ) -> Result<Paginated<ScheduleRun>, ArquivixError> {
        let mut query = vec![("type".to_owned(), r#type.to_owned())];
        push_query(&mut query, "limit", limit.map(|l| l.to_string()));
        push_query(&mut query, "cursor", cursor.map(str::to_owned));
        self.transport
            .list_page(
                &format!("/schedules/{}/runs", encode(id)),
                &query,
                Unwrap::None,
            )
            .await
    }
}

fn numbering_query(params: &NfeNumberingParams) -> Vec<(String, String)> {
    let mut query = vec![("type".to_owned(), params.r#type.as_str().to_owned())];
    push_query(&mut query, "companyId", params.company_id.clone());
    query
}

fn inutilization_query(params: &NfeInutilizationListParams) -> Vec<(String, String)> {
    let mut query = vec![("type".to_owned(), params.r#type.as_str().to_owned())];
    push_query(&mut query, "companyId", params.company_id.clone());
    push_query(&mut query, "status", params.status.clone());
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    push_query(&mut query, "cursor", params.cursor.clone());
    query
}

impl<'c> Invoices<'c> {
    /// Issue an NF-e or NFC-e (`POST /invoices` with `type`). Homologação only
    /// for now: a live key answers `NFE_PRODUCTION_DISABLED`.
    pub async fn create_nfe(
        &self,
        params: &Document,
        idempotency_key: Option<&str>,
    ) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post("/invoices")
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Simulate an NF-e or NFC-e without issuing it (`POST /invoices/validate`).
    pub async fn validate(
        &self,
        params: &Document,
        include_xml: bool,
    ) -> Result<Document, ArquivixError> {
        let mut query = Vec::new();
        if include_xml {
            query.push(("includeXml".to_owned(), "true".to_owned()));
        }
        let spec = RequestSpec::post("/invoices/validate")
            .query(query)
            .json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Find a document by your own id (`GET /invoices/external/:externalId`).
    pub async fn get_by_external_id(&self, external_id: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::get(&format!("/invoices/external/{}", encode(external_id)));
        self.transport.request_json(&spec).await
    }

    /// Send the corrected body of a rejected NF-e or NFC-e (`PUT /invoices/:id`).
    pub async fn resubmit(&self, id: &str, params: &Document) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::put(&format!("/invoices/{}", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Correction letter of an NF-e (`POST /invoices/:id/corrections`).
    pub async fn correct(&self, id: &str, correction: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/corrections", encode(id)))
            .json(&json!({ "correction": correction }))?;
        self.transport.request_json(&spec).await
    }

    /// Give up on a rejected NF-e or NFC-e (`POST /invoices/:id/discard`).
    pub async fn discard(&self, id: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/discard", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Ask the SEFAZ for the final answer (`POST /invoices/:id/sync`).
    pub async fn sync(&self, id: &str) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/sync", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// XML of an event (`GET /invoices/:id/events/:eventId/xml`).
    pub async fn event_xml(
        &self,
        id: &str,
        event_id: &str,
    ) -> Result<DownloadedFile, ArquivixError> {
        let spec = RequestSpec::get(&format!(
            "/invoices/{}/events/{}/xml",
            encode(id),
            encode(event_id)
        ));
        self.transport.request_raw(&spec).await
    }

    /// PDF of an NF-e/NFC-e in a layout (`GET /invoices/:id/pdf?layout=`).
    pub async fn pdf_with_layout(
        &self,
        id: &str,
        layout: PdfLayout,
    ) -> Result<DownloadedFile, ArquivixError> {
        let spec = RequestSpec::get(&format!("/invoices/{}/pdf", encode(id)))
            .query(vec![("layout".to_owned(), layout.as_str().to_owned())]);
        self.transport.request_raw(&spec).await
    }

    /// Last number of each series (`GET /invoices/numbering`).
    pub async fn numbering(
        &self,
        params: &NfeNumberingParams,
    ) -> Result<Vec<NfeLastNumber>, ArquivixError> {
        let spec = RequestSpec::get("/invoices/numbering").query(numbering_query(params));
        self.transport.request_json(&spec).await
    }

    /// Unused ranges of each series (`GET /invoices/number-gaps`).
    pub async fn number_gaps(
        &self,
        params: &NfeNumberingParams,
    ) -> Result<Vec<NfeNumberGap>, ArquivixError> {
        let spec = RequestSpec::get("/invoices/number-gaps").query(numbering_query(params));
        self.transport.request_json(&spec).await
    }

    /// Inutilize a range of numbers (`POST /invoices/inutilizations`).
    pub async fn create_inutilization(
        &self,
        params: &NfeInutilizationCreateParams,
        idempotency_key: Option<&str>,
    ) -> Result<Document, ArquivixError> {
        let spec = RequestSpec::post("/invoices/inutilizations")
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// List inutilizations (`GET /invoices/inutilizations`).
    pub async fn list_inutilizations(
        &self,
        params: &NfeInutilizationListParams,
    ) -> Result<Paginated<Document>, ArquivixError> {
        self.transport
            .list_page(
                "/invoices/inutilizations",
                &inutilization_query(params),
                Unwrap::None,
            )
            .await
    }

    /// Iterate every inutilization across pages.
    pub fn iterate_inutilizations(
        &self,
        params: &NfeInutilizationListParams,
    ) -> Paginator<'c, Document> {
        Paginator::new(
            self.transport,
            "/invoices/inutilizations",
            inutilization_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// XML of an inutilization (`GET /invoices/inutilizations/:id/xml?type=`).
    pub async fn inutilization_xml(
        &self,
        id: &str,
        r#type: NfeType,
    ) -> Result<DownloadedFile, ArquivixError> {
        let spec = RequestSpec::get(&format!("/invoices/inutilizations/{}/xml", encode(id)))
            .query(vec![("type".to_owned(), r#type.as_str().to_owned())]);
        self.transport.request_raw(&spec).await
    }
}
