# All types

Source: https://docs.fatoority.com/javascript/reference/api/

Every public type in the JavaScript package, grouped by task.

## Building invoices

| Name | Description |
| --- | --- |
| [`Address`](https://docs.fatoority.com/javascript/reference/api/Address/) | A postal address. |
| [`Adjustment`](https://docs.fatoority.com/javascript/reference/api/Adjustment/) | A discount or surcharge, as an amount or a percentage of a base. |
| [`AllowanceCharge`](https://docs.fatoority.com/javascript/reference/api/AllowanceCharge/) | A document-level discount or surcharge with its VAT category and rate. |
| [`ChainPosition`](https://docs.fatoority.com/javascript/reference/api/ChainPosition/) | The invoice counter and previous invoice hash that an invoice must have. |
| [`InvoiceBuilder`](https://docs.fatoority.com/javascript/reference/api/InvoiceBuilder/) | Collects invoice fields and lines, then calculates totals and VAT when you build. |
| [`InvoiceNote`](https://docs.fatoority.com/javascript/reference/api/InvoiceNote/) | A note and its language. |
| [`LineItemBuilder`](https://docs.fatoority.com/javascript/reference/api/LineItemBuilder/) | Builds one line with price bases, gross prices, allowances or charges. |
| [`OriginalInvoiceRef`](https://docs.fatoority.com/javascript/reference/api/OriginalInvoiceRef/) | A reference to an earlier invoice, for credit notes, debit notes and prepayments. |
| [`OtherId`](https://docs.fatoority.com/javascript/reference/api/OtherId/) | An identifier and its scheme, such as a commercial registration number. |
| [`Party`](https://docs.fatoority.com/javascript/reference/api/Party/) | A seller or buyer. |
| [`PaymentMeans`](https://docs.fatoority.com/javascript/reference/api/PaymentMeans/) | A payment method code with optional instructions and account. |
| [`TaxExemption`](https://docs.fatoority.com/javascript/reference/api/TaxExemption/) | Why a line or VAT group is exempt or zero-rated. |
| [`VatBreakdown`](https://docs.fatoority.com/javascript/reference/api/VatBreakdown/) | Taxable amount and VAT for one category and rate. |
| [`VatId`](https://docs.fatoority.com/javascript/reference/api/VatId/) | A VAT registration number. |

## Reading invoices

| Name | Description |
| --- | --- |
| [`FinalizedInvoice`](https://docs.fatoority.com/javascript/reference/api/FinalizedInvoice/) | A built, unsigned invoice with calculated totals. |
| [`InvoiceData`](https://docs.fatoority.com/javascript/reference/api/InvoiceData/) | The fields of an invoice. |
| [`InvoiceLineItem`](https://docs.fatoority.com/javascript/reference/api/InvoiceLineItem/) | One invoice line with its calculated amounts. |
| [`InvoiceTotals`](https://docs.fatoority.com/javascript/reference/api/InvoiceTotals/) | The document totals. |
| [`SignedInvoice`](https://docs.fatoority.com/javascript/reference/api/SignedInvoice/) | A signed invoice: the exact signed XML with its hash, signature and QR payload. |

## Invoice codes

| Name | Description |
| --- | --- |
| [`AdjustmentKind`](https://docs.fatoority.com/javascript/reference/api/AdjustmentKind/) | Whether a document-level adjustment is an allowance (discount) or a charge. |
| [`InvoiceFlag`](https://docs.fatoority.com/javascript/reference/api/InvoiceFlag/) | Optional invoice flags, such as export or self-billed. |
| [`InvoiceSubType`](https://docs.fatoority.com/javascript/reference/api/InvoiceSubType/) | Standard (B2B, cleared) or simplified (B2C, reported) invoice. |
| [`InvoiceTypeKind`](https://docs.fatoority.com/javascript/reference/api/InvoiceTypeKind/) | Kind of invoice document (UNCL1001 type code). |
| [`VatCategory`](https://docs.fatoority.com/javascript/reference/api/VatCategory/) | VAT category of a line, breakdown, or document-level adjustment. |

## Keys, certificates and CSRs

| Name | Description |
| --- | --- |
| [`Certificate`](https://docs.fatoority.com/javascript/reference/api/Certificate/) | One X.509 certificate, such as a ZATCA CSID. |
| [`Csr`](https://docs.fatoority.com/javascript/reference/api/Csr/) | A certificate signing request. |
| [`CsrProperties`](https://docs.fatoority.com/javascript/reference/api/CsrProperties/) | The device and organization details that go into a certificate request. |
| [`PendingCsrSignature`](https://docs.fatoority.com/javascript/reference/api/PendingCsrSignature/) | A CSR prepared for an external signer. |
| [`PublicKey`](https://docs.fatoority.com/javascript/reference/api/PublicKey/) | A secp256k1 public key, from a certificate or for building a CSR for an external key. |
| [`SigningKey`](https://docs.fatoority.com/javascript/reference/api/SigningKey/) | A secp256k1 private key. |

## Signing

| Name | Description |
| --- | --- |
| [`InvoiceSigner`](https://docs.fatoority.com/javascript/reference/api/InvoiceSigner/) | Signs invoices with a certificate and its matching private key. |
| [`PendingInvoiceSignature`](https://docs.fatoority.com/javascript/reference/api/PendingInvoiceSignature/) | An invoice prepared for an external signer. |
| [`PendingXmlSignature`](https://docs.fatoority.com/javascript/reference/api/PendingXmlSignature/) | Invoice XML prepared for an external signer. |

## XML and validation

| Name | Description |
| --- | --- |
| [`IssuanceOutcome`](https://docs.fatoority.com/javascript/reference/api/IssuanceOutcome/) | How the checks before issuance ended. |
| [`Severity`](https://docs.fatoority.com/javascript/reference/api/Severity/) | Severity of a validation finding. |
| [`ValidationLayer`](https://docs.fatoority.com/javascript/reference/api/ValidationLayer/) | The validation layer that produced a finding. |
| [`ValidationLocationKind`](https://docs.fatoority.com/javascript/reference/api/ValidationLocationKind/) | Which kind of location a finding carries. |
| [`ZatcaStage`](https://docs.fatoority.com/javascript/reference/api/ZatcaStage/) | A stage of the local ZATCA validation profile. |
| [`ZatcaStageStatus`](https://docs.fatoority.com/javascript/reference/api/ZatcaStageStatus/) | Whether a stage ran and produced a complete result. |
| [`IssuanceReport`](https://docs.fatoority.com/javascript/reference/api/IssuanceReport/) | Everything one run of `SignedInvoice.validateForIssuance` established, whether it passed or not. |
| [`LocallyValidatedInvoice`](https://docs.fatoority.com/javascript/reference/api/LocallyValidatedInvoice/) | A signed invoice that passed the local checks before issuance, with its evidence. |
| [`Xml`](https://docs.fatoority.com/javascript/reference/api/Xml/) | Validates, hashes and signs invoice XML text. |
| [`ZatcaFinding`](https://docs.fatoority.com/javascript/reference/api/ZatcaFinding/) | One validation finding. |
| [`ZatcaRuleSource`](https://docs.fatoority.com/javascript/reference/api/ZatcaRuleSource/) | Pinned upstream rule source of a business-rule stage. |
| [`ZatcaStageReport`](https://docs.fatoority.com/javascript/reference/api/ZatcaStageReport/) | Coverage and findings from one validation stage. |
| [`ZatcaValidationReport`](https://docs.fatoority.com/javascript/reference/api/ZatcaValidationReport/) | Results of local ZATCA validation with explicit stage coverage. |
| [`ZatcaFindingLocation`](https://docs.fatoority.com/javascript/reference/api/ZatcaFindingLocation/) | Where a finding points, discriminated by `kind`. |
| [`ZatcaValidationOptions`](https://docs.fatoority.com/javascript/reference/api/ZatcaValidationOptions/) | Context for the local ZATCA checks. |
| [`IssuanceValidationOptions`](https://docs.fatoority.com/javascript/reference/api/IssuanceValidationOptions/) | Options of the strict check before issuance. |

## ZATCA API

| Name | Description |
| --- | --- |
| [`ClearanceStatus`](https://docs.fatoority.com/javascript/reference/api/ClearanceStatus/) | `clearanceStatus` of a clearance response. |
| [`Environment`](https://docs.fatoority.com/javascript/reference/api/Environment/) | ZATCA environment: sandbox, simulation or production. |
| [`InvoiceOperation`](https://docs.fatoority.com/javascript/reference/api/InvoiceOperation/) | The kind of invoice request a response answers, which decides how to read it. |
| [`InvoiceOutcome`](https://docs.fatoority.com/javascript/reference/api/InvoiceOutcome/) | Classification of a submission response. |
| [`MessageType`](https://docs.fatoority.com/javascript/reference/api/MessageType/) | The `type` of a validation message. |
| [`ReportingStatus`](https://docs.fatoority.com/javascript/reference/api/ReportingStatus/) | `reportingStatus` of a reporting response. |
| [`ValidationStatus`](https://docs.fatoority.com/javascript/reference/api/ValidationStatus/) | Overall `validationResults.status`, or the `status` of one validation message. |
| [`ClearedInvoice`](https://docs.fatoority.com/javascript/reference/api/ClearedInvoice/) | The invoice that ZATCA returned for a clearance request, matched with the submitted one: the same content, with a new signature and QR code. |
| [`ComplianceCsid`](https://docs.fatoority.com/javascript/reference/api/ComplianceCsid/) | Compliance credentials, used only for ZATCA's onboarding checks. |
| [`ComplianceRequest`](https://docs.fatoority.com/javascript/reference/api/ComplianceRequest/) | Owned request and decoding context; contains credentials. |
| [`Config`](https://docs.fatoority.com/javascript/reference/api/Config/) | Selects the ZATCA environment. |
| [`InvoiceRequest`](https://docs.fatoority.com/javascript/reference/api/InvoiceRequest/) | Owned request and decoding context; contains credentials. |
| [`ProductionCsid`](https://docs.fatoority.com/javascript/reference/api/ProductionCsid/) | Production-type credentials, used for reporting and clearance. |
| [`ProductionRequest`](https://docs.fatoority.com/javascript/reference/api/ProductionRequest/) | Owned request and decoding context; contains credentials. |
| [`RenewalOutcome`](https://docs.fatoority.com/javascript/reference/api/RenewalOutcome/) | What ZATCA returned for a renewal, discriminated by `kind`. |
| [`RenewalRequest`](https://docs.fatoority.com/javascript/reference/api/RenewalRequest/) | Owned request and decoding context; contains credentials. |
| [`ValidationMessage`](https://docs.fatoority.com/javascript/reference/api/ValidationMessage/) | One message in a ZATCA response. |
| [`ValidationResponse`](https://docs.fatoority.com/javascript/reference/api/ValidationResponse/) | ZATCA's answer to a compliance, reporting or clearance request. |
| [`ValidationResults`](https://docs.fatoority.com/javascript/reference/api/ValidationResults/) | The messages in a ZATCA response. |
| [`ZatcaClient`](https://docs.fatoority.com/javascript/reference/api/ZatcaClient/) | Sends onboarding, compliance, reporting and clearance requests to ZATCA. |
| [`HttpResponse`](https://docs.fatoority.com/javascript/reference/api/HttpResponse/) | An HTTP response before it is decoded: as it arrived from `ZatcaClient.send`, or your own. |
| [`decodeRenewalResponse`](https://docs.fatoority.com/javascript/reference/api/decodeRenewalResponse/) | Decode the response to a renewal, for example one stored before a restart. |
| [`RequestOptions`](https://docs.fatoority.com/javascript/reference/api/RequestOptions/) | Options accepted by every request. |
| [`TransportOptions`](https://docs.fatoority.com/javascript/reference/api/TransportOptions/) | Options for sending a request. |
| [`ClientOptions`](https://docs.fatoority.com/javascript/reference/api/ClientOptions/) | Settings for a client. |
| [`sendPrepared`](https://docs.fatoority.com/javascript/reference/api/sendPrepared/) | Send a prepared request with your own `fetch` and decode the answer. |

## Errors

| Name | Description |
| --- | --- |
| [`ErrorKind`](https://docs.fatoority.com/javascript/reference/api/ErrorKind/) | Category of a library failure; each value is its own name. |
| [`FatooraErrorOptions`](https://docs.fatoority.com/javascript/reference/api/FatooraErrorOptions/) |  |
| [`FatooraError`](https://docs.fatoority.com/javascript/reference/api/FatooraError/) | Base class of every error the package throws for a library failure. |
| [`InvalidInputError`](https://docs.fatoority.com/javascript/reference/api/InvalidInputError/) | Code 1: a caller-supplied value is malformed, out of range or does not fit the client. |
| [`ValidationError`](https://docs.fatoority.com/javascript/reference/api/ValidationError/) | Code 2: input is well-formed but fails invoice, CSR or schema rules. |
| [`IssuanceValidationError`](https://docs.fatoority.com/javascript/reference/api/IssuanceValidationError/) | Thrown by `SignedInvoice.validateForIssuance` when a check found an error. |
| [`ParseError`](https://docs.fatoority.com/javascript/reference/api/ParseError/) | Code 3: structured input, such as a ZATCA API response body, could not be parsed. |
| [`ClearedInvoiceError`](https://docs.fatoority.com/javascript/reference/api/ClearedInvoiceError/) | The cleared invoice in a response is unreadable or not the submitted one, or its signature could not be verified. |
| [`XmlError`](https://docs.fatoority.com/javascript/reference/api/XmlError/) | Code 4: XML could not be serialized, parsed or processed. |
| [`CryptoError`](https://docs.fatoority.com/javascript/reference/api/CryptoError/) | Code 5: key handling, signing, hashing or certificate processing failed. |
| [`IoError`](https://docs.fatoority.com/javascript/reference/api/IoError/) | Code 6: an I/O operation failed. |
| [`NetworkError`](https://docs.fatoority.com/javascript/reference/api/NetworkError/) | Code 7: the HTTP request or response transport failed. |
| [`UnauthorizedError`](https://docs.fatoority.com/javascript/reference/api/UnauthorizedError/) | Code 8: the ZATCA API rejected the supplied credentials. |
| [`InternalError`](https://docs.fatoority.com/javascript/reference/api/InternalError/) | Code 9: an internal invariant error. |
| [`ApiError`](https://docs.fatoority.com/javascript/reference/api/ApiError/) | Code 10: the ZATCA API returned an error or non-accepted response. |
| [`ClearanceDisabledError`](https://docs.fatoority.com/javascript/reference/api/ClearanceDisabledError/) | ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled. |

## Memory

| Name | Description |
| --- | --- |
| [`Bytes`](https://docs.fatoority.com/javascript/reference/api/Bytes/) | Binary output owned by the library. |
| [`BytesList`](https://docs.fatoority.com/javascript/reference/api/BytesList/) | A list of binary values. |
