//! NFS-e Arquivix Notas did not issue, imported read only from the national
//! portal: those the company issued elsewhere and those it received as taker.
//! They never use credits and cannot be cancelled or replaced here (`409
//! ERROR_EXTERNAL_INVOICE_READ_ONLY`).

use serde::{Deserialize, Serialize};

/// Side of the company in an external NFS-e.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExternalInvoiceDirection {
    /// The company is the provider (issued outside Arquivix Notas).
    Issued,
    /// The company is the taker.
    Received,
}

impl ExternalInvoiceDirection {
    /// The exact string the API expects on the wire.
    pub fn as_str(&self) -> &'static str {
        match self {
            ExternalInvoiceDirection::Issued => "issued",
            ExternalInvoiceDirection::Received => "received",
        }
    }
}

/// An NFS-e imported read only from the national portal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalInvoice {
    /// Id.
    pub id: String,
    /// Always `nfse`.
    #[serde(rename = "type")]
    pub invoice_type: String,
    /// Always `external`.
    pub source: String,
    /// Always `true`.
    pub read_only: bool,
    /// For a received note: kept here, but it does not count in the revenue nor
    /// in the MEI limit.
    #[serde(default)]
    pub notice: Option<String>,
    /// Company id.
    pub company_id: String,
    /// `test` or `live`.
    pub environment: String,
    /// `issued` or `received`.
    pub direction: ExternalInvoiceDirection,
    /// `authorized` or `cancelled`.
    pub status: String,
    /// Access key of the NFS-e.
    pub access_key: String,
    /// NFS-e number.
    pub nfse_number: String,
    /// Processed at the portal (`dhProc`, RFC 3339).
    pub issued_at: String,
    /// Competence date (`YYYY-MM-DD`).
    pub competence_date: String,
    /// Service amount (`vServ`), in reais.
    pub amount: f64,
    /// CPF/CNPJ of the provider.
    #[serde(default)]
    pub provider_tax_id: Option<String>,
    /// Name of the provider.
    #[serde(default)]
    pub provider_name: Option<String>,
    /// CPF/CNPJ of the taker.
    #[serde(default)]
    pub taker_tax_id: Option<String>,
    /// Name of the taker.
    #[serde(default)]
    pub taker_name: Option<String>,
    /// National taxation code (`cTribNac`).
    #[serde(default)]
    pub service_code: Option<String>,
    /// Service description.
    #[serde(default)]
    pub service_description: Option<String>,
    /// When it was cancelled (RFC 3339).
    #[serde(default)]
    pub cancelled_at: Option<String>,
    /// When Arquivix Notas imported it (RFC 3339).
    pub imported_at: String,
}

/// Filters of `external_invoices().list`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExternalInvoiceListParams {
    /// Only the notes of this company.
    pub company_id: Option<String>,
    /// `issued` or `received`.
    pub direction: Option<ExternalInvoiceDirection>,
    /// Competence year.
    pub year: Option<i32>,
    /// Page size (1 to 1000, default 50).
    pub limit: Option<u32>,
    /// Cursor from the previous page.
    pub cursor: Option<String>,
}
