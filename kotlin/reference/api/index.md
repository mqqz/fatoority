# All types

Source: https://docs.fatoority.com/kotlin/reference/api/

Every public type in the Kotlin package, grouped by task.

## Building invoices

| Name | Description |
| --- | --- |
| [`Address`](https://docs.fatoority.com/kotlin/reference/api/Address/) | A postal address. |
| [`Adjustment`](https://docs.fatoority.com/kotlin/reference/api/Adjustment/) | A discount or surcharge, as an amount or a percentage of a base. |
| [`AdjustmentData`](https://docs.fatoority.com/kotlin/reference/api/AdjustmentData/) | A discount or charge: a fixed amount, or a percentage of a base amount. |
| [`AllowanceCharge`](https://docs.fatoority.com/kotlin/reference/api/AllowanceCharge/) | A document-level discount or surcharge with its VAT category and rate. |
| [`AllowanceChargeData`](https://docs.fatoority.com/kotlin/reference/api/AllowanceChargeData/) | A document-level discount or charge with its own VAT treatment. |
| [`ChainPosition`](https://docs.fatoority.com/kotlin/reference/api/ChainPosition/) | The invoice counter and previous invoice hash that an invoice must have. |
| [`InvoiceBuilder`](https://docs.fatoority.com/kotlin/reference/api/InvoiceBuilder/) | Collects invoice fields and lines, then calculates totals and VAT when you build. |
| [`InvoiceNote`](https://docs.fatoority.com/kotlin/reference/api/InvoiceNote/) | A note and its language. |
| [`InvoiceNoteData`](https://docs.fatoority.com/kotlin/reference/api/InvoiceNoteData/) | A note on an invoice. |
| [`LineItemBuilder`](https://docs.fatoority.com/kotlin/reference/api/LineItemBuilder/) | Builds one line with price bases, gross prices, allowances or charges. |
| [`OriginalInvoiceRef`](https://docs.fatoority.com/kotlin/reference/api/OriginalInvoiceRef/) | A reference to an earlier invoice, for credit notes, debit notes and prepayments. |
| [`OriginalInvoiceRefData`](https://docs.fatoority.com/kotlin/reference/api/OriginalInvoiceRefData/) | A reference to an earlier document. |
| [`OtherId`](https://docs.fatoority.com/kotlin/reference/api/OtherId/) | An identifier and its scheme, such as a commercial registration number. |
| [`OtherIdData`](https://docs.fatoority.com/kotlin/reference/api/OtherIdData/) | An identifier other than a VAT number. |
| [`Party`](https://docs.fatoority.com/kotlin/reference/api/Party/) | A seller or buyer. |
| [`PaymentMeans`](https://docs.fatoority.com/kotlin/reference/api/PaymentMeans/) | A payment method code with optional instructions and account. |
| [`PaymentMeansData`](https://docs.fatoority.com/kotlin/reference/api/PaymentMeansData/) | A means of payment. |
| [`TaxExemption`](https://docs.fatoority.com/kotlin/reference/api/TaxExemption/) | Why a line or VAT group is exempt or zero-rated. |
| [`TaxExemptionData`](https://docs.fatoority.com/kotlin/reference/api/TaxExemptionData/) | Why VAT does not apply to an amount. |
| [`VatBreakdown`](https://docs.fatoority.com/kotlin/reference/api/VatBreakdown/) | Taxable amount and VAT for one category and rate. |
| [`VatBreakdownData`](https://docs.fatoority.com/kotlin/reference/api/VatBreakdownData/) | The VAT for one category and rate. |
| [`VatId`](https://docs.fatoority.com/kotlin/reference/api/VatId/) | A VAT registration number. |

## Reading invoices

| Name | Description |
| --- | --- |
| [`FinalizedInvoice`](https://docs.fatoority.com/kotlin/reference/api/FinalizedInvoice/) | A built, unsigned invoice with calculated totals. |
| [`InvoiceData`](https://docs.fatoority.com/kotlin/reference/api/InvoiceData/) | The fields of an invoice. |
| [`InvoiceLineItem`](https://docs.fatoority.com/kotlin/reference/api/InvoiceLineItem/) | One invoice line with its calculated amounts. |
| [`InvoiceLineItemData`](https://docs.fatoority.com/kotlin/reference/api/InvoiceLineItemData/) | One line of an invoice. |
| [`InvoiceTotals`](https://docs.fatoority.com/kotlin/reference/api/InvoiceTotals/) | The document totals. |
| [`SignedInvoice`](https://docs.fatoority.com/kotlin/reference/api/SignedInvoice/) | A signed invoice: the exact signed XML with its hash, signature and QR payload. |

## Invoice codes

| Name | Description |
| --- | --- |
| [`AdjustmentKind`](https://docs.fatoority.com/kotlin/reference/api/AdjustmentKind/) | Whether a document-level adjustment is an allowance (discount) or a charge. |
| [`InvoiceFlag`](https://docs.fatoority.com/kotlin/reference/api/InvoiceFlag/) | Optional invoice flags, such as export or self-billed. |
| [`InvoiceSubType`](https://docs.fatoority.com/kotlin/reference/api/InvoiceSubType/) | Standard (B2B, cleared) or simplified (B2C, reported) invoice. |
| [`InvoiceTypeKind`](https://docs.fatoority.com/kotlin/reference/api/InvoiceTypeKind/) | Kind of invoice document (UNCL1001 type code). |
| [`VatCategory`](https://docs.fatoority.com/kotlin/reference/api/VatCategory/) | VAT category of a line, breakdown, or document-level adjustment. |

## Keys, certificates and CSRs

| Name | Description |
| --- | --- |
| [`Certificate`](https://docs.fatoority.com/kotlin/reference/api/Certificate/) | One X.509 certificate, such as a ZATCA CSID. |
| [`Csr`](https://docs.fatoority.com/kotlin/reference/api/Csr/) | A certificate signing request. |
| [`CsrProperties`](https://docs.fatoority.com/kotlin/reference/api/CsrProperties/) | The device and organization details that go into a certificate request. |
| [`PendingCsrSignature`](https://docs.fatoority.com/kotlin/reference/api/PendingCsrSignature/) | A CSR prepared for an external signer. |
| [`PublicKey`](https://docs.fatoority.com/kotlin/reference/api/PublicKey/) | A secp256k1 public key, from a certificate or for building a CSR for an external key. |
| [`SigningKey`](https://docs.fatoority.com/kotlin/reference/api/SigningKey/) | A secp256k1 private key. |

## Signing

| Name | Description |
| --- | --- |
| [`InvoiceSigner`](https://docs.fatoority.com/kotlin/reference/api/InvoiceSigner/) | Signs invoices with a certificate and its matching private key. |
| [`PendingInvoiceSignature`](https://docs.fatoority.com/kotlin/reference/api/PendingInvoiceSignature/) | An invoice prepared for an external signer. |
| [`PendingXmlSignature`](https://docs.fatoority.com/kotlin/reference/api/PendingXmlSignature/) | Invoice XML prepared for an external signer. |

## XML and validation

| Name | Description |
| --- | --- |
| [`IssuanceOutcome`](https://docs.fatoority.com/kotlin/reference/api/IssuanceOutcome/) | How the checks before issuance ended. |
| [`IssuanceReport`](https://docs.fatoority.com/kotlin/reference/api/IssuanceReport/) | Everything one run of the checks before issuance established, whether it passed or not. |
| [`LocallyValidatedInvoice`](https://docs.fatoority.com/kotlin/reference/api/LocallyValidatedInvoice/) | A signed invoice that passed the local checks before issuance, with its evidence. |
| [`Severity`](https://docs.fatoority.com/kotlin/reference/api/Severity/) | Severity of a validation finding. |
| [`ValidationLayer`](https://docs.fatoority.com/kotlin/reference/api/ValidationLayer/) | The validation layer that produced a finding. |
| [`ValidationLocationKind`](https://docs.fatoority.com/kotlin/reference/api/ValidationLocationKind/) | Which kind of location a finding carries. |
| [`Xml`](https://docs.fatoority.com/kotlin/reference/api/Xml/) | Validates, hashes and signs invoice XML text. |
| [`ZatcaFinding`](https://docs.fatoority.com/kotlin/reference/api/ZatcaFinding/) | One validation finding with its source assertion, when applicable. |
| [`ZatcaFindingData`](https://docs.fatoority.com/kotlin/reference/api/ZatcaFindingData/) | One validation finding with its source assertion, when applicable. |
| [`ZatcaRuleSource`](https://docs.fatoority.com/kotlin/reference/api/ZatcaRuleSource/) | Pinned upstream rule source of a business-rule stage. |
| [`ZatcaRuleSourceData`](https://docs.fatoority.com/kotlin/reference/api/ZatcaRuleSourceData/) | Pinned upstream rule source of a business-rule stage. |
| [`ZatcaStage`](https://docs.fatoority.com/kotlin/reference/api/ZatcaStage/) | A stage of the local ZATCA validation profile. |
| [`ZatcaStageReport`](https://docs.fatoority.com/kotlin/reference/api/ZatcaStageReport/) | Coverage and findings from one validation stage. |
| [`ZatcaStageReportData`](https://docs.fatoority.com/kotlin/reference/api/ZatcaStageReportData/) | Coverage and findings from one validation stage. |
| [`ZatcaStageStatus`](https://docs.fatoority.com/kotlin/reference/api/ZatcaStageStatus/) | Whether a stage ran and produced a complete result. |
| [`ZatcaValidationReport`](https://docs.fatoority.com/kotlin/reference/api/ZatcaValidationReport/) | Owned results of local ZATCA validation with explicit stage coverage. |
| [`ZatcaValidationOptions`](https://docs.fatoority.com/kotlin/reference/api/ZatcaValidationOptions/) | Options for `Xml.validateZatca`. |

## ZATCA API

| Name | Description |
| --- | --- |
| [`ClearanceStatus`](https://docs.fatoority.com/kotlin/reference/api/ClearanceStatus/) | `clearanceStatus` of a clearance response. |
| [`ClearedInvoice`](https://docs.fatoority.com/kotlin/reference/api/ClearedInvoice/) | The invoice that ZATCA returned for a clearance request, matched with the submitted one: the same content, with a new signature and QR code. |
| [`ComplianceCsid`](https://docs.fatoority.com/kotlin/reference/api/ComplianceCsid/) | Compliance credentials, used only for ZATCA's onboarding checks. |
| [`ComplianceRequest`](https://docs.fatoority.com/kotlin/reference/api/ComplianceRequest/) | Owned request and decoding context; contains credentials. |
| [`Config`](https://docs.fatoority.com/kotlin/reference/api/Config/) | Selects the ZATCA environment. |
| [`Environment`](https://docs.fatoority.com/kotlin/reference/api/Environment/) | ZATCA environment: sandbox, simulation or production. |
| [`InvoiceOperation`](https://docs.fatoority.com/kotlin/reference/api/InvoiceOperation/) | The kind of invoice request a response answers, which decides how to read it. |
| [`InvoiceOutcome`](https://docs.fatoority.com/kotlin/reference/api/InvoiceOutcome/) | Classification of a submission response. |
| [`InvoiceRequest`](https://docs.fatoority.com/kotlin/reference/api/InvoiceRequest/) | Owned request and decoding context; contains credentials. |
| [`MessageType`](https://docs.fatoority.com/kotlin/reference/api/MessageType/) | The `type` of a validation message. |
| [`ProductionCsid`](https://docs.fatoority.com/kotlin/reference/api/ProductionCsid/) | Production-type credentials, used for reporting and clearance. |
| [`ProductionRequest`](https://docs.fatoority.com/kotlin/reference/api/ProductionRequest/) | Owned request and decoding context; contains credentials. |
| [`RenewalRequest`](https://docs.fatoority.com/kotlin/reference/api/RenewalRequest/) | Owned request and decoding context; contains credentials. |
| [`ReportingStatus`](https://docs.fatoority.com/kotlin/reference/api/ReportingStatus/) | `reportingStatus` of a reporting response. |
| [`ValidationMessage`](https://docs.fatoority.com/kotlin/reference/api/ValidationMessage/) | One message in a ZATCA response. |
| [`ValidationMessageData`](https://docs.fatoority.com/kotlin/reference/api/ValidationMessageData/) | One message from ZATCA's checks. |
| [`ValidationResponse`](https://docs.fatoority.com/kotlin/reference/api/ValidationResponse/) | ZATCA's answer to a compliance, reporting or clearance request. |
| [`ValidationResults`](https://docs.fatoority.com/kotlin/reference/api/ValidationResults/) | The messages in a ZATCA response. |
| [`ValidationStatus`](https://docs.fatoority.com/kotlin/reference/api/ValidationStatus/) | Overall `validationResults.status`, or the `status` of one validation message. |
| [`ZatcaClient`](https://docs.fatoority.com/kotlin/reference/api/ZatcaClient/) | Sends onboarding, compliance, reporting and clearance requests to ZATCA. |
| [`ZatcaHttpResponse`](https://docs.fatoority.com/kotlin/reference/api/ZatcaHttpResponse/) | An HTTP response as it arrived, before it is decoded. |
| [`RenewalOutcome`](https://docs.fatoority.com/kotlin/reference/api/RenewalOutcome/) | What ZATCA returned for a renewal. |

## Errors

| Name | Description |
| --- | --- |
| [`ErrorKind`](https://docs.fatoority.com/kotlin/reference/api/ErrorKind/) | Category of a library failure; `code` is the stable numeric error code carried by `FatooraException.code`. |
| [`FatooraException`](https://docs.fatoority.com/kotlin/reference/api/FatooraException/) | Base class of every exception the library throws for a native failure. |
| [`InvalidInputException`](https://docs.fatoority.com/kotlin/reference/api/InvalidInputException/) | A caller-supplied value is malformed, out of range or does not fit the client (code 1). |
| [`ValidationException`](https://docs.fatoority.com/kotlin/reference/api/ValidationException/) | Input is well-formed but fails invoice, CSR, or schema validation rules (code 2). |
| [`IssuanceValidationException`](https://docs.fatoority.com/kotlin/reference/api/IssuanceValidationException/) | A signed invoice did not pass `SignedInvoice.validateForIssuance` (code 2). |
| [`ParseException`](https://docs.fatoority.com/kotlin/reference/api/ParseException/) | Structured input, such as a properties file or an API response body, could not be parsed (code 3). |
| [`ClearedInvoiceException`](https://docs.fatoority.com/kotlin/reference/api/ClearedInvoiceException/) | The cleared invoice in a response is unreadable or not the submitted one, or its signature could not be verified (code 3). |
| [`XmlException`](https://docs.fatoority.com/kotlin/reference/api/XmlException/) | XML could not be serialized, parsed, or processed (code 4). |
| [`CryptoException`](https://docs.fatoority.com/kotlin/reference/api/CryptoException/) | Key handling, signing, hashing, or certificate processing failed (code 5). |
| [`IoException`](https://docs.fatoority.com/kotlin/reference/api/IoException/) | A file or other I/O operation failed (code 6). |
| [`NetworkException`](https://docs.fatoority.com/kotlin/reference/api/NetworkException/) | The HTTP request or response transport failed (code 7). |
| [`UnauthorizedException`](https://docs.fatoority.com/kotlin/reference/api/UnauthorizedException/) | The ZATCA API rejected the supplied credentials (code 8). |
| [`InternalException`](https://docs.fatoority.com/kotlin/reference/api/InternalException/) | An internal invariant error, such as a consumed builder (code 9). |
| [`ApiException`](https://docs.fatoority.com/kotlin/reference/api/ApiException/) | The ZATCA API returned an error or non-accepted response (code 10). |
| [`ClearanceDisabledException`](https://docs.fatoority.com/kotlin/reference/api/ClearanceDisabledException/) | ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled (code 10). |

## Memory

| Name | Description |
| --- | --- |
| [`Bytes`](https://docs.fatoority.com/kotlin/reference/api/Bytes/) | Binary output owned by the library. |
| [`BytesList`](https://docs.fatoority.com/kotlin/reference/api/BytesList/) | A list of binary values. |
