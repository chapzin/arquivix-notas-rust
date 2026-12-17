//! # arquivix-notas
//!
//! Rust SDK for the [Arquivix](https://notas.arquivix.com) NFS-e API: register companies,
//! calculate taxes, issue Brazilian service invoices (NFS-e), follow them by
//! webhook and download the PDF and XML.
//!
//! * **Result-based errors** — every call returns `Result<T, ArquivixError>`.
//!   API, network, and timeout failures are values with the server's stable
//!   `code`, HTTP `status`, `request_id`, and field-level `details`.
//! * **Pagination you don't have to think about** — every list returns
//!   `{ data, pagination }`; `iterate()` streams every page for you.
//!
//! ## Quickstart
//!
//! ```no_run
//! # async fn run() -> Result<(), arquivix_notas::ArquivixError> {
//! use arquivix_notas::Arquivix;
//!
//! let arquivix = Arquivix::builder()
//!     .api_key("arquivix_live_xxx") // or set ARQUIVIX_API_KEY
//!     .build()?;
//!
//! let page = arquivix.companies().list(Default::default()).await?;
//! println!("{} companies", page.data.len());
//! # Ok(())
//! # }
//! ```
//!
//! ## Webhook signatures
//!
//! ```no_run
//! use arquivix_notas::verify_signature_v1;
//!
//! # fn handle(raw_body: &[u8], timestamp: Option<&str>, signature: Option<&str>, secret: &str) -> bool {
//! // X-Arquivix-Timestamp and X-Arquivix-Signature-V1; 5-minute tolerance.
//! verify_signature_v1(raw_body, timestamp, signature, secret)
//! # }
//! ```

#![forbid(unsafe_code)]

pub mod client;
pub mod error;
pub mod resources;
pub mod transport;
pub mod types;
pub mod webhooks;

pub use client::{Arquivix, ArquivixBuilder, DEFAULT_BASE_URL};
pub use error::{ArquivixError, ErrorDetail};
pub use resources::companies::CompanyListParams;
pub use resources::credits::CreditPlanListParams;
pub use resources::webhooks::WebhookListParams;
pub use resources::{
    AccountantPackage, Billing, Certificates, Cnpj, Companies, Credits, Cte, Customers, Deliveries,
    Devices, DpsSequenceResource, EmailPreferencesResource, ExternalInvoices, FiscalPortal,
    FiscalProfiles, Health, Imports, IntegrationConnections, IntegrationOperations,
    IntegrationPayments, Integrations, InvoicePackage, Invoices, NotificationPreferencesResource,
    Plans, Schedules, ServiceCodes, ServiceFavorites, ServiceTaxProfiles, Webhooks,
};
pub use transport::{DownloadedFile, Paginator};
pub use types::*;
#[allow(deprecated)]
pub use webhooks::verify_signature;
pub use webhooks::{verify_signature_v1, verify_signature_v1_at, DEFAULT_WEBHOOK_TOLERANCE};

/// The SDK version (kept in sync with `Cargo.toml`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
