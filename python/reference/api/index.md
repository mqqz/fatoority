# All types

Source: https://docs.fatoority.com/python/reference/api/

Every public type in the Python package, grouped by task.

## Building invoices

| Name | Description |
| --- | --- |
| [`Address`](https://docs.fatoority.com/python/reference/api/Address/) | A postal address. |
| [`Adjustment`](https://docs.fatoority.com/python/reference/api/Adjustment/) | An allowance or charge, on the document or on a line. |
| [`ChainPosition`](https://docs.fatoority.com/python/reference/api/ChainPosition/) | The invoice counter (ICV) and previous invoice hash (PIH) that an invoice must have. |
| [`Identifier`](https://docs.fatoority.com/python/reference/api/Identifier/) | An identifier and its optional scheme (`schemeID`), such as `Identifier("7003339333", "CRN")`. |
| [`InvoiceBuilder`](https://docs.fatoority.com/python/reference/api/InvoiceBuilder/) | Builds an invoice. |
| [`InvoiceNote`](https://docs.fatoority.com/python/reference/api/InvoiceNote/) | An invoice note; `language_id` is `None` when the note has no language. |
| [`LineItemBuilder`](https://docs.fatoority.com/python/reference/api/LineItemBuilder/) | Builds one line item for `InvoiceBuilder.add_item`-style use; setters chain. |
| [`OriginalInvoiceRef`](https://docs.fatoority.com/python/reference/api/OriginalInvoiceRef/) | A reference to another document: the billing reference of a credit or debit note, or a line's document reference (a prepayment invoice). |
| [`Party`](https://docs.fatoority.com/python/reference/api/Party/) | A seller or buyer. |
| [`PaymentMeans`](https://docs.fatoority.com/python/reference/api/PaymentMeans/) | A payment means: the UNTDID 4461 `code` (`"10"` cash, `"30"` credit transfer, ...), instruction notes, and an optional payee account. |
| [`TaxExemption`](https://docs.fatoority.com/python/reference/api/TaxExemption/) | Why a line or VAT group is exempt or zero-rated. |
| [`VatBreakdown`](https://docs.fatoority.com/python/reference/api/VatBreakdown/) | Taxable amount and VAT for one category and rate. |

## Reading invoices

| Name | Description |
| --- | --- |
| [`FinalizedInvoice`](https://docs.fatoority.com/python/reference/api/FinalizedInvoice/) | A built, unsigned invoice with calculated totals. |
| [`InvoiceLineItem`](https://docs.fatoority.com/python/reference/api/InvoiceLineItem/) | A line item, as read from an invoice or added with `InvoiceBuilder.add_item`. |
| [`InvoiceTotals`](https://docs.fatoority.com/python/reference/api/InvoiceTotals/) | The document totals. |
| [`SignedInvoice`](https://docs.fatoority.com/python/reference/api/SignedInvoice/) | A signed invoice: the exact signed XML with its hash, signature and QR payload. |

## Invoice codes

| Name | Description |
| --- | --- |
| [`InvoiceFlag`](https://docs.fatoority.com/python/reference/api/InvoiceFlag/) | Optional invoice flags, such as export or self-billed. |
| [`InvoiceSubType`](https://docs.fatoority.com/python/reference/api/InvoiceSubType/) | Standard (B2B) or simplified (B2C). |
| [`InvoiceTypeKind`](https://docs.fatoority.com/python/reference/api/InvoiceTypeKind/) | Tax invoice, prepayment, credit note or debit note. |
| [`VatCategory`](https://docs.fatoority.com/python/reference/api/VatCategory/) | VAT category of a line or adjustment. |

## Keys, certificates and CSRs

| Name | Description |
| --- | --- |
| [`Certificate`](https://docs.fatoority.com/python/reference/api/Certificate/) | One X.509 certificate, such as a ZATCA CSID. |
| [`Csr`](https://docs.fatoority.com/python/reference/api/Csr/) | A certificate signing request. |
| [`CsrProperties`](https://docs.fatoority.com/python/reference/api/CsrProperties/) | The subject and extension fields of a ZATCA CSR (all keyword-only). |
| [`PendingCsrSignature`](https://docs.fatoority.com/python/reference/api/PendingCsrSignature/) | A certificate request waiting for an external signature. |
| [`PublicKey`](https://docs.fatoority.com/python/reference/api/PublicKey/) | A secp256k1 public key, from a certificate or for building a CSR for a key held in an HSM or KMS. |
| [`SigningKey`](https://docs.fatoority.com/python/reference/api/SigningKey/) | A secp256k1 private key. |

## Signing

| Name | Description |
| --- | --- |
| [`InvoiceSigner`](https://docs.fatoority.com/python/reference/api/InvoiceSigner/) | Signs invoices with a certificate and its private key. |
| [`PendingInvoiceSignature`](https://docs.fatoority.com/python/reference/api/PendingInvoiceSignature/) | An invoice waiting for an external signature. |
| [`PendingXmlSignature`](https://docs.fatoority.com/python/reference/api/PendingXmlSignature/) | Invoice XML waiting for an external signature. |
| [`begin_signing_xml`](https://docs.fatoority.com/python/reference/api/begin_signing_xml/) | Prepare invoice XML for an external signer (HSM, KMS, ...). |
| [`begin_signing_xml_at`](https://docs.fatoority.com/python/reference/api/begin_signing_xml_at/) | `begin_signing_xml` at a time that you give: see `FinalizedInvoice.sign_at`. |

## XML and validation

| Name | Description |
| --- | --- |
| [`IssuanceOutcome`](https://docs.fatoority.com/python/reference/api/IssuanceOutcome/) | How `SignedInvoice.validate_for_issuance` ended. |
| [`IssuanceReport`](https://docs.fatoority.com/python/reference/api/IssuanceReport/) | Everything one run of `SignedInvoice.validate_for_issuance` established. |
| [`LocallyValidatedInvoice`](https://docs.fatoority.com/python/reference/api/LocallyValidatedInvoice/) | A signed invoice that passed `SignedInvoice.validate_for_issuance`, with its evidence. |
| [`Severity`](https://docs.fatoority.com/python/reference/api/Severity/) | Whether a finding is a warning or an error. |
| [`ValidationLayer`](https://docs.fatoority.com/python/reference/api/ValidationLayer/) | Which kind of check produced a finding. |
| [`ValidationLocation`](https://docs.fatoority.com/python/reference/api/ValidationLocation/) | Where a finding applies: a model field path, an XPath, or XML line/column. |
| [`ValidationLocationKind`](https://docs.fatoority.com/python/reference/api/ValidationLocationKind/) | How a finding's location is expressed. |
| [`ZatcaFinding`](https://docs.fatoority.com/python/reference/api/ZatcaFinding/) | One rule finding. |
| [`ZatcaReport`](https://docs.fatoority.com/python/reference/api/ZatcaReport/) | Local ZATCA validation report (`validate_zatca`). |
| [`ZatcaRuleSource`](https://docs.fatoority.com/python/reference/api/ZatcaRuleSource/) | The bundled stylesheet a business-rule stage ran, with its SHA-256. |
| [`ZatcaStage`](https://docs.fatoority.com/python/reference/api/ZatcaStage/) | Validation stage, in execution order. |
| [`ZatcaStageReport`](https://docs.fatoority.com/python/reference/api/ZatcaStageReport/) | Result of one validation stage. |
| [`ZatcaStageStatus`](https://docs.fatoority.com/python/reference/api/ZatcaStageStatus/) | How far a validation stage got. |
| [`compute_invoice_hash`](https://docs.fatoority.com/python/reference/api/compute_invoice_hash/) | Calculate the base64 invoice hash of invoice XML, signed or not. |
| [`hash_xml`](https://docs.fatoority.com/python/reference/api/hash_xml/) | Deprecated: renamed to `compute_invoice_hash`. |
| [`validate_xml`](https://docs.fatoority.com/python/reference/api/validate_xml/) | Validate the invoice against the bundled UBL XSD; `True` or raises. |
| [`validate_zatca`](https://docs.fatoority.com/python/reference/api/validate_zatca/) | Run the full local ZATCA validation profile and return a `ZatcaReport`. |

## ZATCA API

| Name | Description |
| --- | --- |
| [`AsyncZatcaClient`](https://docs.fatoority.com/python/reference/api/AsyncZatcaClient/) | Asynchronous ZATCA gateway client for `asyncio`. |
| [`ClearanceStatus`](https://docs.fatoority.com/python/reference/api/ClearanceStatus/) | `clearanceStatus` of a clearance response. |
| [`ClearedInvoice`](https://docs.fatoority.com/python/reference/api/ClearedInvoice/) | The invoice that ZATCA returned for a clearance request, matched with the submitted one. |
| [`ComplianceCsid`](https://docs.fatoority.com/python/reference/api/ComplianceCsid/) | Compliance CSID credentials, returned by `ZatcaClient.request_compliance_csid` and, for most renewals, in `ComplianceRequired`. |
| [`ComplianceRequired`](https://docs.fatoority.com/python/reference/api/ComplianceRequired/) | A renewal whose new certificate must pass the compliance checks first. |
| [`ComplianceRequest`](https://docs.fatoority.com/python/reference/api/ComplianceRequest/) | A prepared request for compliance credentials. |
| [`Config`](https://docs.fatoority.com/python/reference/api/Config/) | Selects the ZATCA environment. |
| [`Environment`](https://docs.fatoority.com/python/reference/api/Environment/) | ZATCA environment: sandbox, simulation or production. |
| [`HttpResponse`](https://docs.fatoority.com/python/reference/api/HttpResponse/) | An HTTP response before it is decoded: as it arrived from `ZatcaClient.send`, or your own. |
| [`InvoiceOperation`](https://docs.fatoority.com/python/reference/api/InvoiceOperation/) | The kind of invoice request a response answers, which decides how to read it. |
| [`InvoiceOutcome`](https://docs.fatoority.com/python/reference/api/InvoiceOutcome/) | Outcome of the invoked operation; compliance acceptance only means the check passed. |
| [`InvoiceRequest`](https://docs.fatoority.com/python/reference/api/InvoiceRequest/) | A prepared reporting, clearance or compliance request. |
| [`MessageType`](https://docs.fatoority.com/python/reference/api/MessageType/) | The `type` of a validation message. |
| [`PreparedRequest`](https://docs.fatoority.com/python/reference/api/PreparedRequest/) | A request from one of the `prepare_` methods, for `ZatcaClient.send`. |
| [`ProductionCsid`](https://docs.fatoority.com/python/reference/api/ProductionCsid/) | Production CSID credentials, returned by `ZatcaClient.request_production_csid`. |
| [`ProductionRequest`](https://docs.fatoority.com/python/reference/api/ProductionRequest/) | A prepared request for production credentials. |
| [`RenewalOutcome`](https://docs.fatoority.com/python/reference/api/RenewalOutcome/) | What ZATCA returned for `ZatcaClient.renew_csid`. |
| [`RenewalRequest`](https://docs.fatoority.com/python/reference/api/RenewalRequest/) | A prepared renewal. |
| [`Renewed`](https://docs.fatoority.com/python/reference/api/Renewed/) | A complete renewal: `credentials` are the new production credentials. |
| [`ReportingStatus`](https://docs.fatoority.com/python/reference/api/ReportingStatus/) | `reportingStatus` of a reporting response. |
| [`ValidationMessage`](https://docs.fatoority.com/python/reference/api/ValidationMessage/) | One message in a ZATCA response. |
| [`ValidationResponse`](https://docs.fatoority.com/python/reference/api/ValidationResponse/) | ZATCA's answer to a compliance, reporting or clearance request. |
| [`ValidationResults`](https://docs.fatoority.com/python/reference/api/ValidationResults/) | The messages in a ZATCA response. |
| [`ValidationStatus`](https://docs.fatoority.com/python/reference/api/ValidationStatus/) | Overall `validationResults.status`, or the `status` of one validation message. |
| [`ZatcaClient`](https://docs.fatoority.com/python/reference/api/ZatcaClient/) | Blocking ZATCA gateway client. |
| [`decode_renewal_response`](https://docs.fatoority.com/python/reference/api/decode_renewal_response/) | Decode the response to a renewal, for example one stored before a restart. |

## Errors

| Name | Description |
| --- | --- |
| [`ApiError`](https://docs.fatoority.com/python/reference/api/ApiError/) | The ZATCA API returned an error or non-accepted response (code 10). |
| [`ClearanceDisabledError`](https://docs.fatoority.com/python/reference/api/ClearanceDisabledError/) | ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled (code 10). |
| [`ClearedInvoiceError`](https://docs.fatoority.com/python/reference/api/ClearedInvoiceError/) | The cleared invoice in a response is unreadable or not the submitted one, or its signature could not be verified (code 3). |
| [`CryptoError`](https://docs.fatoority.com/python/reference/api/CryptoError/) | Key handling, signing, hashing or certificate processing failed (code 5). |
| [`ErrorKind`](https://docs.fatoority.com/python/reference/api/ErrorKind/) | Category of a library failure; each value is the stable numeric error code. |
| [`FatooraError`](https://docs.fatoority.com/python/reference/api/FatooraError/) | Base class of every error the fatoora bindings raise for a library failure. |
| [`InternalError`](https://docs.fatoority.com/python/reference/api/InternalError/) | An internal invariant error (code 9). |
| [`InvalidInputError`](https://docs.fatoority.com/python/reference/api/InvalidInputError/) | A caller-supplied value is malformed, out of range or does not fit the client (code 1). |
| [`IoError`](https://docs.fatoority.com/python/reference/api/IoError/) | A file or other I/O operation failed (code 6). |
| [`IssuanceValidationError`](https://docs.fatoority.com/python/reference/api/IssuanceValidationError/) | A signed invoice did not pass `SignedInvoice.validate_for_issuance` (code 2). |
| [`NetworkError`](https://docs.fatoority.com/python/reference/api/NetworkError/) | The HTTP request or response transport failed (code 7). |
| [`ParseError`](https://docs.fatoority.com/python/reference/api/ParseError/) | Structured input, such as an API response body, could not be parsed (code 3). |
| [`UnauthorizedError`](https://docs.fatoority.com/python/reference/api/UnauthorizedError/) | The ZATCA API rejected the supplied credentials (code 8). |
| [`ValidationError`](https://docs.fatoority.com/python/reference/api/ValidationError/) | Input is well-formed but fails invoice, CSR or schema rules (code 2). |
| [`XmlError`](https://docs.fatoority.com/python/reference/api/XmlError/) | XML could not be serialized, parsed or processed (code 4). |
