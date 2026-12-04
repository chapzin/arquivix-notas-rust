//! Types of contract 0.4.0: revenue summary, DPS numbering check, NF-e/NFC-e
//! numbering, CT-e readiness and the service code suggestion (preview).
//!
//! The NF-e, NFC-e and CT-e documents and their request bodies are large and
//! still moving; they travel as [`Document`] (a JSON value) shaped like the
//! schemas of `spec/openapi.json`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::types::common::Environment;

/// An NF-e, NFC-e or CT-e document, or a request body for one, as JSON.
pub type Document = Value;

wire_enum! {
    /// NF-e (model 55) or NFC-e (model 65). Homologação (test) only for now.
    NfeType {
        /// NF-e, model 55.
        Nfe => "nfe",
        /// NFC-e, model 65.
        Nfce => "nfce",
    }
}

wire_enum! {
    /// Layout of an NF-e/NFC-e PDF.
    PdfLayout {
        /// 80 mm thermal paper (NFC-e).
        Mm80 => "80mm",
        /// A4 sheet.
        A4 => "a4",
    }
}

/// Revenue of a company in a year and how close it is to the regime limit
/// (`snake_case` on the wire).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevenueSummary {
    /// Company id.
    pub company_id: String,
    /// Year summed.
    pub year: i32,
    /// Tax regime of the company, when known.
    #[serde(default)]
    pub regime: Option<String>,
    /// Origin asked: `todas`, `arquivix` or `externa` (absent before 0.6.0).
    #[serde(default)]
    pub origem: Option<String>,
    /// Authorized NFS-e of the year by competence date, of the origin asked, in reais.
    pub faturado_ano: f64,
    /// Year total of each origin, whatever `origem` is (absent before 0.6.0).
    #[serde(default)]
    pub faturado_por_origem: Option<RevenueByOrigin>,
    /// `producao`: the limit fields count only production notes (in the test environment they
    /// come from the production company with the same CNPJ).
    #[serde(default)]
    pub limite_base: Option<String>,
    /// The twelve months, January first, in reais.
    pub por_mes: Vec<f64>,
    /// Limit of the regime for the year, in reais; `None` without a limit.
    #[serde(default)]
    pub limite_vigente: Option<f64>,
    /// The rule used, in Portuguese.
    pub limite_regra: String,
    /// Share of the limit already used, in percent.
    #[serde(default)]
    pub percentual_usado: Option<f64>,
    /// Projection for the whole year, in reais.
    #[serde(default)]
    pub projecao_ano: Option<f64>,
    /// `ok`, `atencao` (from 80% of the limit) or `passou`; `None` without a limit.
    #[serde(default)]
    pub faixa: Option<String>,
    /// `ate_20` or `acima_20` when a MEI went above its limit (LC 123/2006,
    /// art. 18-A, §7º); `None` otherwise and outside the MEI.
    #[serde(default)]
    pub excesso: Option<String>,
    /// What the excess means for the MEI, in Portuguese, with the provision;
    /// `None` without an excess.
    #[serde(default)]
    pub excesso_efeito: Option<String>,
    /// MEI only: the previous year went above its own limit, so the company
    /// may no longer be MEI this year, in Portuguese; `None` otherwise.
    #[serde(default)]
    pub aviso_ano_anterior: Option<String>,
    /// MEI only: the next DAS-MEI; `None` for any other regime (absent before 0.6.1).
    #[serde(default)]
    pub proximo_das: Option<RevenueNextDas>,
    /// Customers with the largest totals.
    #[serde(default)]
    pub top_clientes: Vec<RevenueTopCustomer>,
    /// Services with the largest totals.
    #[serde(default)]
    pub top_servicos: Vec<RevenueTopService>,
}

/// Origin of the NFS-e counted by a revenue summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RevenueOrigin {
    /// Both origins (default).
    Todas,
    /// NFS-e issued in Arquivix Notas.
    Arquivix,
    /// NFS-e the company issued elsewhere, imported from the national portal.
    Externa,
}

impl RevenueOrigin {
    /// The exact string the API expects on the wire.
    pub fn as_str(&self) -> &'static str {
        match self {
            RevenueOrigin::Todas => "todas",
            RevenueOrigin::Arquivix => "arquivix",
            RevenueOrigin::Externa => "externa",
        }
    }
}

/// Year total of each origin in [`RevenueSummary::faturado_por_origem`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RevenueByOrigin {
    /// NFS-e issued in Arquivix Notas, in reais.
    pub arquivix: f64,
    /// NFS-e imported from the national portal, in reais.
    pub externa: f64,
}

/// The next DAS-MEI in [`RevenueSummary::proximo_das`], seen from today (Brasília time).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevenueNextDas {
    /// Due date, `YYYY-MM-DD`: day 20, or the next business day when the 20th falls on a
    /// Saturday, Sunday or national holiday.
    pub vencimento: String,
    /// The month this DAS pays, `YYYY-MM`.
    pub competencia: String,
    /// Why the due date left the 20th: `sábado`, `domingo` or `feriado nacional`; `None` when
    /// it did not.
    #[serde(default)]
    pub adiado_por: Option<String>,
}

/// A customer in [`RevenueSummary::top_clientes`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevenueTopCustomer {
    /// Customer name.
    pub nome: String,
    /// Total in reais.
    pub total: f64,
}

/// A service in [`RevenueSummary::top_servicos`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevenueTopService {
    /// National service code, when known.
    #[serde(default)]
    pub codigo: Option<String>,
    /// Service description.
    pub descricao: String,
    /// Total in reais.
    pub total: f64,
}

/// Which DPS numbers the government already has, from `next_number` on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DpsNumberingCheck {
    /// DPS series.
    pub series: String,
    /// The number the next note would take.
    pub next_number: i64,
    /// Numbers, from `next_number` on, the government already has.
    pub used_numbers: Vec<i64>,
    /// First number that is free for sure.
    pub suggested_next: i64,
    /// Every number asked was used, so more may be used after `suggested_next`.
    pub more_may_be_used: bool,
    /// When the check ran.
    #[serde(default)]
    pub checked_at: Option<String>,
}

/// Whether a procurador certificate can sign for the company.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcuradorCertificate {
    /// A procurador certificate is available.
    pub available: bool,
    /// CNPJ of the procurador certificate.
    #[serde(default)]
    pub tax_id: Option<String>,
    /// The company itself is the procurador.
    pub company_proxy: bool,
}

/// The last number taken in an NF-e or NFC-e series.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeLastNumber {
    /// Company id.
    pub company_id: String,
    /// Series.
    pub series: i64,
    /// Last number taken; the next note takes `last_number + 1`.
    pub last_number: i64,
}

/// A range of unused numbers in a series (`end` inclusive).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeNumberGap {
    /// Company id.
    pub company_id: String,
    /// Series.
    pub series: i64,
    /// First unused number.
    pub start: i64,
    /// Last unused number.
    pub end: i64,
}

/// Filters of `invoices().numbering` and `invoices().number_gaps`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NfeNumberingParams {
    /// NF-e or NFC-e.
    pub r#type: NfeType,
    /// Only this company.
    pub company_id: Option<String>,
}

/// Filters of `invoices().list_inutilizations`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NfeInutilizationListParams {
    /// NF-e or NFC-e.
    pub r#type: NfeType,
    /// Only this company.
    pub company_id: Option<String>,
    /// Only inutilizations in this state.
    pub status: Option<String>,
    /// Page size.
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

/// Body of `invoices().create_inutilization`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NfeInutilizationCreateParams {
    /// NF-e or NFC-e.
    pub r#type: NfeType,
    /// Company id.
    pub company_id: String,
    /// Series (0–999).
    pub series: i64,
    /// First number of the range.
    pub start: i64,
    /// Last number of the range.
    pub end: i64,
    /// Reason, 15 to 255 characters.
    pub justification: String,
}

/// Filters of `cte().list`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CteListParams {
    /// Only CT-e of this company.
    pub company_id: Option<String>,
    /// Only CT-e in this state.
    pub status: Option<String>,
    /// Page size.
    pub limit: Option<u16>,
    /// Opaque cursor from a previous page.
    pub cursor: Option<String>,
}

/// Whether the carrier is credentialed for CT-e at the SVRS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CteReadiness {
    /// `ready`, `not_credentialed`, `registration_disabled`,
    /// `registration_not_found`, `no_certificate` or `unknown`.
    pub status: String,
    /// Explanation in Portuguese.
    pub message: String,
    /// `indCredCTe` as read (`yes`, `no`, `unknown`).
    #[serde(default)]
    pub credential: Option<String>,
    /// When the CCC was asked.
    pub checked_at: String,
}

/// Filters of `integration_operations().list_pending`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntegrationOperationListParams {
    /// Only operations of this environment.
    pub environment: Option<Environment>,
    /// Maximum number of operations.
    pub limit: Option<u16>,
}

/// Body of `integration_operations().resolve`: the data a sale was missing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationOperationResolveParams {
    /// Customer (CPF/CNPJ, name, e-mail, address).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer: Option<Value>,
    /// Whether to e-mail the invoice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_email: Option<bool>,
    /// Service code and description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<Value>,
}

/// One suggested national service code (preview).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceCodeCandidate {
    /// National tax code (`cTribNac`).
    #[serde(rename = "cTribNac")]
    pub c_trib_nac: String,
    /// LC 116 item.
    pub item_lc116: String,
    /// Description.
    pub descricao: String,
    /// Why it was suggested.
    pub motivo: String,
    /// `alta`, `media` or `baixa`.
    pub confianca: String,
}

/// Warning that the activity may not fit a MEI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceCodeMeiWarning {
    /// Occupation found.
    pub ocupacao: String,
    /// Message in Portuguese.
    pub mensagem: String,
    /// Source of the rule.
    pub fonte: String,
}

/// Answer of `service_codes().suggest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceCodeSuggestion {
    /// Candidates, best first.
    pub candidatos: Vec<ServiceCodeCandidate>,
    /// MEI warning, when it applies.
    #[serde(default)]
    pub aviso_mei: Option<ServiceCodeMeiWarning>,
}
