# All types

Source: https://docs.fatoority.com/csharp/reference/api/

Every public type in the C# package, grouped by task.

## Building invoices

| Name | Description |
| --- | --- |
| [`Address`](https://docs.fatoority.com/csharp/reference/api/Address/) | A postal address. |
| [`Adjustment`](https://docs.fatoority.com/csharp/reference/api/Adjustment/) | A discount or surcharge, as an amount or a percentage of a base. |
| [`AdjustmentData`](https://docs.fatoority.com/csharp/reference/api/AdjustmentData/) | A discount or charge: a fixed amount, or a percentage of a base amount. |
| [`AllowanceCharge`](https://docs.fatoority.com/csharp/reference/api/AllowanceCharge/) | A document-level discount or surcharge with its VAT category and rate. |
| [`AllowanceChargeData`](https://docs.fatoority.com/csharp/reference/api/AllowanceChargeData/) | A document-level discount or charge with its own VAT treatment. |
| [`ChainPosition`](https://docs.fatoority.com/csharp/reference/api/ChainPosition/) | The invoice counter and previous invoice hash that an invoice must have. |
| [`InvoiceBuilder`](https://docs.fatoority.com/csharp/reference/api/InvoiceBuilder/) | Collects invoice fields and lines, then calculates totals and VAT when you build. |
| [`InvoiceNote`](https://docs.fatoority.com/csharp/reference/api/InvoiceNote/) | A note and its language. |
| [`InvoiceNoteData`](https://docs.fatoority.com/csharp/reference/api/InvoiceNoteData/) | A note on an invoice. |
| [`LineItemBuilder`](https://docs.fatoority.com/csharp/reference/api/LineItemBuilder/) | Builds one line with price bases, gross prices, allowances or charges. |
| [`OriginalInvoiceRef`](https://docs.fatoority.com/csharp/reference/api/OriginalInvoiceRef/) | A reference to an earlier invoice, for credit notes, debit notes and prepayments. |
| [`OriginalInvoiceRefData`](https://docs.fatoority.com/csharp/reference/api/OriginalInvoiceRefData/) | A reference to an earlier document. |
| [`OtherId`](https://docs.fatoority.com/csharp/reference/api/OtherId/) | An identifier and its scheme, such as a commercial registration number. |
| [`OtherIdData`](https://docs.fatoority.com/csharp/reference/api/OtherIdData/) | An identifier other than a VAT number. |
| [`Party`](https://docs.fatoority.com/csharp/reference/api/Party/) | A seller or buyer. |
| [`PaymentMeans`](https://docs.fatoority.com/csharp/reference/api/PaymentMeans/) | A payment method code with optional instructions and account. |
| [`PaymentMeansData`](https://docs.fatoority.com/csharp/reference/api/PaymentMeansData/) | A means of payment. |
| [`TaxExemption`](https://docs.fatoority.com/csharp/reference/api/TaxExemption/) | Why a line or VAT group is exempt or zero-rated. |
| [`TaxExemptionData`](https://docs.fatoority.com/csharp/reference/api/TaxExemptionData/) | Why VAT does not apply to an amount. |
| [`VatBreakdown`](https://docs.fatoority.com/csharp/reference/api/VatBreakdown/) | Taxable amount and VAT for one category and rate. |
| [`VatBreakdownData`](https://docs.fatoority.com/csharp/reference/api/VatBreakdownData/) | The VAT for one category and rate. |
| [`VatId`](https://docs.fatoority.com/csharp/reference/api/VatId/) | A VAT registration number. |

## Reading invoices

| Name | Description |
| --- | --- |
| [`FinalizedInvoice`](https://docs.fatoority.com/csharp/reference/api/FinalizedInvoice/) | A built, unsigned invoice with calculated totals. |
| [`InvoiceData`](https://docs.fatoority.com/csharp/reference/api/InvoiceData/) | The fields of an invoice. |
| [`InvoiceLineItem`](https://docs.fatoority.com/csharp/reference/api/InvoiceLineItem/) | One invoice line with its calculated amounts. |
| [`InvoiceLineItemData`](https://docs.fatoority.com/csharp/reference/api/InvoiceLineItemData/) | One line of an invoice. |
| [`InvoiceTotals`](https://docs.fatoority.com/csharp/reference/api/InvoiceTotals/) | The document totals. |
| [`SignedInvoice`](https://docs.fatoority.com/csharp/reference/api/SignedInvoice/) | A signed invoice: the exact signed XML with its hash, signature and QR payload. |

## Invoice codes

| Name | Description |
| --- | --- |
| [`AdjustmentKind`](https://docs.fatoority.com/csharp/reference/api/AdjustmentKind/) | Whether a document-level adjustment is a discount or a surcharge. |
| [`InvoiceFlag`](https://docs.fatoority.com/csharp/reference/api/InvoiceFlag/) | Optional invoice flags, such as export or self-billed. |
| [`InvoiceSubType`](https://docs.fatoority.com/csharp/reference/api/InvoiceSubType/) | Standard (B2B) or simplified (B2C). |
| [`InvoiceTypeKind`](https://docs.fatoority.com/csharp/reference/api/InvoiceTypeKind/) | Tax invoice, prepayment, credit note or debit note. |
| [`VatCategory`](https://docs.fatoority.com/csharp/reference/api/VatCategory/) | VAT category of a line or adjustment. |

## Keys, certificates and CSRs

| Name | Description |
| --- | --- |
| [`Certificate`](https://docs.fatoority.com/csharp/reference/api/Certificate/) | An X.509 certificate, such as the one ZATCA issues to a device. |
| [`Csr`](https://docs.fatoority.com/csharp/reference/api/Csr/) | A certificate signing request. |
| [`CsrProperties`](https://docs.fatoority.com/csharp/reference/api/CsrProperties/) | The device and organization details that go into a certificate request. |
| [`PendingCsrSignature`](https://docs.fatoority.com/csharp/reference/api/PendingCsrSignature/) | A certificate request waiting for an external signature. |
| [`PublicKey`](https://docs.fatoority.com/csharp/reference/api/PublicKey/) | A secp256k1 public key, from a certificate or for a key held in an HSM or KMS. |
| [`SigningKey`](https://docs.fatoority.com/csharp/reference/api/SigningKey/) | A secp256k1 private key. |

## Signing

| Name | Description |
| --- | --- |
| [`InvoiceSigner`](https://docs.fatoority.com/csharp/reference/api/InvoiceSigner/) | Signs invoices with a certificate and its matching private key. |
| [`PendingInvoiceSignature`](https://docs.fatoority.com/csharp/reference/api/PendingInvoiceSignature/) | An invoice waiting for an external signature. |
| [`PendingXmlSignature`](https://docs.fatoority.com/csharp/reference/api/PendingXmlSignature/) | Invoice XML waiting for an external signature. |

## XML and validation

| Name | Description |
| --- | --- |
| [`IssuanceOutcome`](https://docs.fatoority.com/csharp/reference/api/IssuanceOutcome/) | How the strict local check before issuance ended: passed, rejected or incomplete. |
| [`IssuanceReport`](https://docs.fatoority.com/csharp/reference/api/IssuanceReport/) |  |
| [`LocallyValidatedInvoice`](https://docs.fatoority.com/csharp/reference/api/LocallyValidatedInvoice/) | A signed invoice that passed the strict local check before issuance. |
| [`Severity`](https://docs.fatoority.com/csharp/reference/api/Severity/) | Whether a finding is a warning or an error. |
| [`ValidationLayer`](https://docs.fatoority.com/csharp/reference/api/ValidationLayer/) | Which kind of check produced a finding. |
| [`ValidationLocationKind`](https://docs.fatoority.com/csharp/reference/api/ValidationLocationKind/) | How a finding's location is expressed. |
| [`Xml`](https://docs.fatoority.com/csharp/reference/api/Xml/) | Validates, hashes and signs invoice XML text. |
| [`ZatcaFinding`](https://docs.fatoority.com/csharp/reference/api/ZatcaFinding/) | One rule finding. |
| [`ZatcaFindingData`](https://docs.fatoority.com/csharp/reference/api/ZatcaFindingData/) | One validation finding with its source assertion, when applicable. |
| [`ZatcaRuleSource`](https://docs.fatoority.com/csharp/reference/api/ZatcaRuleSource/) | Identifies the pinned rule file a stage used. |
| [`ZatcaRuleSourceData`](https://docs.fatoority.com/csharp/reference/api/ZatcaRuleSourceData/) | Pinned upstream rule source of a business-rule stage. |
| [`ZatcaStage`](https://docs.fatoority.com/csharp/reference/api/ZatcaStage/) | A validation stage. |
| [`ZatcaStageReport`](https://docs.fatoority.com/csharp/reference/api/ZatcaStageReport/) | Result of one validation stage. |
| [`ZatcaStageReportData`](https://docs.fatoority.com/csharp/reference/api/ZatcaStageReportData/) | Coverage and findings from one validation stage. |
| [`ZatcaStageStatus`](https://docs.fatoority.com/csharp/reference/api/ZatcaStageStatus/) | How far a validation stage got. |
| [`ZatcaValidationReport`](https://docs.fatoority.com/csharp/reference/api/ZatcaValidationReport/) | Result of the local ZATCA checks. |
| [`ZatcaValidationOptions`](https://docs.fatoority.com/csharp/reference/api/ZatcaValidationOptions/) | Options for `Xml.ValidateZatca`. |

## ZATCA API

| Name | Description |
| --- | --- |
| [`ClearanceStatus`](https://docs.fatoority.com/csharp/reference/api/ClearanceStatus/) | Clearance status in a ZATCA response. |
| [`ClearedInvoice`](https://docs.fatoority.com/csharp/reference/api/ClearedInvoice/) | The invoice that ZATCA returned for a clearance request, matched with the submitted one. |
| [`ComplianceCsid`](https://docs.fatoority.com/csharp/reference/api/ComplianceCsid/) | Compliance credentials, used only for ZATCA's onboarding checks. |
| [`ComplianceRequest`](https://docs.fatoority.com/csharp/reference/api/ComplianceRequest/) | A prepared request for compliance credentials, to send with your own HTTP client. |
| [`Config`](https://docs.fatoority.com/csharp/reference/api/Config/) | Selects the ZATCA environment. |
| [`InvoiceOperation`](https://docs.fatoority.com/csharp/reference/api/InvoiceOperation/) | Which invoice request a stored response answers. |
| [`InvoiceOutcome`](https://docs.fatoority.com/csharp/reference/api/InvoiceOutcome/) | Whether ZATCA accepted the invoice. |
| [`InvoiceRequest`](https://docs.fatoority.com/csharp/reference/api/InvoiceRequest/) | A prepared invoice request, to send with your own HTTP client. |
| [`MessageType`](https://docs.fatoority.com/csharp/reference/api/MessageType/) | Type of a message in a ZATCA response. |
| [`ProductionCsid`](https://docs.fatoority.com/csharp/reference/api/ProductionCsid/) | Production-type credentials, used for reporting and clearance. |
| [`ProductionRequest`](https://docs.fatoority.com/csharp/reference/api/ProductionRequest/) | A prepared request for production credentials, to send with your own HTTP client. |
| [`RenewalRequest`](https://docs.fatoority.com/csharp/reference/api/RenewalRequest/) | A prepared request to renew production credentials, to send with your own HTTP client. |
| [`ReportingStatus`](https://docs.fatoority.com/csharp/reference/api/ReportingStatus/) | Reporting status in a ZATCA response. |
| [`ValidationMessage`](https://docs.fatoority.com/csharp/reference/api/ValidationMessage/) | One message in a ZATCA response. |
| [`ValidationMessageData`](https://docs.fatoority.com/csharp/reference/api/ValidationMessageData/) | One message from ZATCA's checks. |
| [`ValidationResponse`](https://docs.fatoority.com/csharp/reference/api/ValidationResponse/) | ZATCA's answer to a compliance, reporting or clearance request. |
| [`ValidationResults`](https://docs.fatoority.com/csharp/reference/api/ValidationResults/) | The messages in a ZATCA response. |
| [`ValidationStatus`](https://docs.fatoority.com/csharp/reference/api/ValidationStatus/) | Validation status in a ZATCA response. |
| [`ZatcaClient`](https://docs.fatoority.com/csharp/reference/api/ZatcaClient/) | Sends onboarding, compliance, reporting and clearance requests to ZATCA. |
| [`ZatcaEnvironment`](https://docs.fatoority.com/csharp/reference/api/ZatcaEnvironment/) | ZATCA environment: sandbox, simulation or production. |
| [`ZatcaHttpResponse`](https://docs.fatoority.com/csharp/reference/api/ZatcaHttpResponse/) | An HTTP response before it is decoded: as it arrived from `ZatcaClient.Send`, or your own. |
| [`RenewalOutcome`](https://docs.fatoority.com/csharp/reference/api/RenewalOutcome/) | What ZATCA returned for a renewal: `ComplianceRequired` or `Renewed`. |
| [`ZatcaClientOptions`](https://docs.fatoority.com/csharp/reference/api/ZatcaClientOptions/) | Settings for `ZatcaClient.Create`. |

## Errors

| Name | Description |
| --- | --- |
| [`ErrorKind`](https://docs.fatoority.com/csharp/reference/api/ErrorKind/) | Category of a library failure; each value is the stable numeric error code. |
| [`FatooraException`](https://docs.fatoority.com/csharp/reference/api/FatooraException/) | Base class of every exception the Fatoora bindings throw for a library failure. |
| [`InvalidInputException`](https://docs.fatoority.com/csharp/reference/api/InvalidInputException/) | A caller-supplied value is malformed, out of range or does not fit the client (code 1). |
| [`ValidationException`](https://docs.fatoority.com/csharp/reference/api/ValidationException/) | Input is well-formed but fails invoice, CSR, or schema validation rules (code 2). |
| [`IssuanceValidationException`](https://docs.fatoority.com/csharp/reference/api/IssuanceValidationException/) | A signed invoice did not pass `SignedInvoice.ValidateForIssuance` (code 2). |
| [`ParseException`](https://docs.fatoority.com/csharp/reference/api/ParseException/) | Structured input could not be parsed (code 3). |
| [`ClearedInvoiceException`](https://docs.fatoority.com/csharp/reference/api/ClearedInvoiceException/) | The cleared invoice in a response is unreadable or not the submitted one, or its signature could not be verified (code 3). |
| [`XmlException`](https://docs.fatoority.com/csharp/reference/api/XmlException/) | XML could not be serialized, parsed, or processed (code 4). |
| [`CryptoException`](https://docs.fatoority.com/csharp/reference/api/CryptoException/) | Key handling, signing, hashing, or certificate processing failed (code 5). |
| [`IoException`](https://docs.fatoority.com/csharp/reference/api/IoException/) | A file or other I/O operation failed (code 6). |
| [`NetworkException`](https://docs.fatoority.com/csharp/reference/api/NetworkException/) | The HTTP request or response transport failed (code 7). |
| [`UnauthorizedException`](https://docs.fatoority.com/csharp/reference/api/UnauthorizedException/) | The ZATCA API rejected the supplied credentials (code 8). |
| [`InternalException`](https://docs.fatoority.com/csharp/reference/api/InternalException/) | An internal invariant error (code 9). |
| [`ApiException`](https://docs.fatoority.com/csharp/reference/api/ApiException/) | The ZATCA API returned an error or non-accepted response (code 10). |
| [`ClearanceDisabledException`](https://docs.fatoority.com/csharp/reference/api/ClearanceDisabledException/) | ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled (code 10). |

## Memory

| Name | Description |
| --- | --- |
| [`Bytes`](https://docs.fatoority.com/csharp/reference/api/Bytes/) | Binary output owned by the library. |
| [`BytesList`](https://docs.fatoority.com/csharp/reference/api/BytesList/) | A list of binary values. |
