//! Pix of the company and of the note, the manual payment mark and the
//! e-mail preferences. The Pix is static: nothing is reconciled automatically.

use crate::error::ArquivixError;
use crate::resources::companies::encode;
use crate::resources::{Companies, Invoices};
use crate::transport::RequestSpec;
use crate::types::invoice::Invoice;
use crate::types::receivables::{
    EmailPreferences, InvoicePix, PaymentReminder, PaymentTermsParams, PixKey,
    SetPaymentReminderParams, SetPixKeyParams,
};

impl<'c> Companies<'c> {
    /// Pix key of the company, `None` when it has none
    /// (`GET /companies/:id/pix-key`).
    pub async fn get_pix_key(&self, id: &str) -> Result<Option<PixKey>, ArquivixError> {
        let spec = RequestSpec::get(&format!("/companies/{}/pix-key", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Save the key printed on the notes (`PUT /companies/:id/pix-key`).
    pub async fn set_pix_key(
        &self,
        id: &str,
        params: &SetPixKeyParams,
    ) -> Result<PixKey, ArquivixError> {
        let spec = RequestSpec::put(&format!("/companies/{}/pix-key", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Remove the Pix key (`DELETE /companies/:id/pix-key`).
    pub async fn delete_pix_key(&self, id: &str) -> Result<(), ArquivixError> {
        let spec = RequestSpec::delete(&format!("/companies/{}/pix-key", encode(id)));
        self.transport.request_unit(&spec).await
    }

    /// Payment reminder of the company (`GET /companies/:id/payment-reminder`).
    pub async fn get_payment_reminder(&self, id: &str) -> Result<PaymentReminder, ArquivixError> {
        let spec = RequestSpec::get(&format!("/companies/{}/payment-reminder", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Turn the payment reminder on or off, or change its days and reply
    /// address (`PUT /companies/:id/payment-reminder`).
    pub async fn set_payment_reminder(
        &self,
        id: &str,
        params: &SetPaymentReminderParams,
    ) -> Result<PaymentReminder, ArquivixError> {
        let spec = RequestSpec::put(&format!("/companies/{}/payment-reminder", encode(id)))
            .json(params)?;
        self.transport.request_json(&spec).await
    }
}

impl<'c> Invoices<'c> {
    /// Static Pix of an authorized note (`GET /invoices/:id/pix`).
    pub async fn pix(&self, id: &str) -> Result<InvoicePix, ArquivixError> {
        let spec = RequestSpec::get(&format!("/invoices/{}/pix", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Due date and reminder of one NFS-e (`PUT /invoices/:id/payment-terms`).
    /// Errors: 409 `ERROR_INVOICE_NOT_PAYABLE`, 422
    /// `ERROR_PAYMENT_DUE_DATE_INVALID`.
    pub async fn set_payment_terms(
        &self,
        id: &str,
        params: &PaymentTermsParams,
    ) -> Result<Invoice, ArquivixError> {
        let spec =
            RequestSpec::put(&format!("/invoices/{}/payment-terms", encode(id))).json(params)?;
        self.transport.request_json(&spec).await
    }

    /// Mark the note paid by hand (`POST /invoices/:id/paid`).
    pub async fn mark_paid(&self, id: &str) -> Result<Invoice, ArquivixError> {
        let spec = RequestSpec::post(&format!("/invoices/{}/paid", encode(id)));
        self.transport.request_json(&spec).await
    }

    /// Undo `mark_paid` (`DELETE /invoices/:id/paid`).
    pub async fn unmark_paid(&self, id: &str) -> Result<Invoice, ArquivixError> {
        let spec = RequestSpec::delete(&format!("/invoices/{}/paid", encode(id)));
        self.transport.request_json(&spec).await
    }
}

/// [`Arquivix::email_preferences()`](crate::Arquivix::email_preferences).
pub struct EmailPreferencesResource<'c> {
    pub(crate) transport: &'c crate::transport::Transport,
}

impl<'c> EmailPreferencesResource<'c> {
    pub(crate) fn new(transport: &'c crate::transport::Transport) -> Self {
        Self { transport }
    }

    /// Read the preferences (`GET /email-preferences`).
    pub async fn get(&self) -> Result<EmailPreferences, ArquivixError> {
        self.transport
            .request_json(&RequestSpec::get("/email-preferences"))
            .await
    }

    /// Save the preferences (`PUT /email-preferences`).
    pub async fn update(
        &self,
        preferences: &EmailPreferences,
    ) -> Result<EmailPreferences, ArquivixError> {
        let spec = RequestSpec::put("/email-preferences").json(preferences)?;
        self.transport.request_json(&spec).await
    }
}
