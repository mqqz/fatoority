# All types

Source: https://docs.fatoority.com/c/reference/api/

Every public type in the C package, grouped by task.

## Building invoices

| Name | Description |
| --- | --- |
| [`FatooraAddressOptions`](https://docs.fatoority.com/c/reference/api/FatooraAddressOptions/) | Arguments for creating an address. |
| [`FatooraInvoiceOptions`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceOptions/) | Arguments for creating an invoice builder. |
| [`FatooraPartyOptions`](https://docs.fatoority.com/c/reference/api/FatooraPartyOptions/) | Arguments for setting a seller or buyer. |
| [`FatooraLineItemOptions`](https://docs.fatoority.com/c/reference/api/FatooraLineItemOptions/) | Arguments for adding a line. |
| [`FatooraAddress`](https://docs.fatoority.com/c/reference/api/FatooraAddress/) | A postal address. |
| [`FatooraAdjustment`](https://docs.fatoority.com/c/reference/api/FatooraAdjustment/) | A discount or surcharge, as an amount or a percentage of a base. |
| [`FatooraAllowanceCharge`](https://docs.fatoority.com/c/reference/api/FatooraAllowanceCharge/) | A document-level discount or surcharge with its VAT category and rate. |
| [`FatooraChainPosition`](https://docs.fatoority.com/c/reference/api/FatooraChainPosition/) | The invoice counter and previous invoice hash that an invoice must have. |
| [`FatooraInvoiceBuilder`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceBuilder/) | Collects invoice fields and lines, then calculates totals and VAT when you build. |
| [`FatooraInvoiceNote`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceNote/) | A note and its language. |
| [`FatooraLineItemBuilder`](https://docs.fatoority.com/c/reference/api/FatooraLineItemBuilder/) | Builds one line with price bases, gross prices, allowances or charges. |
| [`FatooraOriginalInvoiceRef`](https://docs.fatoority.com/c/reference/api/FatooraOriginalInvoiceRef/) | A reference to an earlier invoice, for credit notes, debit notes and prepayments. |
| [`FatooraOtherId`](https://docs.fatoority.com/c/reference/api/FatooraOtherId/) | An identifier and its scheme, such as a commercial registration number. |
| [`FatooraParty`](https://docs.fatoority.com/c/reference/api/FatooraParty/) | A seller or buyer. |
| [`FatooraPaymentMeans`](https://docs.fatoority.com/c/reference/api/FatooraPaymentMeans/) | A payment method code with optional instructions and account. |
| [`FatooraTaxExemption`](https://docs.fatoority.com/c/reference/api/FatooraTaxExemption/) | Why a line or VAT group is exempt or zero-rated. |
| [`FatooraVatBreakdown`](https://docs.fatoority.com/c/reference/api/FatooraVatBreakdown/) | Taxable amount and VAT for one category and rate. |
| [`FatooraVatId`](https://docs.fatoority.com/c/reference/api/FatooraVatId/) | A VAT registration number. |

## Reading invoices

| Name | Description |
| --- | --- |
| [`FatooraFinalizedInvoice`](https://docs.fatoority.com/c/reference/api/FatooraFinalizedInvoice/) | A built, unsigned invoice with calculated totals. |
| [`FatooraInvoiceData`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceData/) | The fields of an invoice. |
| [`FatooraInvoiceLineItem`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceLineItem/) | One invoice line with its calculated amounts. |
| [`FatooraInvoiceTotals`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceTotals/) | The document totals. |
| [`FatooraSignedInvoice`](https://docs.fatoority.com/c/reference/api/FatooraSignedInvoice/) | A signed invoice: the exact signed XML with its hash, signature and QR payload. |

## Invoice codes

| Name | Description |
| --- | --- |
| [`FatooraAdjustmentKind`](https://docs.fatoority.com/c/reference/api/FatooraAdjustmentKind/) | Whether a document-level adjustment is a discount or a surcharge. |
| [`FatooraInvoiceFlag`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceFlag/) | Optional invoice flags, such as export or self-billed. |
| [`FatooraInvoiceSubType`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceSubType/) | Standard (B2B) or simplified (B2C). |
| [`FatooraInvoiceTypeKind`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceTypeKind/) | Tax invoice, prepayment, credit note or debit note. |
| [`FatooraVatCategory`](https://docs.fatoority.com/c/reference/api/FatooraVatCategory/) | VAT category of a line or adjustment. |

## Keys, certificates and CSRs

| Name | Description |
| --- | --- |
| [`FatooraCsrOptions`](https://docs.fatoority.com/c/reference/api/FatooraCsrOptions/) | Arguments for creating CSR properties. |
| [`FatooraCertificate`](https://docs.fatoority.com/c/reference/api/FatooraCertificate/) | An X.509 certificate, such as the one ZATCA issues to a device. |
| [`FatooraCsr`](https://docs.fatoority.com/c/reference/api/FatooraCsr/) | A certificate signing request. |
| [`FatooraCsrProperties`](https://docs.fatoority.com/c/reference/api/FatooraCsrProperties/) | The device and organization details that go into a certificate request. |
| [`FatooraPendingCsrSignature`](https://docs.fatoority.com/c/reference/api/FatooraPendingCsrSignature/) | A certificate request waiting for an external signature. |
| [`FatooraPublicKey`](https://docs.fatoority.com/c/reference/api/FatooraPublicKey/) | A secp256k1 public key, from a certificate or for a key held in an HSM or KMS. |
| [`FatooraSigningKey`](https://docs.fatoority.com/c/reference/api/FatooraSigningKey/) | A secp256k1 private key. |

## Signing

| Name | Description |
| --- | --- |
| [`FatooraInvoiceSigner`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceSigner/) | Signs invoices with a certificate and its matching private key. |
| [`FatooraPendingInvoiceSignature`](https://docs.fatoority.com/c/reference/api/FatooraPendingInvoiceSignature/) | An invoice waiting for an external signature. |
| [`FatooraPendingXmlSignature`](https://docs.fatoority.com/c/reference/api/FatooraPendingXmlSignature/) | Invoice XML waiting for an external signature. |

## XML and validation

| Name | Description |
| --- | --- |
| [`FatooraIssuanceOutcome`](https://docs.fatoority.com/c/reference/api/FatooraIssuanceOutcome/) | How the strict local check before issuance ended: passed, rejected or incomplete. |
| [`FatooraSeverity`](https://docs.fatoority.com/c/reference/api/FatooraSeverity/) | Whether a finding is a warning or an error. |
| [`FatooraValidationLayer`](https://docs.fatoority.com/c/reference/api/FatooraValidationLayer/) | Which kind of check produced a finding. |
| [`FatooraValidationLocationKind`](https://docs.fatoority.com/c/reference/api/FatooraValidationLocationKind/) | How a finding's location is expressed. |
| [`FatooraZatcaStage`](https://docs.fatoority.com/c/reference/api/FatooraZatcaStage/) | A validation stage. |
| [`FatooraZatcaStageStatus`](https://docs.fatoority.com/c/reference/api/FatooraZatcaStageStatus/) | How far a validation stage got. |
| [`FatooraIssuanceReport`](https://docs.fatoority.com/c/reference/api/FatooraIssuanceReport/) | Opaque handle. |
| [`FatooraLocallyValidatedInvoice`](https://docs.fatoority.com/c/reference/api/FatooraLocallyValidatedInvoice/) | A signed invoice that passed the strict local check before issuance. |
| [`FatooraZatcaFinding`](https://docs.fatoority.com/c/reference/api/FatooraZatcaFinding/) | One rule finding. |
| [`FatooraZatcaRuleSource`](https://docs.fatoority.com/c/reference/api/FatooraZatcaRuleSource/) | Identifies the pinned rule file a stage used. |
| [`FatooraZatcaStageReport`](https://docs.fatoority.com/c/reference/api/FatooraZatcaStageReport/) | Result of one validation stage. |
| [`FatooraZatcaValidationReport`](https://docs.fatoority.com/c/reference/api/FatooraZatcaValidationReport/) | Result of the local ZATCA checks. |
| [`fatoora_xml`](https://docs.fatoority.com/c/reference/api/fatoora_xml/) | Functions that work on invoice XML text, without an invoice handle. |

## ZATCA API

| Name | Description |
| --- | --- |
| [`FatooraClearanceStatus`](https://docs.fatoority.com/c/reference/api/FatooraClearanceStatus/) | Clearance status in a ZATCA response. |
| [`FatooraEnvironment`](https://docs.fatoority.com/c/reference/api/FatooraEnvironment/) | ZATCA environment: sandbox, simulation or production. |
| [`FatooraInvoiceOperation`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceOperation/) | Which invoice request a stored response answers. |
| [`FatooraInvoiceOutcome`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceOutcome/) | Whether ZATCA accepted the invoice. |
| [`FatooraMessageType`](https://docs.fatoority.com/c/reference/api/FatooraMessageType/) | Type of a message in a ZATCA response. |
| [`FatooraReportingStatus`](https://docs.fatoority.com/c/reference/api/FatooraReportingStatus/) | Reporting status in a ZATCA response. |
| [`FatooraValidationStatus`](https://docs.fatoority.com/c/reference/api/FatooraValidationStatus/) | Validation status in a ZATCA response. |
| [`FatooraClearedInvoice`](https://docs.fatoority.com/c/reference/api/FatooraClearedInvoice/) | The invoice that ZATCA returned for a clearance request, matched with the submitted one. |
| [`FatooraComplianceCsid`](https://docs.fatoority.com/c/reference/api/FatooraComplianceCsid/) | Compliance credentials, used only for ZATCA's onboarding checks. |
| [`FatooraComplianceRequest`](https://docs.fatoority.com/c/reference/api/FatooraComplianceRequest/) | A prepared request for compliance credentials, to send with your own HTTP client. |
| [`FatooraConfig`](https://docs.fatoority.com/c/reference/api/FatooraConfig/) | Selects the ZATCA environment. |
| [`FatooraHttpResponse`](https://docs.fatoority.com/c/reference/api/FatooraHttpResponse/) | ZATCA's answer as it arrived, before it is decoded. |
| [`FatooraInvoiceRequest`](https://docs.fatoority.com/c/reference/api/FatooraInvoiceRequest/) | A prepared invoice request, to send with your own HTTP client. |
| [`FatooraProductionCsid`](https://docs.fatoority.com/c/reference/api/FatooraProductionCsid/) | Production-type credentials, used for reporting and clearance. |
| [`FatooraProductionRequest`](https://docs.fatoority.com/c/reference/api/FatooraProductionRequest/) | A prepared request for production credentials, to send with your own HTTP client. |
| [`FatooraRenewalOutcome`](https://docs.fatoority.com/c/reference/api/FatooraRenewalOutcome/) | What ZATCA returned for a renewal: compliance credentials to check first, or new production credentials. |
| [`FatooraRenewalRequest`](https://docs.fatoority.com/c/reference/api/FatooraRenewalRequest/) | A prepared request to renew production credentials, to send with your own HTTP client. |
| [`FatooraValidationMessage`](https://docs.fatoority.com/c/reference/api/FatooraValidationMessage/) | One message in a ZATCA response. |
| [`FatooraValidationResponse`](https://docs.fatoority.com/c/reference/api/FatooraValidationResponse/) | ZATCA's answer to a compliance, reporting or clearance request. |
| [`FatooraValidationResults`](https://docs.fatoority.com/c/reference/api/FatooraValidationResults/) | The messages in a ZATCA response. |
| [`FatooraZatcaClient`](https://docs.fatoority.com/c/reference/api/FatooraZatcaClient/) | Sends onboarding, compliance, reporting and clearance requests to ZATCA. |
| [`FatooraZatcaClientBuilder`](https://docs.fatoority.com/c/reference/api/FatooraZatcaClientBuilder/) | Settings for a client: time limits, the endpoint, the proxy and the largest response. |

## Errors

| Name | Description |
| --- | --- |
| [`FatooraStatus`](https://docs.fatoority.com/c/reference/api/FatooraStatus/) | Result of every operation. |
| [`FatooraError`](https://docs.fatoority.com/c/reference/api/FatooraError/) | Details of a failed operation. |

## Memory

| Name | Description |
| --- | --- |
| [`FatooraBytesView`](https://docs.fatoority.com/c/reference/api/FatooraBytesView/) | A borrowed view of bytes. |
| [`FatooraBytes`](https://docs.fatoority.com/c/reference/api/FatooraBytes/) | Binary output owned by the library. |
| [`FatooraBytesList`](https://docs.fatoority.com/c/reference/api/FatooraBytesList/) | A list of binary values. |
| [`fatoora_string_free`](https://docs.fatoority.com/c/reference/api/fatoora_string_free/) | Free text returned by the library. |
