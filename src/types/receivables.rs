//! Pix of the company and of the note, and the e-mail preferences.
//!
//! The Pix is static (the key of the company plus the net amount of the
//! note): there is no automatic reconciliation, the issuer marks the note paid
//! by hand.

use serde::{Deserialize, Serialize};

/// Kind of a Pix key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PixKeyType {
    /// CPF.
    Cpf,
    /// CNPJ.
    Cnpj,
    /// E-mail.
    Email,
    /// Phone with area code.
    Phone,
    /// Random key (UUID).
    Random,
}

/// Pix key of a company. A CPF and a phone come masked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PixKey {
    /// Kind of the key.
    #[serde(rename = "type")]
    pub key_type: PixKeyType,
    /// The key as saved.
    pub key: String,
    /// The key is not the CNPJ and was declared as belonging to the company or its owner.
    pub declared_by_owner: bool,
    /// The key is the CNPJ of the company itself.
    pub matches_company_tax_id: bool,
    /// In Portuguese, when the key is not the CNPJ of the company.
    #[serde(default)]
    pub warning: Option<String>,
    /// Last change (RFC 3339).
    pub updated_at: String,
}

/// Body of `companies().set_pix_key`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetPixKeyParams {
    /// Kind of the key.
    #[serde(rename = "type")]
    pub key_type: PixKeyType,
    /// The key (CPF/CNPJ with or without punctuation, e-mail, phone, UUID).
    pub key: String,
    /// Required (`true`) when the key is not the CNPJ of the company.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_by_owner: Option<bool>,
}

/// Static Pix BR Code of what the customer pays according to the authorized
/// NFS-e. `copia_e_cola` and `amount` are `None` when there is nothing to pay
/// or the amount is in doubt (`unavailable`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoicePix {
    /// Invoice id.
    pub invoice_id: String,
    /// Pix copy-and-paste code (EMV).
    #[serde(default)]
    pub copia_e_cola: Option<String>,
    /// Amount inside the code, in reais.
    #[serde(default)]
    pub amount: Option<f64>,
    /// Why the note goes without a Pix, when the amount is in doubt.
    #[serde(default)]
    pub unavailable: Option<InvoicePixUnavailable>,
}

/// Why a note goes without a Pix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoicePixUnavailable {
    /// `WITHHOLDING_NOT_ALLOWED_FOR_REGIME`, `UNKNOWN_REGIME_WITH_WITHHOLDING`,
    /// `ISS_WITHHELD_WITHOUT_AMOUNT`, `ISS_WITHHELD_BY_INTERMEDIARY`,
    /// `CALCULATION_INCONSISTENT`, `NET_DIFFERS_FROM_NFSE` or
    /// `AMOUNT_NOT_POSITIVE`.
    pub code: String,
    /// In Portuguese, for the issuer.
    pub message: String,
}

/// Body of `invoices().set_payment_terms`. Both keys always go on the wire:
/// `None` removes the due date or follows the company reminder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentTermsParams {
    /// Due date (`YYYY-MM-DD`, from the issue up to a year ahead).
    pub due_date: Option<String>,
    /// `Some(true)` sends the reminder even with the company one off,
    /// `Some(false)` never sends it, `None` follows the company setting.
    pub reminder: Option<bool>,
}

/// E-mail preferences of the account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmailPreferences {
    /// The monthly DAS-MEI reminder.
    pub das_mei_reminder: bool,
}

/// An error of a note in plain Portuguese.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExplainedError {
    /// Sefin rule (E0206) or Arquivix Notas code.
    pub codigo: String,
    /// What happened and what to do.
    pub mensagem_leiga: String,
    /// The field to fix, such as `tomador.cpf`.
    #[serde(default)]
    pub campo: Option<String>,
    /// Panel screen where the field is fixed: `nota.cliente`, `nota.servico`, `nota.data`,
    /// `empresa`, `empresa.numeracao` or `empresa.certificado`; `None` when there is none.
    #[serde(default)]
    pub tela: Option<String>,
    /// Where to fix it, in plain Portuguese.
    #[serde(default)]
    pub onde_corrigir: Option<String>,
    /// `corrigir_campo`, `tentar_depois`, `falar_com_contador`, `cadastrar_na_prefeitura`
    /// or `falar_com_suporte`.
    pub acao: String,
    /// `false` for a code not known yet.
    pub reconhecido: bool,
    /// Original message.
    #[serde(default)]
    pub mensagem_original: Option<String>,
}

/// What the Sefin may refuse (warning only, never blocks).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pendency {
    /// Field, such as `customer.address.zip`.
    pub campo: String,
    /// Message in Portuguese.
    pub mensagem: String,
    /// What to do.
    pub sugestao: String,
}

/// Payment reminder of a company: the customer of each NFS-e gets at most two
/// e-mails with the Pix of the note while it is unpaid. Off by default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentReminder {
    /// The customers of the company get a payment reminder.
    pub enabled: bool,
    /// Days after the issue for the first reminder (1 to 30); the second one
    /// comes the same number of days after the first.
    pub days_after_issue: u32,
    /// Most reminders one NFS-e gets (2).
    pub max_reminders: u32,
    /// Where the customer's reply goes; `None` uses the e-mail of the account owner.
    #[serde(default)]
    pub reply_to: Option<String>,
    /// When it was turned on; only notes issued from then on get reminders.
    #[serde(default)]
    pub enabled_at: Option<String>,
    /// Last change (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Body of `companies().set_payment_reminder`. Fields left as `None` are not
/// sent; `reply_to: Some(None)` clears the reply address.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetPaymentReminderParams {
    /// Turn the reminder on or off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Days after the issue for the first reminder (1 to 30, default 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_after_issue: Option<u32>,
    /// Where the customer's reply goes; `Some(None)` uses the owner's e-mail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Option<String>>,
}
