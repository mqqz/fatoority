# Errors

Source: https://docs.fatoority.com/javascript/reference/errors/

Decide what to do from the **kind** of an error and its details. The message is for people
and its wording can change.

A failed invoice check is not always an error: ZATCA validation gives you a
[report](https://docs.fatoority.com/javascript/reference/invoice-validation/), so look at whether it is valid.

## Handle an error

```javascript
import { ErrorKind, FatooraError, ValidationError } from "fatoority";

function inspectError(error) {
  if (error instanceof ValidationError) {
    console.error("Rejected:", error.details);
  } else if (error instanceof FatooraError && error.kind === ErrorKind.Unauthorized) {
    console.error("Credentials rejected:", error.message);
  } else if (error instanceof FatooraError) {
    console.error(error.code, error.kind, error.message, error.details);
  } else {
    console.error(error);
  }
}
```

| Property | Value |
| --- | --- |
| `error.kind` | A string, such as `'Validation'` or `ErrorKind.Validation`; `null` for a code this version does not know |
| `error.code` | The number in the table below |
| `error.message` | A message for people |
| `error.details` | The [details](https://docs.fatoority.com/javascript/reference/errors/#details) as an object |
| `error.httpStatus` | The HTTP status, or `null` if no response came |
| `error.isUnsent`, `error.isTransient`, `error.shouldResendToConfirm` | [What happened to the request](https://docs.fatoority.com/javascript/reference/send-again/) |
| `error.outcome` | The `InvoiceOutcome` that [ZATCA gave](https://docs.fatoority.com/javascript/reference/api-client/#interpret-an-invoice-response) with the error, or `null` |
| `error.retryAfterMs` | How long the server asked to wait, in milliseconds, or `null` |
| `error.cause` | The error underneath, such as the one `fetch` threw |

A wrong argument can throw an ordinary `TypeError`, or a `RangeError` for an invoice counter
below 0 or above 2^64 - 1, or a number that cannot be an HTTP status. Neither is a
`FatooraError`. In tests,
`FatooraError.fromCode(code, message, { details })` creates the matching error.

When `fetch` fails or is cancelled, you get a `NetworkError`. `details.transient` is true,
unless your own `AbortSignal` cancelled the request. If it did so before the request was sent,
`error.isUnsent` is true. A timeout, from `timeoutMs` or
`AbortSignal.timeout`, counts as transient, and `error.cause.name` is `'TimeoutError'`.

## Kinds

| Code | Class | Meaning |
| --- | --- | --- |
| 1 | `InvalidInputError` | An argument, key, certificate or option is wrong, or the credentials belong to another environment |
| 2 | `ValidationError` | An invoice field is missing or wrong, or the XML breaks the schema |
| 3 | `ParseError` | Data could not be read, such as a response body or a properties file, or the cleared invoice is not usable |
| 4 | `XmlError` | The XML is malformed or could not be processed |
| 5 | `CryptoError` | Signing, hashing or reading a certificate failed |
| 6 | `IoError` | A file could not be read or written |
| 7 | `NetworkError` | The request failed or timed out |
| 8 | `UnauthorizedError` | ZATCA rejected the credentials, with HTTP 401. HTTP 403 is an API error, the last row |
| 9 | `InternalError` | A bug in the library. Please report it. Do not reuse the objects involved |
| 10 | `ApiError` | ZATCA responded with another error, such as HTTP 403, or did not accept the invoice |

All of them are subclasses of `FatooraError`. A code this version does not know is a plain
`FatooraError`. A problem with a [cleared invoice](https://docs.fatoority.com/javascript/reference/cleared-invoices/) is a `ClearedInvoiceError`, a subclass
of `ParseError` with a `reason` and a `field`. If ZATCA says that
[clearance is disabled](https://docs.fatoority.com/javascript/reference/clearance-disabled/), you get a `ClearanceDisabledError`, a subclass of `ApiError`.

## Details

The details always have a `type`. The types and fields below are stable. New ones can
appear in any version, so ignore what you do not know.

A missing or wrong invoice field looks like this:

```json
{
  "type": "invoice_validation",
  "issues": [
    {
      "field": "line_item_vat_amount",
      "kind": "mismatch",
      "line_item_index": 0,
      "supplied": "10",
      "expected": "0"
    }
  ]
}
```

`kind` is `missing`, `empty`, `invalid_format`, `out_of_range` or `mismatch`.
`line_item_index` starts at zero, and is null for a field of the invoice itself. Amounts are text, or null.
`missing` for `line_items` means that there are no lines, or that every line deducts an advance payment and none sells something.
`invalid_format` can mean that a text has a character that XML cannot have, such as the separator U+001D that a barcode scanner can send.
`seller` and `buyer` also stand for the name, the VAT number and every part of the address: `empty` for `seller` is a blank name.

`field` is one of these:

| Part of the invoice | `field` |
| --- | --- |
| Document | `id`, `uuid`, `issue_date_time`, `currency`, `previous_invoice_hash`, `invoice_counter`, `original_invoice_id`, `purchase_order_id`, `contract_id`, `payment_means_code`, `payment_instruction`, `payment_account`, `note`, `line_items` |
| Parties | `seller`, `buyer`, `seller_identifier`, `buyer_identifier` |
| Document allowance or charge | `invoice_level_discount`, `invoice_level_charge` |
| Amounts of the document | `prepaid_amount`, `payable_rounding_amount`, `tax_currency_amount` |
| VAT category or breakdown | `vat_category`, `vat_breakdown_rate`, `vat_breakdown_taxable_amount`, `vat_breakdown_tax_amount`, `tax_exemption` |
| Line | `line_item_id`, `line_item_description`, `line_item_document_reference_id`, `line_item_seller_identifier`, `line_item_buyer_identifier`, `line_item_standard_identifier`, `line_item_quantity`, `line_item_unit_code`, `line_item_allowance`, `line_item_charge` |
| Price of a line | `line_item_unit_price` (after the discount), `line_item_gross_price` (before it), `line_item_price_discount`, `line_item_price_base_quantity`, `line_item_price_base_quantity_unit_code` |
| Amounts of a line | `line_item_total_amount` (without VAT), `line_item_vat_rate`, `line_item_vat_amount`, `line_item_gross_amount` (with VAT) |

### Fields of each type

#### Invoice and XML

| Type | Fields |
| --- | --- |
| `invoice_validation` | `issues`: field, kind, item index, and the supplied and expected amount or invoice counter |
| `invoice_integrity` | `findings`: one finding, with its `code`, `severity`, `layer`, `message` and `location`. The signature, a digest or the QR code of a signed invoice does not belong to its content: `SIGNATURE_DIGEST` means that the XML changed after signing. |
| `invoice_too_large` | `limit`: `nodes`, `bytes`, `elements`, `depth`, `attributes`, `element_attributes` or `namespaces`; `max`: the largest value that the library takes; `diagnostics`. The invoice is [too large to write or sign](https://docs.fatoority.com/javascript/reference/invoice-signing/#size-limits). |
| `xml_serialize`, `signing_xml`, `signing_input` | `diagnostics` |
| `qr_value_too_long` | `tag`, `length`, `limit` (255 bytes) |
| `qr_encoded_too_long` | `length`, `limit` (700 encoded characters) |

#### Validation

| Type | Fields |
| --- | --- |
| `issuance_validation` | `findings`: every finding of the [strict check](https://docs.fatoority.com/javascript/reference/errors/#issuance-validation), with its `code`, `severity`, `layer`, `message` and `location`; `report`: the [issuance report](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance-report) |
| `schema_parse`, `schema_validation` | `diagnostics`: message, optional file, line, column, severity |
| `zatca_validation_execution` | `kind`, optional `stage`, `assertion_site`, `location`, `diagnostics`, and partial `report` |
| `invalid_xsd_path` | `path` |

#### API requests and responses

| Type | Fields |
| --- | --- |
| `api_response` | `http_status`: actual HTTP status; `body`: response text; `response`: complete parsed JSON or null |
| `api_not_accepted` | `http_status` or null, `outcome`: `rejected` or `unknown`, `response`: typed validation body |
| `api_clearance_disabled` | The same as `api_response`, with ZATCA's text in `message` of `response`. ZATCA says that [clearance is disabled](https://docs.fatoority.com/javascript/reference/clearance-disabled/). |
| `api_unauthorized` | `http_status`; `response`: timestamp, status, error, message |
| `api_server` | `http_status`; `response`: category, code, message |
| `api_response_read` | `http_status`, `message` for a failed response-body read |
| `api_response_too_large` | `http_status`; `limit` in bytes. See [client settings](https://docs.fatoority.com/javascript/reference/api-client/#client-settings). |
| `api_response_decode` | `http_status`, `body`, `message` for a malformed 2xx response |
| `api_response_encoding` | `http_status` for a 2xx response that is not UTF-8 text. An HTTP 208 for a clearance is a duplicate instead, whatever its body is. |
| `api_cleared_invoice` | `http_status` or null; `reason`: `not_clearance`, `unreadable_response`, `invalid_base64`, `invalid_text`, `invalid_xml`, `field_mismatch`, `invoice_hash_mismatch`, `missing_signature`, `invalid_signature`, `unsupported_signature`, `missing_qr_code` or `invalid_qr_code`; `field`: `uuid`, `id`, `issue_date_time`, `invoice_counter`, `seller` or `buyer` for `field_mismatch`, otherwise null; `message`. See [the cleared invoice](https://docs.fatoority.com/javascript/reference/cleared-invoices/). |
| `api_credentials_response_lost` | `http_status` or null; `message`. A request with an OTP, for first credentials or a renewal, got no complete response. `transient` and `resend_to_confirm` are false: [get a new OTP](https://docs.fatoority.com/javascript/reference/credentials/#renewal). |
| `api_renewal_response` | `http_status`; `reason`: `malformed_body`, `invalid_field` or `unexpected_disposition`; `field` or null. See [renewing credentials](https://docs.fatoority.com/javascript/reference/credentials/#renewal). |
| `client_state` | `reason`: `environment_mismatch`, `endpoint_mismatch`, `missing_request_id`, `invoice_not_simplified`, `invoice_not_standard` or `unsupported_language`; `diagnostics` with the message |
| `client_config` | `reason`: `invalid_timeout`, `invalid_connect_timeout`, `invalid_max_response_bytes`, `invalid_endpoint`, `insecure_endpoint`, `invalid_proxy`, `endpoint_variable` or `sandbox_only`. See [client settings](https://docs.fatoority.com/javascript/reference/api-client/#client-settings). |
| `submission_json` | `reason`: `malformed`, `invalid_invoice_encoding`, `uuid_mismatch` or `invoice_hash_mismatch`. See [the JSON that ZATCA receives](https://docs.fatoority.com/javascript/reference/xml/#submission-json). |

Errors from the API client (the `api_*` types, `network`, `invalid_response`, `http`,
`client_state` and `client_config`) also have three booleans, `transient`, `unsent` and `resend_to_confirm`, and
`retry_after_seconds` if the server asked to wait. They tell you
[what happened to the request](https://docs.fatoority.com/javascript/reference/send-again/). `transient` and `resend_to_confirm` are false for every
request [with an OTP](https://docs.fatoority.com/javascript/reference/credentials/#renewal) that left. `outcome` is `accepted`, `rejected`, `duplicate` or
`unknown` if the error has a readable response of ZATCA about the invoice, and missing otherwise.

The details are made for a log. The library does not add the credentials you sent. Of ZATCA's response:

- If a successful response should have had new credentials, its body is only `<redacted>`.
- In other responses, the fields `binarySecurityToken`, `secret`, `clearedInvoice` and `invoice` say `<redacted>`, also
  in JSON inside a text. So does any text that has an invoice as XML or Base64, or the token of a CSID, also in a
  repeated `Authorization` header.
- The rest is there as it came. It can name your customer, or repeat something else from your request.

For the response itself, [keep it](https://docs.fatoority.com/javascript/reference/stored-responses/#send).

#### CSRs, keys and certificates

| Type | Fields |
| --- | --- |
| `csr_validation` | `field` (such as `invoice_type`), `diagnostics` |
| `csr_decode` | `diagnostics`. A saved CSR could not be read. |
| `csr_extension` | `extension`, `diagnostics` |
| `der_encode` | `context`, `diagnostics` |
| `binary_security_token` | `reason`: `invalid_base64` for the token, or `invalid_nested_base64` for the text inside it. See [certificates from a token](https://docs.fatoority.com/javascript/reference/invoice-signing/#binary-security-token). |
| `missing_property` | `path`, `key` |
| `properties_parse` | `path`, `diagnostics` |

#### Files and single values

| Type | Fields |
| --- | --- |
| `io` | `path`, `diagnostics` |
| `missing_field` | `field` |
| `invalid_value` | `field`, `value` |
| `invalid_environment`, `invalid_country_code`, `invalid_currency_code`, `invalid_timestamp`, `invalid_issue_date` | `value` |

#### The other types

These types have only a message, in `diagnostics`:
`xml_parse`, `xpath`, `qr_xml`, `qr_invalid_field`, `signing`, `invalid_subject`, `invalid_san`,
`csr_request`, `csr_build`, `csr_signature`, `certificate`, `unsupported_key`, `key_decode`, `key_encode`,
`network`, `invalid_response`, and `http`.

These types have no other fields: `invalid_decimal`, `decimal_out_of_range`,
`missing_seller_vat`, `missing_seller_name`, `missing_buyer_id`
and `invalid_vat_format`.
A failure outside these cases has the type `binding_error`. If it is a mistake in the input of a request, it also has
`unsent`, which is true.

The location in a diagnostic can be missing or null.

### When the strict check fails

The [strict check](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance) of a signed invoice gives a validation error (code 2)
of the type `issuance_validation`. It is an
`IssuanceValidationError`, a subclass of `ValidationError`, with the
findings and the report as [objects](https://docs.fatoority.com/javascript/reference/invoice-validation/#findings), so you do not have to read them from the details:

```json
{
  "type": "issuance_validation",
  "findings": [
    {
      "assertion_site": null,
      "layer": "invoice_counter",
      "code": "ICV_MISMATCH",
      "severity": "error",
      "message": "Invoice counter is 42, but the chain position is 8",
      "location": {"field": "invoice_counter"}
    }
  ],
  "report": {
    "schema_version": 1,
    "outcome": "rejected",
    "profile_report": {"is_valid": true, "is_complete": true, "stages": []},
    "additional_findings": [{"code": "ICV_MISMATCH"}]
  }
}
```

`findings` also has the warnings, so look at `severity`. `report` is the whole
[issuance report](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance-report), shortened here. Its `profile_report` can be
valid, as in this example, because it does not cover the counter and the certificate.

If the check cannot finish, the error is the one below.

### When a check could not finish

A rejected or incomplete invoice in the ZATCA check gives you a report. You only get an error when the check itself
stops. Its details have the type `zatca_validation_execution`:

| Field | Meaning |
| --- | --- |
| `kind` | Why it stopped; see below |
| `stage` | The stage that stopped, such as `ksa`, or null |
| `assertion_site` | The rule being run, such as `ksa:142:BR-KSA-EN16931-11`, or null |
| `location` | Where in the XML, or null |
| `diagnostics` | One entry with the message |
| `report` | What was found before it stopped. Missing when the options were wrong. |

| `kind` | Error code |
| --- | --- |
| `invalid_xml` | 4 |
| `unsupported_xml`, `capacity_exceeded`, `invalid_context` | 1 |
| `rule_evaluation` | 2 |
| `schema` | 3 |
| `integrity` | 5 |

Never treat the report in an error as a finished check.
