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

/// Static Pix BR Code of the net amount of a note. `copia_e_cola` and
/// `amount` are `None` when there is nothing to pay.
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
    /// `corrigir_campo`, `tentar_depois`, `falar_com_contador` or `cadastrar_na_prefeitura`.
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
