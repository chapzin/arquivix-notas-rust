//! NFS-e imported read only from the national portal (`/external-invoices`).

use crate::error::ArquivixError;
use crate::resources::companies::encode;
use crate::transport::{push_query, Paginator, RequestSpec, Unwrap};
use crate::types::common::Paginated;
use crate::types::external_invoice::{ExternalInvoice, ExternalInvoiceListParams};

/// [`Arquivix::external_invoices()`](crate::Arquivix::external_invoices).
pub struct ExternalInvoices<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> ExternalInvoices<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// One page of imported NFS-e, newest first (`GET /external-invoices`).
    pub async fn list(
        &self,
        params: &ExternalInvoiceListParams,
    ) -> Result<Paginated<ExternalInvoice>, ArquivixError> {
        self.transport
            .list_page("/external-invoices", &list_query(params), Unwrap::None)
            .await
    }

    /// Stream every imported NFS-e across pages (`GET /external-invoices`).
    pub fn iterate(&self, params: &ExternalInvoiceListParams) -> Paginator<'c, ExternalInvoice> {
        Paginator::new(
            self.transport,
            "/external-invoices",
            list_query(params),
            Unwrap::None,
            params.cursor.clone(),
        )
    }

    /// One imported NFS-e (`GET /external-invoices/:id`).
    pub async fn get(&self, id: &str) -> Result<ExternalInvoice, ArquivixError> {
        let spec = RequestSpec::get(&format!("/external-invoices/{}", encode(id)));
        self.transport.request_json(&spec).await
    }
}

fn list_query(params: &ExternalInvoiceListParams) -> Vec<(String, String)> {
    let mut query = Vec::new();
    push_query(&mut query, "company_id", params.company_id.clone());
    push_query(
        &mut query,
        "direction",
        params.direction.map(|d| d.as_str().to_owned()),
    );
    push_query(&mut query, "year", params.year.map(|y| y.to_string()));
    push_query(&mut query, "limit", params.limit.map(|l| l.to_string()));
    push_query(&mut query, "cursor", params.cursor.clone());
    query
}
