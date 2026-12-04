//! The [`Arquivix`] client entry point and its builder.

use std::env;
use std::time::Duration;

use crate::error::ArquivixError;
use crate::resources::accountant_package::AccountantPackage;
use crate::resources::billing::Billing;
use crate::resources::certificates::Certificates;
use crate::resources::companies::Companies;
use crate::resources::credits::Credits;
use crate::resources::cte::{Cte, ServiceCodes};
use crate::resources::customers::{Cnpj, Customers};
use crate::resources::dps_sequence::DpsSequenceResource;
use crate::resources::external_invoices::ExternalInvoices;
use crate::resources::fiscal_portal::FiscalPortal;
use crate::resources::fiscal_profiles::{FiscalProfiles, ServiceTaxProfiles};
use crate::resources::health::Health;
use crate::resources::imports::Imports;
use crate::resources::integrations::{
    IntegrationConnections, IntegrationOperations, IntegrationPayments, Integrations,
};
use crate::resources::invoice_package::InvoicePackage;
use crate::resources::invoices::Invoices;
use crate::resources::plans::Plans;
use crate::resources::push::{Devices, NotificationPreferencesResource};
use crate::resources::receivables::EmailPreferencesResource;
use crate::resources::schedules::Schedules;
use crate::resources::service_favorites::ServiceFavorites;
use crate::resources::webhooks::Webhooks;
use crate::transport::Transport;

/// Default public API base URL (production).
pub const DEFAULT_BASE_URL: &str = "https://api-notas.arquivix.com";

/// The Arquivix NFS-e API client.
///
/// Composes resource namespaces over a shared HTTP transport:
/// `arquivix.invoices()`, `arquivix.companies()`, and so on.
///
/// ```no_run
/// # async fn run() -> Result<(), arquivix_notas::ArquivixError> {
/// use arquivix_notas::Arquivix;
///
/// let arquivix = Arquivix::builder()
///     .api_key("arquivix_test_...")
///     .base_url("https://api-notas.arquivix.com")
///     .build()?;
/// let companies = arquivix.companies().list(Default::default()).await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct Arquivix {
    transport: Transport,
}

impl Arquivix {
    /// Create a client from an API key and base URL.
    ///
    /// Environment fallbacks (`ARQUIVIX_API_KEY`, `ARQUIVIX_BASE_URL`) are available
    /// through [`Arquivix::builder`] / [`Arquivix::from_env`]; this constructor takes
    /// both values explicitly.
    pub fn new(
        api_key: impl Into<String>,
        base_url: impl Into<String>,
    ) -> Result<Self, ArquivixError> {
        Self::builder().api_key(api_key).base_url(base_url).build()
    }

    /// Create a client configured entirely from the environment
    /// (`ARQUIVIX_API_KEY`, `ARQUIVIX_BASE_URL`).
    ///
    /// Fails with [`ArquivixError::Config`] when `ARQUIVIX_API_KEY` is not set.
    pub fn from_env() -> Result<Self, ArquivixError> {
        Self::builder().build()
    }

    /// Start building a client with explicit options.
    pub fn builder() -> ArquivixBuilder {
        ArquivixBuilder::default()
    }

    /// Companies (emitters) resource.
    pub fn companies(&self) -> Companies<'_> {
        Companies::new(&self.transport)
    }

    /// Digital certificates resource.
    pub fn certificates(&self) -> Certificates<'_> {
        Certificates::new(&self.transport)
    }

    /// Invoices resource.
    pub fn invoices(&self) -> Invoices<'_> {
        Invoices::new(&self.transport)
    }

    /// Plans resource (public price catalog).
    pub fn plans(&self) -> Plans<'_> {
        Plans::new(&self.transport)
    }

    /// Webhooks resource (including deliveries).
    pub fn webhooks(&self) -> Webhooks<'_> {
        Webhooks::new(&self.transport)
    }

    /// Credits resource.
    pub fn credits(&self) -> Credits<'_> {
        Credits::new(&self.transport)
    }

    /// Billing resource.
    pub fn billing(&self) -> Billing<'_> {
        Billing::new(&self.transport)
    }

    /// Saved customers resource.
    pub fn customers(&self) -> Customers<'_> {
        Customers::new(&self.transport)
    }

    /// CNPJ lookup.
    pub fn cnpj(&self) -> Cnpj<'_> {
        Cnpj::new(&self.transport)
    }

    /// Favorite services of a company.
    pub fn service_favorites(&self) -> ServiceFavorites<'_> {
        ServiceFavorites::new(&self.transport)
    }

    /// Accountant package (monthly ZIP e-mailed to the accountant).
    pub fn accountant_package(&self) -> AccountantPackage<'_> {
        AccountantPackage::new(&self.transport)
    }

    /// Monthly invoice package (summary and ZIP download).
    pub fn invoice_package(&self) -> InvoicePackage<'_> {
        InvoicePackage::new(&self.transport)
    }

    /// Scheduled and recurring invoices.
    pub fn schedules(&self) -> Schedules<'_> {
        Schedules::new(&self.transport)
    }

    /// Spreadsheet imports.
    pub fn imports(&self) -> Imports<'_> {
        Imports::new(&self.transport)
    }

    /// Fiscal profiles of a company.
    pub fn fiscal_profiles(&self) -> FiscalProfiles<'_> {
        FiscalProfiles::new(&self.transport)
    }

    /// Service tax profiles of a company.
    pub fn service_tax_profiles(&self) -> ServiceTaxProfiles<'_> {
        ServiceTaxProfiles::new(&self.transport)
    }

    /// DPS numbering of a company.
    pub fn dps_sequence(&self) -> DpsSequenceResource<'_> {
        DpsSequenceResource::new(&self.transport)
    }

    /// Payment platforms Arquivix can connect to.
    pub fn integrations(&self) -> Integrations<'_> {
        Integrations::new(&self.transport)
    }

    /// Connections with payment platforms.
    pub fn integration_connections(&self) -> IntegrationConnections<'_> {
        IntegrationConnections::new(&self.transport)
    }

    /// Operations (sales) of integrations.
    pub fn integration_operations(&self) -> IntegrationOperations<'_> {
        IntegrationOperations::new(&self.transport)
    }

    /// Payments that marked no invoice as paid.
    pub fn integration_payments(&self) -> IntegrationPayments<'_> {
        IntegrationPayments::new(&self.transport)
    }

    /// Status of the national NFS-e portal.
    pub fn fiscal_portal(&self) -> FiscalPortal<'_> {
        FiscalPortal::new(&self.transport)
    }

    /// CT-e (road freight, model 57), in homologação (test) only for now.
    pub fn cte(&self) -> Cte<'_> {
        Cte::new(&self.transport)
    }

    /// National service code suggestion.
    pub fn service_codes(&self) -> ServiceCodes<'_> {
        ServiceCodes::new(&self.transport)
    }

    /// E-mail preferences of the account (DAS-MEI reminder).
    pub fn email_preferences(&self) -> EmailPreferencesResource<'_> {
        EmailPreferencesResource::new(&self.transport)
    }

    /// NFS-e imported read only from the national portal.
    pub fn external_invoices(&self) -> ExternalInvoices<'_> {
        ExternalInvoices::new(&self.transport)
    }

    /// Push devices of the signed-in person (needs a person's session, not an API key).
    pub fn devices(&self) -> Devices<'_> {
        Devices::new(&self.transport)
    }

    /// Push preferences of the signed-in person (needs a person's session, not an API key).
    pub fn notification_preferences(&self) -> NotificationPreferencesResource<'_> {
        NotificationPreferencesResource::new(&self.transport)
    }

    /// Health checks (no API key required).
    pub fn health(&self) -> Health<'_> {
        Health::new(&self.transport)
    }
}

/// Builder for [`Arquivix`], resolving defaults from the environment.
///
/// Resolution order: explicit option, then environment variable, then default.
/// `api_key` falls back to `ARQUIVIX_API_KEY` (required), `base_url` to
/// `ARQUIVIX_BASE_URL` (default [`DEFAULT_BASE_URL`]), and `prefix` to `v1`.
#[derive(Debug, Default, Clone)]
pub struct ArquivixBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    prefix: Option<String>,
    timeout: Option<Duration>,
    allow_insecure_http: bool,
}

impl ArquivixBuilder {
    /// Set the API key (`arquivix_test_…` / `arquivix_live_…`).
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Set the base URL.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Set the API prefix (default `v1`).
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Set the request timeout (default 30 seconds).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Allow `http://` base URLs outside loopback/private hosts (default
    /// `false`). Never enable this in production.
    pub fn allow_insecure_http(mut self, allow: bool) -> Self {
        self.allow_insecure_http = allow;
        self
    }

    /// Build the client, resolving env fallbacks. Returns
    /// [`ArquivixError::Config`] when no API key is available, or
    /// [`ArquivixError::InvalidUrl`] when the base URL is unusable.
    pub fn build(self) -> Result<Arquivix, ArquivixError> {
        let api_key = self
            .api_key
            .filter(|s| !s.is_empty())
            .or_else(|| env::var("ARQUIVIX_API_KEY").ok().filter(|s| !s.is_empty()))
            .ok_or_else(|| {
                ArquivixError::Config(
                    "api_key is required — pass .api_key(...) or set ARQUIVIX_API_KEY".to_owned(),
                )
            })?;
        let base_url = self
            .base_url
            .filter(|s| !s.is_empty())
            .or_else(|| env::var("ARQUIVIX_BASE_URL").ok().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
        let transport = Transport::new(
            api_key,
            &base_url,
            self.prefix.as_deref(),
            self.timeout.map(|t| t.as_millis() as u64),
            self.allow_insecure_http,
        )?;
        Ok(Arquivix { transport })
    }
}
