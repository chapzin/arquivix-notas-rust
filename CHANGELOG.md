# Changelog

## Unreleased

### Docs

- README (en/pt-BR), AI agents (MCP) section: 24 tools now return a preview with `confirmation_token` first; `schedule_update`, `schedule_cancel`, `nfe_correct` and `nfe_settings_update` joined the list. Another token or changed arguments return `CONFIRMATION_INVALID`. Third-party text in MCP results is listed in `_meta["arquivix/untrusted_fields"]`; treat it as data. MCP-only change: REST contract and SDK code unchanged.
- README (en/pt-BR): "First invoice in 5 steps" block for MCP agents. Call `company_fiscal_status` first and follow its new `next_step` (`{ code, message, tools }`, `null` only when nothing is pending; codes `company_blocked`, `company_setup_incomplete`, `certificate_missing`, `certificate_expired`, `invoice_in_review`, `service_code_missing`, `ready_first_invoice`; not in `company_list`/`company_get`; NFS-e only). Also fixes a missing comma in the confirmation paragraph.

## 0.9.0 (2026-12-17)

REST contract unchanged (0.8.0, 150 operations).

### Added

- Webhook signature with timestamp, `verify_signature_v1` (current clock, 5 minutes), `verify_signature_v1_at` (explicit clock and tolerance) and `DEFAULT_WEBHOOK_TOLERANCE`. The verifier checks `X-Arquivix-Timestamp` and `X-Arquivix-Signature-V1: v1=<hex>`, the HMAC-SHA256 of `<timestamp>.<raw body>`. It rejects a timestamp more than 5 minutes (300 s, adjustable) away from the clock in either direction, a header outside `v1=` + 64 lowercase hex, and compares in constant time. Tested with the shared vector (`whsec_test_123`, timestamp `1797528000`).

### Deprecated

- `verify_signature` (`#[deprecated]`): `X-Arquivix-Signature: sha256=<hex>` signs the body only, with no timestamp, so it does not stop replays. The API keeps sending it until 2027-06-30; move to the v1 verifier.

### Docs

- README (en and pt-BR): the AI agents (MCP) section now covers the three ways to connect: sign in with the account (OAuth), the API key in the `Authorization: Bearer` or `X-API-Key` header (never in the URL; start with the test key) and the local program `npx -y arquivix-notas-mcp`. Server name `arquivix`; config for each assistant at <https://notas.arquivix.com/en/connect>.
- README (en and pt-BR): the AI agents (MCP) section now says the agent confirms an action with `confirm: true` plus the `confirmation_token` from the preview, after the person's yes (MCP server change of 2026-12-17; REST contract 0.8.0 and types unchanged).
- README (en and pt-BR): the webhook verification example uses the v1 verifier; the pt-BR README gains that section.

## 0.8.0 (2026-12-04)

Follows the public API contract of `spec/openapi.json` (150 operations; `info.version` 0.8.0). Every change is additive.

### Added

- `integration_connections().update(id, &IntegrationConnectionUpdateParams { issue_on_payment })` (`PATCH /integrations/connections/{id}`): `false` (the default for a new connection) marks as paid the authorized NFS-e already issued and never issues; `true` issues an invoice per paid sale. Turning it on in live answers `409 ERROR_INTEGRATION_ISSUE_ON_PAYMENT_LOCKED` (Test only for now, Production coming soon). `IntegrationConnectionCreateParams.issue_on_payment` too.
- `IntegrationConnection.issue_on_payment` and `.credential_hints` (last 4 characters of each secret you gave, `None` when shorter than 12; a secret is never returned whole).
- `IntegrationOperation.payment_match` (`matched`, `already_paid`, `ambiguous`, `unmatched`, `undone` or `None`; an open string) and `.paid_invoice_id`.
- `integration_payments().list_unmatched(&IntegrationUnmatchedListParams { environment, limit })` (`GET /integrations/payments/unmatched`): payments that marked no invoice, typed `IntegrationUnmatchedPayment` with `candidates` (`IntegrationPaymentCandidate`).
- `integration_operations().match_payment(id, invoice_id)` (`POST /integrations/operations/{id}/match`). Errors `409 ERROR_PAYMENT_NOT_PENDING`, `ERROR_PAYMENT_INVOICE_INVALID`, `ERROR_PAYMENT_INVOICE_ALREADY_PAID`; `resolve` and `complete_customer` of a payment answer `409 ERROR_OPERATION_IS_PAYMENT`.

### Changed

- `spec/openapi.json` follows the API contract 0.8.0.

## 0.7.0 (2026-12-04)

Follows the public API contract of `spec/openapi.json` (147 operations; `info.version` 0.7.0). Every change is additive.

### Added

- Due date and reminder per NFS-e: `invoices().set_payment_terms(id, &PaymentTermsParams { due_date, reminder })` (`PUT /invoices/{id}/payment-terms`, body `{dueDate, reminder}`, both required and nullable: null removes the date or follows the company reminder). Errors `409 ERROR_INVOICE_NOT_PAYABLE` and `422 ERROR_PAYMENT_DUE_DATE_INVALID`.
- `Invoice.payment_due_date` and `Invoice.payment_reminder`.
- `InvoiceListParams.payment` (`receivable`, `viewed`, `paid`); `OverviewCounts.receivable`.
- `InvoicePix.unavailable` (`InvoicePixUnavailable { code, message }`): why a note goes without a Pix when the amount is in doubt.
- `ServiceTaxProfile` and its create/update params carry the INSS withholding of the Simples Nacional Anexo IV (`inss_withholding`, `inss_withholding_service`, `inss_withholding_waiver`).
- `RevenueSummary::proximo_das` (`Option<RevenueNextDas>`): the next DAS-MEI of a MEI (`vencimento` YYYY-MM-DD, `competencia` YYYY-MM, `adiado_por` `sábado` | `domingo` | `feriado nacional` | `None`). `None` outside the MEI.

### Changed

- The vendored contract follows the API again (`info.version` 0.7.0, 147 operations): `MunicipalityAgreement` status may be `no_national_issuer` (the municipality is not set up for the national issuers, E0039), and the descriptions of the calculation `pendencias` and of the agreement status were updated. The SDK keeps any status it does not know yet as it came. The contract notes `spec/CHANGELOG.md` and `spec/README.md` were added.

## 0.6.0 (2026-12-03)

Follows the public API contract of `spec/openapi.json` (146 operations; `info.version` 0.6.0).

### Added

- Payment reminder: `companies().get_payment_reminder|set_payment_reminder` (`/companies/{id}/payment-reminder`), `PaymentReminder` and `SetPaymentReminderParams` (`enabled`, `days_after_issue` 1–30, `reply_to`). Errors `422 ERROR_PAYMENT_REMINDER_DAYS_INVALID` and `ERROR_PAYMENT_REMINDER_REPLY_TO_INVALID`.
- Push devices and preferences of a signed-in person: `devices().register|delete` (`POST /devices`, `DELETE /devices/{id}`, `404 ERROR_DEVICE_NOT_FOUND`) and `notification_preferences().get|update` (`/notification-preferences`). An API key answers `403 ERROR_USER_REQUIRED`.
- NFS-e imported read only from the national portal: `external_invoices().list|iterate|get` (`/external-invoices`, filters `company_id`, `direction`, `year`), `ExternalInvoice`. Cancelling or replacing one answers `409 ERROR_EXTERNAL_INVOICE_READ_ONLY`.
- `invoices().overview_with(&OverviewParams { period, source })` with `source` `arquivix|all|external`; `InvoiceOverview.source`.
- `companies().revenue_summary_by_origin(id, year, origem)`; `RevenueSummary.origem` and `faturado_por_origem`, and `limite_base` (`producao`: the limit fields count only production notes).
- `ExplainedError` gains `tela` (the panel screen where the field is fixed) and `onde_corrigir`; `acao` may be `falar_com_suporte`.

### Changed

- `InvoiceOverview.recent_invoices` is now `Vec<OverviewRecentInvoice>` (`Nfse`, `External`, `Nfe`): the list also carries short NF-e/NFC-e lines and imported NFS-e, which did not fit `Invoice`.

## 0.5.0 (2026-12-03)

Follows the public API contract of `spec/openapi.json` (138 operations, 51 webhook events; `info.version` 0.5.0).

### Added

- Revenue summary: `excesso` (`ate_20`, `acima_20` or null), `excesso_efeito` and `aviso_ano_anterior` (Portuguese text or null) for a MEI above the limit (LC 123/2006, art. 18-A, §7º); all three are null outside the MEI.
- Pix, static by the company key, with no automatic reconciliation (a note is marked paid by hand): `companies().get_pix_key|set_pix_key|delete_pix_key` (`/companies/{id}/pix-key`), `invoices().pix|mark_paid|unmark_paid` (`GET /invoices/{id}/pix`, `POST` and `DELETE /invoices/{id}/paid`).
- E-mail preferences (`GET`/`PUT /email-preferences`, `dasMeiReminder`): `email_preferences().get|update`.
- Invoice fields: `Invoice.viewed_at|paid_at|explained_error`, `OverviewCounts.viewed|paid`, `InvoiceCalculation.pendencias`.
- Webhook event `nfse.invoice.viewed`.

### Changed

- `service_codes().suggest` is part of the contract now; it is no longer a preview.

## 0.4.0

Aligns the SDK with API contract 0.4.0 (129 operations, 50 webhook events). NF-e, NFC-e and CT-e work in homologação (test) only for now; NFS-e is in production.

### Breaking

- `InvoiceListParams` gained `r#type` and `origin`, `ScheduleListParams` gained `r#type`, and `WebhookDeliveryListParams` gained `invoice_id`, `document_id`, `event_type` and `status`: struct literals need the new fields (or `..Default::default()`).
- `WEBHOOK_EVENTS` has 50 events (NF-e, NFC-e, CT-e, inutilization and contingency events).

### Added

- `companies().revenue_summary(id, year)`: revenue of the year against the MEI or Simples Nacional limit (`RevenueSummary`).
- `companies().get_nfe_settings` / `update_nfe_settings`, `certificates().procurador`, `dps_sequence().check` / `confirm`.
- NF-e and NFC-e on `invoices()`: `create_nfe`, `validate`, `get_by_external_id`, `resubmit`, `correct`, `discard`, `sync`, `event_xml`, `pdf_with_layout`, `numbering`, `number_gaps`, `create_inutilization`, `list_inutilizations`, `iterate_inutilizations`, `inutilization_xml`.
- `cte()`: the 13 CT-e operations (`readiness`, `create`, `list`, `iterate`, `get`, `resubmit`, `cancel`, `correct`, `discard`, `sync`, `list_events`, `event_xml`, `pdf`, `xml`).
- `integration_operations()`: `list_pending`, `get`, `ignore`, `resolve`.
- `service_favorites().list_kind`, `schedules().list_runs_of_type`.
- `service_codes().suggest` (preview): follows `GET /service-codes/suggest`, not in the published contract yet; until it is, the API may answer `404`.
- The large NF-e, NFC-e and CT-e documents travel as `Document` (`serde_json::Value`).

### Docs

- README.pt-BR.md; the README quickstart uses `Arquivix::builder()`.
- README: "AI agents (MCP)" section with the one-line connection for Claude Code and Cursor, a sample prompt and the link to the prompt recipes.

## 0.3.0

Aligns the SDK with API contract 0.3.0 (94 operations).

### Breaking

- Plan slugs are now `free`, `solo`, `equipe`, `empresa`, `escala`; `developer`, `growth`, `scale` and `volume` are gone. Slugs are open strings.
- `invoices().create` returns `InvoiceCreated` (an invoice, or a `Schedule` for `SCHEDULE` and `RECURRING`); use `.into_invoice()` / `.into_schedule()`.
- `CreditBalance`: removed `tenant_id`, `overage_units` and `overage_amount_cents`; added `plan_remaining` and `avulso_balance`; `balance` and `hard_limit` are `i64` (`balance` includes the loose notes).
- `BillingUsage`: removed `overage_units` and `overage_amount_cents`; added `avulso_balance`; `hard_limit` is `i64`. `BillingSubscription` gained `stripe_portal_available`, `stripe_subscription` and `pix_subscription`. The 404 of a workspace without a plan has code `ERROR_NO_PLAN_ASSIGNED`.
- `Invoice` follows the contract: removed `document_key_version`; `service_snapshot.{code, description, municipality_code}`, `fiscal_provider` and `fiscal_schema_version` are required; `documents_status` and the e-mail statuses are enums; `InvoiceStage` has `Cancelled`.
- `InvoiceCustomerInput.tax_id` is now `Option<String>` (a customer outside Brazil uses `foreign`).
- `invoices().send_email` takes the optional destination: `send_email(id, email, idempotency_key)`.
- `InvoiceEvent.from_status` / `to_status` are strings.
- `Company` no longer has `deleted_at`; `TaxRegime` has `LucroPresumido` and `LucroReal`.
- `WebhookDeliveryListParams.hours` and `deliveries().stats(hours)` are `f64`. `WebhookTestResult` carries `error` and `status_code`.
- `Webhook` has `environment`: a test key can no longer reach live webhooks; URLs on private networks are rejected. `WEBHOOK_EVENTS` has 12 events (`nfse.invoice.taker_rejected`).

### Added

- Public plan prices, no API key needed: `plans().list(limit, cursor, cycle)` and `plans().get(slug, cycle)` return `PlanPrice` (`monthly_equivalent_cents`, `charge_total_cents`; `cycle` is `monthly` or `annual`). `PlanQuote` is replaced by `PlanPrice`.

- Resources: `customers()`, `cnpj()`, `service_favorites()`, `accountant_package()`, `invoice_package()`, `schedules()`, `imports()` (multipart upload, template and errors CSV), `fiscal_profiles()`, `service_tax_profiles()`, `dps_sequence()`, `integrations()`, `integration_connections()`, `integration_operations()`, `fiscal_portal()`.
- `invoices()`: `substitute`, `overview`, `review`; `customer_tax_id` filter on `list`; `purchase_order`, `notes`, `options.recurrence` and `customer.foreign` on create; new invoice fields `substitutes_invoice_id`, `substitution_description`, `portal_flag`.
- `credits().preview_purchase(units)` (`GET /credits/purchase/preview`).
- `tests/contract_coverage.rs` checks every operationId of the vendored `spec/openapi.json`.

### Changed

- `invoice_package().summary` returns `total` as a decimal `String` (`"1234.50"`), not a number.
- `CompanyUpdateParams.tax_id` is removed: the CNPJ cannot be changed.
- `invoices().send_email` without an address and `imports().emit` without `send_email` send no body.
- Nullable fields of the contract (company address, trade name, rates; invoice e-mail status, cancellation reason, portal flag; calculation `classification`, `applicability`, `calculation`) deserialize as `None`/null. `error.details` of a batch result can be a list or an object.

- Version, `User-Agent` and `VERSION` are `0.3.0`.
- `Transport` supports `PUT`; downloads can set `Accept` (ZIP, CSV).
- `POST /invoices/calculate` is read as `{ data }` (the API wraps it, although `openapi.json` shows it bare).
