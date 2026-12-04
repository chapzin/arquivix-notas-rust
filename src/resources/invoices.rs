//! Invoices resource.

use serde_json::json;

use crate::error::ArquivixError;
use crate::resources::companies::encode;
use crate::transport::{push_query, DownloadedFile, Paginator, RequestSpec, Unwrap};
use crate::types::common::Paginated;
use crate::types::invoice::{
    DownloadFormat, Invoice, InvoiceBatchItem, InvoiceBatchSummary, InvoiceCalculation,
    InvoiceCancelParams, InvoiceCreateParams, InvoiceCreated, InvoiceDownloadUrl,
    InvoiceEmailResult, InvoiceEvent, InvoiceListParams, InvoiceOverview, InvoiceReviewParams,
    InvoiceReviewResult, InvoiceSubstituteParams, OverviewParams, OverviewPeriod,
};

/// Invoices resource, obtained via [`Arquivix::invoices()`](crate::Arquivix::invoices).
pub struct Invoices<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> Invoices<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Issue an invoice, or schedule one (`POST /invoices`).
    ///
    /// Answers `202`. With `options.type` `IMMEDIATE` (the default) the answer is
    /// the invoice, `queued`; with `SCHEDULE` or `RECURRING` it is the
    /// [schedule](crate::Schedule) that will issue it (see
    /// [`InvoiceCreated`]). Follow the runs with
    /// [`Schedules::list_runs`](crate::Schedules::list_runs).
    ///
    /// `idempotency_key` is sent as the `Idempotency-Key` header when provided;
    /// retries with the same key never duplicate an invoice.
    pub async fn create(
        &self,
        params: &InvoiceCreateParams,
        idempotency_key: Option<&str>,
    ) -> Result<InvoiceCreated, ArquivixError> {
        let spec = RequestSpec::post("/invoices")
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Replace an authorized invoice with a corrected one
    /// (`POST /invoices/:id/substitute`). Answers `202` with the new invoice.
    ///
    /// Only the reason, `service.description`, `purchase_order` and `notes` can
    /// change. `idempotency_key` is sent as the `Idempotency-Key` header.
    pub async fn substitute(
        &self,
        id: &str,
        params: &InvoiceSubstituteParams,
        idempotency_key: Option<&str>,
    ) -> Result<Invoice, ArquivixError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/substitute", encode(id)))
            .json(params)?
            .idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Invoice overview of the tenant and environment (`GET /invoices/overview`).
    pub async fn overview(
        &self,
        period: Option<OverviewPeriod>,
    ) -> Result<InvoiceOverview, ArquivixError> {
        let mut query = Vec::new();
        push_query(&mut query, "period", period.map(|p| p.as_str().to_owned()));
        let spec = RequestSpec::get("/invoices/overview").query(query);
        self.transport.request_json(&spec).await
    }

    /// Invoice overview with every filter (`GET /invoices/overview`):
    /// `source` also counts the NFS-e imported from the national portal.
    pub async fn overview_with(
        &self,
        params: &OverviewParams,
    ) -> Result<InvoiceOverview, ArquivixError> {
        let mut query = Vec::new();
        push_query(
            &mut query,
            "period",
            params.period.map(|p| p.as_str().to_owned()),
        );
        push_query(
            &mut query,
            "source",
            params.source.map(|s| s.as_str().to_owned()),
        );
        let spec = RequestSpec::get("/invoices/overview").query(query);
        self.transport.request_json(&spec).await
    }

    /// Resolve up to 100 invoices in `manual_review`: retry or discard
    /// (`POST /invoices/review`).
    pub async fn review(
        &self,
        params: &InvoiceReviewParams,
    ) -> Result<InvoiceReviewResult, ArquivixError> {
        let spec = RequestSpec::post("/invoices/review").json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Issue 1 to 50 invoices in one call (`POST /invoices/batches`), for one
    /// company or several.
    ///
    /// Items are checked one by one: valid ones are saved together, invalid ones
    /// come back `rejected` and are not saved. Match `results[].index` to the
    /// item you sent, fix only the rejected ones and send them again. Send an
    /// `idempotency_key` per item; the `Idempotency-Key` header is not used by
    /// this route.
    pub async fn create_batch(
        &self,
        invoices: &[InvoiceBatchItem],
    ) -> Result<InvoiceBatchSummary, ArquivixError> {
        let spec = RequestSpec::post("/invoices/batches").json(&json!({ "invoices": invoices }))?;
        self.transport.request_json(&spec).await
    }

    /// Estimate the taxes of an invoice without issuing, storing or charging
    /// anything (`POST /invoices/calculate`).
    ///
    /// A fiscal gap is not an error: the result has `status == "blocked"`.
    pub async fn calculate(
        &self,
        params: &InvoiceCreateParams,
    ) -> Result<InvoiceCalculation, ArquivixError> {
        // The answer is `{ data: InvoiceCalculation }`; the transport unwraps it.
        let spec = RequestSpec::post("/invoices/calculate").json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Fetch one invoice (`GET /invoices/:id`).
    pub async fn get(&self, id: &str) -> Result<Invoice, ArquivixError> {
        let spec = RequestSpec::get(&format!("/invoices/{}", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// List invoices (`GET /invoices`).
    pub async fn list(
        &self,
        params: &InvoiceListParams,
    ) -> Result<Paginated<Invoice>, ArquivixError> {
        self.transport
            .list_page("/invoices", &list_query(params), Unwrap::None)
            .await
    }

    /// Stream every invoice across pages (`GET /invoices`).
    ///
    /// The first page failure surfaces as the first `Err` from the stream.
    pub fn iterate(&self, params: &InvoiceListParams) -> Paginator<'c, Invoice> {
        Paginator::new(
            self.transport,
            "/invoices",
            list_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// List status events of an invoice (`GET /invoices/:id/events`).
    pub async fn events(
        &self,
        id: &str,
        limit: Option<u16>,
        cursor: Option<&str>,
    ) -> Result<Paginated<InvoiceEvent>, ArquivixError> {
        let mut query = Vec::new();
        push_query(&mut query, "limit", limit.map(|l| l.to_string()));
        push_query(&mut query, "cursor", cursor.map(str::to_owned));
        self.transport
            .list_page(
                &format!("/invoices/{}/events", encode(id)),
                &query,
                Unwrap::None,
            )
            .await
    }

    /// Download the invoice PDF (`GET /invoices/:id/pdf`).
    pub async fn pdf(&self, id: &str) -> Result<DownloadedFile, ArquivixError> {
        let spec = RequestSpec::get(&format!("/invoices/{}/pdf", encode(id)));
        self.transport.request_raw(&spec).await
    }

    /// Download the invoice XML (`GET /invoices/:id/xml`).
    pub async fn xml(&self, id: &str) -> Result<DownloadedFile, ArquivixError> {
        let spec = RequestSpec::get(&format!("/invoices/{}/xml", encode(id)));
        self.transport.request_raw(&spec).await
    }

    /// Get a pre-signed download URL (`POST /invoices/:id/download-url`).
    pub async fn download_url(
        &self,
        id: &str,
        format: DownloadFormat,
    ) -> Result<InvoiceDownloadUrl, ArquivixError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/download-url", encode(id)))
            .json(&json!({ "format": format.as_str() }))?;
        self.transport.request_json(&spec).await
    }

    /// Request the invoice e-mail (`POST /invoices/:id/email`). Answers `202`.
    ///
    /// Sends to the customer's e-mail, or to `email` when given.
    pub async fn send_email(
        &self,
        id: &str,
        email: Option<&str>,
        idempotency_key: Option<&str>,
    ) -> Result<InvoiceEmailResult, ArquivixError> {
        let mut spec = RequestSpec::post(&format!("/invoices/{}/email", encode(id)));
        if let Some(email) = email {
            spec = spec.json(&json!({ "email": email }))?;
        }
        let spec = spec.idempotency_key(idempotency_key.map(str::to_owned));
        self.transport.request_json(&spec).await
    }

    /// Cancel an invoice (`POST /invoices/:id/cancel`) and return it in its
    /// new state.
    ///
    /// * A `queued` invoice is cancelled right away: `status` is
    ///   [`InvoiceStatus::Cancelled`](crate::InvoiceStatus::Cancelled).
    /// * An `authorized` invoice moves to
    ///   [`InvoiceStatus::Cancelling`](crate::InvoiceStatus::Cancelling) while
    ///   the Sefin processes the cancellation event.
    /// * A `processing` invoice stays `processing` with
    ///   `cancellation_requested_at` set; it is cancelled once authorized.
    ///
    /// Follow the outcome with [`get`](Self::get) (or the
    /// `nfse.invoice.cancelled` / `nfse.invoice.cancellation_rejected`
    /// webhooks): `Cancelled` means done; back to `Authorized` with
    /// `last_error_code`/`last_error_message` set means the Sefin rejected it.
    /// Repeating the request returns the current state.
    ///
    /// Invoices in `retry_pending`, `reconciliation_required` or
    /// `manual_review` fail with [`ArquivixError::Api`] status 409, code
    /// `ERROR_INVOICE_NOT_CANCELLABLE`; an invalid description fails with 422.
    ///
    /// ```no_run
    /// # async fn run(arquivix: arquivix_notas::Arquivix) -> Result<(), arquivix_notas::ArquivixError> {
    /// use arquivix_notas::{InvoiceCancelParams, InvoiceCancellationReason, InvoiceStatus};
    ///
    /// let params = InvoiceCancelParams::new(InvoiceCancellationReason::IssueError)
    ///     .description("Issued with the wrong amount");
    /// arquivix.invoices().cancel("inv_123", &params).await?;
    ///
    /// let invoice = arquivix.invoices().get("inv_123").await?;
    /// if invoice.status == InvoiceStatus::Cancelled {
    ///     println!("cancelled at {:?}", invoice.cancelled_at);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn cancel(
        &self,
        id: &str,
        params: &InvoiceCancelParams,
    ) -> Result<Invoice, ArquivixError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/cancel", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }
}

fn list_query(params: &InvoiceListParams) -> Vec<(String, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "companyId", params.company_id.clone());
    push_query(
        &mut query,
        "status",
        params.status.map(|s| s.as_str().to_owned()),
    );
    push_query(&mut query, "from", params.from.clone());
    push_query(&mut query, "to", params.to.clone());
    push_query(&mut query, "externalId", params.external_id.clone());
    push_query(&mut query, "customerTaxId", params.customer_tax_id.clone());
    push_query(&mut query, "type", params.r#type.clone());
    push_query(&mut query, "origin", params.origin.clone());
    push_query(&mut query, "payment", params.payment.clone());
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    push_query(&mut query, "cursor", params.cursor.clone());
    query
}
