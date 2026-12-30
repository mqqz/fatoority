---
title: Error Codes and Exceptions
description: Handle fatoority errors in {{ language }} by kind, and read the structured details of a failed validation or a rejected request.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Errors

Decide what to do from the **kind** of an error and its details. The message is for people
and its wording can change.

A failed invoice check is not always an error: ZATCA validation gives you a
[report](invoice-validation.md), so look at whether it is valid.

## Handle an error

=== "Rust"

    Each module returns its own error type: `InvoiceError`, `CsrError`, `CertificateError`,
    `SigningError`, `QrCodeError`, `InvoiceXmlError`, `ParseError`, `XmlValidationError`,
    `ZatcaValidationError`, `IssuanceValidationError`, `ZatcaError` and `DecimalError`. All of them convert into
    `fatoora_core::Error` with `?`, which keeps the original error.

    ```rust
    use fatoora_core::{Error, ErrorKind};
    use fatoora_core::invoice::{InvoiceError, InvoiceBuilder};

    fn build(builder: InvoiceBuilder) -> Result<(), Error> {
        let _invoice = builder.build()?;
        Ok(())
    }

    fn inspect(error: &Error) {
        if let Error::Invoice(InvoiceError::Validation(validation)) = error {
            for issue in validation.issues() {
                eprintln!("{:?}: {:?}", issue.field(), issue.kind());
            }
        }
        if error.kind() == ErrorKind::Validation {
            eprintln!("{}", error.details_json());
        }
    }
    ```

    | Call | Gives you |
    | --- | --- |
    | `error.kind()` | The `ErrorKind` |
    | `error.details_json()` | The [details](#details) as JSON |
    | `error.to_string()` | A message for people |

    `Error::Api` holds the `ZatcaError`. Its `http_status()`, `is_unsent()`, `is_transient()`,
    `should_resend_to_confirm()` and `retry_after()` tell you [what happened to the request](send-again.md),
    and `outcome()` what [ZATCA decided](api-client.md#interpret-an-invoice-response), if the error has its response.

    | `ZatcaError` | Meaning |
    | --- | --- |
    | `Http`, `ClientConfig`, `ClientState` | The request or the client could not be made. `ClientState` has a `ClientStateProblem`, such as `EnvironmentMismatch`. |
    | `ConnectFailed` | No connection, so nothing was sent |
    | `NetworkError` | No response. ZATCA may have the request. |
    | `ResponseRead`, `ResponseTooLarge` | The response broke off, or is over the limit |
    | `CredentialsResponseLost` | No complete response to a request with an OTP. [Get a new OTP](credentials.md#renewal): the same request cannot be sent again. |
    | `ResponseEncoding` | A successful response that is not UTF-8 text |
    | `ResponseDecode`, `RenewalResponse` | A successful response without a usable result |
    | `Response`, `Unauthorized`, `ServerError` | An HTTP error. Look at `http_status()`: 401 and 403 for credentials, 429 for too many requests, 5xx for the server. |
    | `ClearanceDisabled` | ZATCA says that clearance is disabled. You can [report the same standard invoice](clearance-disabled.md). |
    | `ClearedInvoice` | The [cleared invoice](cleared-invoices.md) is unreadable or not yours, or its signature is not verified. It does not mean that ZATCA rejected the invoice. The `problem` says why, and `http_status` is `None` if you checked the signature. |
    | `NotAccepted` | From `ensure_accepted()`: ZATCA did not accept the invoice |

    The error enums are `#[non_exhaustive]`, so a `match` needs a `_` arm. A `Diagnostic` inside
    an error has a `message()` and, when known, `file()`, `line()`, `column()` and `severity()`.

=== "Python"

    ```python
    from fatoora import InvoiceBuilder, InvoiceSubType, InvoiceTypeKind
    from fatoora import ValidationError

    builder = InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED)
    try:
        builder.build()
    except ValidationError as error:
        for issue in error.details.get("issues", []):
            print(issue["field"], issue["kind"])
    ```

    | Property | Value |
    | --- | --- |
    | `error.kind` | An `ErrorKind`, such as `ErrorKind.VALIDATION`; `None` for a code this version does not know |
    | `error.code` | The number in the table below |
    | `error.message`, `str(error)` | A message for people |
    | `error.details` | The [details](#details) as a `dict` |
    | `error.http_status` | The HTTP status, or `None` if no response came |
    | `error.is_unsent`, `error.is_transient`, `error.should_resend_to_confirm` | [What happened to the request](send-again.md) |
    | `error.outcome` | The `InvoiceOutcome` that [ZATCA gave](api-client.md#interpret-an-invoice-response) with the error, or `None` |
    | `error.retry_after` | How long the server asked to wait, as a `timedelta`, or `None` |

    `InvalidInputError` is also a `ValueError`, and `IoError` is also an `OSError`. A wrong
    argument can raise an ordinary `TypeError` or `ValueError` before the library runs. In tests,
    `FatooraError.from_code(code, message, details)` creates the matching error.

=== "JavaScript"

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
    | `error.details` | The [details](#details) as an object |
    | `error.httpStatus` | The HTTP status, or `null` if no response came |
    | `error.isUnsent`, `error.isTransient`, `error.shouldResendToConfirm` | [What happened to the request](send-again.md) |
    | `error.outcome` | The `InvoiceOutcome` that [ZATCA gave](api-client.md#interpret-an-invoice-response) with the error, or `null` |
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

=== "C#"

    ```csharp
    try
    {
        using var key = SigningKey.FromPem(pem);
    }
    catch (UnauthorizedException error)
    {
        Console.Error.WriteLine("Credentials rejected: " + error.Message);
    }
    catch (FatooraException error)
    {
        Console.Error.WriteLine($"{error.Kind} ({error.Code}): {error.Message}");
        Console.Error.WriteLine(error.DetailsJson);
    }
    ```

    | Property | Value |
    | --- | --- |
    | `Kind` | An `ErrorKind`, such as `ErrorKind.Validation`; `null` for a code this version does not know |
    | `Code` | The number in the table below |
    | `Message` | A message for people |
    | `DetailsJson` | The [details](#details) as JSON |
    | `HttpStatus` | The HTTP status, or `null` if no response came |
    | `IsUnsent`, `IsTransient`, `ShouldResendToConfirm` | [What happened to the request](send-again.md) |
    | `Outcome` | The `InvoiceOutcome` that [ZATCA gave](api-client.md#interpret-an-invoice-response) with the error, or `null` |
    | `RetryAfter` | How long the server asked to wait, as a `TimeSpan`, or `null` |

    There is nothing to dispose. If you also import `System.Xml` or
    `System.ComponentModel.DataAnnotations`, write `Fatoora.XmlException` and
    `Fatoora.ValidationException` in full. In tests,
    `FatooraException.FromCode(code, message, detailsJson)` creates the matching exception.

    Using an object after `Dispose()` throws `ObjectDisposedException`.

=== "Kotlin"

    ```kotlin
    --8<-- "bindings/kotlin/examples/SdkExamples.kt:errors"
    ```

    | Property | Value |
    | --- | --- |
    | `kind` | An `ErrorKind`, such as `ErrorKind.Validation`; `null` for a code this version does not know |
    | `code` | The number in the table below |
    | `message` | A message for people |
    | `detailsJson` | The [details](#details) as JSON |
    | `httpStatus` | The HTTP status, or `null` if no response came |
    | `isUnsent`, `isTransient`, `shouldResendToConfirm` | [What happened to the request](send-again.md) |
    | `outcome` | The `InvoiceOutcome` that [ZATCA gave](api-client.md#interpret-an-invoice-response) with the error, or `null` |
    | `retryAfter` | How long the server asked to wait, as a `java.time.Duration`, or `null` |

    There is nothing to close. Using an object after `close()` throws `IllegalStateException`. In
    tests, `FatooraException.fromCode(code, message, detailsJson)` creates the matching exception.

=== "Java"

    ```java
    --8<-- "bindings/kotlin/examples/JavaExamples.java:errors"
    ```

    | Method | Returns |
    | --- | --- |
    | `getKind()` | An `ErrorKind`, such as `ErrorKind.Validation`; `null` for a code this version does not know |
    | `getCode()` | The number in the table below |
    | `getMessage()` | A message for people |
    | `getDetailsJson()` | The [details](#details) as JSON |
    | `getHttpStatus()` | The HTTP status, or `null` if no response came |
    | `isUnsent()`, `isTransient()`, `shouldResendToConfirm()` | [What happened to the request](send-again.md) |
    | `getOutcome()` | The `InvoiceOutcome` that [ZATCA gave](api-client.md#interpret-an-invoice-response) with the error, or `null` |
    | `getRetryAfter()` | How long the server asked to wait, as a `Duration`, or `null` |

    There is nothing to close. Using an object after `close()` throws `IllegalStateException`.

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/validation.dart:errors"
    ```

    | Property | Value |
    | --- | --- |
    | `kind` | An `ErrorKind`, such as `ErrorKind.validation`; `null` for a code this version does not know |
    | `code` | The number in the table below |
    | `message` | A message for people |
    | `details` | The [details](#details) as a `Map` that cannot be changed |
    | `httpStatus` | The HTTP status, or `null` if no response came |
    | `isUnsent`, `isTransient`, `shouldResendToConfirm` | [What happened to the request](send-again.md) |
    | `outcome` | The `InvoiceOutcome` that [ZATCA gave](api-client.md#interpret-an-invoice-response) with the error, or `null` |
    | `retryAfter` | How long the server asked to wait, as a `Duration`, or `null` |

    Exceptions are plain data, so they can cross isolates. Mistakes in the code throw Dart's own
    errors: `ArgumentError` or `RangeError` for a value that cannot be used, and `StateError` for an
    object used after `dispose()`.

=== "C"

    ```c
    FatooraError *error = NULL;
    FatooraStatus status = fatoora_xml_validate(xml, &valid, &error);
    if (status != FATOORA_OK) {
        fprintf(stderr, "%d: %s\n", (int)status, fatoora_error_message(error));
        fprintf(stderr, "%s\n", fatoora_error_details_json(error));
    }
    fatoora_error_free(error);
    ```

    | Function | Returns |
    | --- | --- |
    | `fatoora_error_code(error)` | The `FatooraStatus` in the table below |
    | `fatoora_error_message(error)` | A message for people |
    | `fatoora_error_details_json(error)` | The [details](#details) as JSON |
    | `fatoora_error_http_status(error)` | The HTTP status, or 0 if no response came |
    | `fatoora_error_is_unsent(error)`, `fatoora_error_is_transient(error)`, `fatoora_error_should_resend_to_confirm(error)` | [What happened to the request](send-again.md) |
    | `fatoora_error_outcome(error, &outcome)` | True, and the `FatooraInvoiceOutcome` that [ZATCA gave](api-client.md#interpret-an-invoice-response) with the error; false if it gave none |
    | `fatoora_error_retry_after_seconds(error, &seconds)` | Whether the server asked to wait, and for how long |
    | `fatoora_error_is_clearance_disabled(error)` | Whether ZATCA said that [clearance is disabled](clearance-disabled.md) |

    The two strings belong to the error, so copy them before `fatoora_error_free`. Pass `NULL`
    instead of `&error` when the status is enough. Free an old error before you use its variable
    again. Freeing `NULL` is safe.

## Kinds

{% set kinds = [('InvalidInput', 'An argument, key, certificate or option is wrong, or the credentials belong to another environment'), ('Validation', 'An invoice field is missing or wrong, or the XML breaks the schema'), ('Parse', 'Data could not be read, such as a response body or a properties file, or the cleared invoice is not usable'), ('Xml', 'The XML is malformed or could not be processed'), ('Crypto', 'Signing, hashing or reading a certificate failed'), ('Io', 'A file could not be read or written'), ('Network', 'The request failed or timed out'), ('Unauthorized', 'ZATCA rejected the credentials, with HTTP 401. HTTP 403 is an API error, the last row'), ('Internal', 'A bug in the library. Please report it. Do not reuse the objects involved'), ('Api', 'ZATCA responded with another error, such as HTTP 403, or did not accept the invoice')] %}
{% if slug == "c" %}
| Code | Status | Meaning |
{% elif slug == "rust" %}
| Code | `ErrorKind` | Meaning |
{% elif slug in ("python", "javascript") %}
| Code | Class | Meaning |
{% else %}
| Code | Exception | Meaning |
{% endif %}
| --- | --- | --- |
{% for kind, meaning in kinds %}
{% if slug == "c" %}
| {{ loop.index }} | `FATOORA_{{ "INVALID_INPUT" if kind == "InvalidInput" else kind.upper() }}` | {{ meaning }} |
{% elif slug == "rust" %}
| {{ loop.index }} | `ErrorKind::{{ kind }}` | {{ meaning }} |
{% elif slug in ("python", "javascript") %}
| {{ loop.index }} | `{{ kind }}Error` | {{ meaning }} |
{% else %}
| {{ loop.index }} | `{{ kind }}Exception` | {{ meaning }} |
{% endif %}
{% endfor %}

{% if slug in ("python", "javascript") %}
All of them are subclasses of `FatooraError`. A code this version does not know is a plain
`FatooraError`. A problem with a [cleared invoice](cleared-invoices.md) is a `ClearedInvoiceError`, a subclass
of `ParseError` with a `reason` and a `field`. If ZATCA says that
[clearance is disabled](clearance-disabled.md), you get a `ClearanceDisabledError`, a subclass of `ApiError`.
{% elif slug == "c" %}
`FATOORA_OK` is zero.
{% elif slug != "rust" %}
All of them are subclasses of `FatooraException`. A code this version does not know is a plain
`FatooraException`. A problem with a [cleared invoice](cleared-invoices.md) is a `ClearedInvoiceException`, a
subclass of `ParseException` with a `{{ {"csharp": "Reason", "java": "getReason()"}.get(slug, "reason") }}` and a `{{ {"csharp": "Field", "java": "getField()"}.get(slug, "field") }}`. If ZATCA says that
[clearance is disabled](clearance-disabled.md), you get a `ClearanceDisabledException`, a subclass of `ApiException`.
{% endif %}

## Details

The details always have a `type`. The types and fields below are stable. New ones can
appear in any version, so ignore what you do not know.
{% if slug == "rust" %}
For an error of the API client, `ZatcaError::code()` gives the same `type` as a `&'static str`, without
building the details and without consuming the error. Store it, or map it to an error of your own API.
{% endif %}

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

### Fields of each type { #detail-types }

#### Invoice and XML { #details-invoice }

| Type | Fields |
| --- | --- |
| `invoice_validation` | `issues`: field, kind, item index, and the supplied and expected amount or invoice counter |
| `invoice_integrity` | `findings`: one finding, with its `code`, `severity`, `layer`, `message` and `location`. The signature, a digest or the QR code of a signed invoice does not belong to its content: `SIGNATURE_DIGEST` means that the XML changed after signing. |
| `invoice_too_large` | `limit`: `nodes`, `bytes`, `elements`, `depth`, `attributes`, `element_attributes` or `namespaces`; `max`: the largest value that the library takes; `diagnostics`. The invoice is [too large to write or sign](invoice-signing.md#size-limits). |
| `xml_serialize`, `signing_xml`, `signing_input` | `diagnostics` |
| `qr_value_too_long` | `tag`, `length`, `limit` (255 bytes) |
| `qr_encoded_too_long` | `length`, `limit` (700 encoded characters) |

#### Validation { #details-validation }

| Type | Fields |
| --- | --- |
| `issuance_validation` | `findings`: every finding of the [strict check](#issuance-validation), with its `code`, `severity`, `layer`, `message` and `location`; `report`: the [issuance report](invoice-validation.md#issuance-report) |
| `schema_parse`, `schema_validation` | `diagnostics`: message, optional file, line, column, severity |
| `zatca_validation_execution` | `kind`, optional `stage`, `assertion_site`, `location`, `diagnostics`, and partial `report` |
| `invalid_xsd_path` | `path` |

#### API requests and responses { #details-api }

| Type | Fields |
| --- | --- |
| `api_response` | `http_status`: actual HTTP status; `body`: response text; `response`: complete parsed JSON or null |
| `api_not_accepted` | `http_status` or null, `outcome`: `rejected` or `unknown`, `response`: typed validation body |
| `api_clearance_disabled` | The same as `api_response`, with ZATCA's text in `message` of `response`. ZATCA says that [clearance is disabled](clearance-disabled.md). |
| `api_unauthorized` | `http_status`; `response`: timestamp, status, error, message |
| `api_server` | `http_status`; `response`: category, code, message |
| `api_response_read` | `http_status`, `message` for a failed response-body read |
| `api_response_too_large` | `http_status`; `limit` in bytes. See [client settings](api-client.md#client-settings). |
| `api_response_decode` | `http_status`, `body`, `message` for a malformed 2xx response |
| `api_response_encoding` | `http_status` for a 2xx response that is not UTF-8 text. An HTTP 208 for a clearance is a duplicate instead, whatever its body is. |
| `api_cleared_invoice` | `http_status` or null; `reason`: `not_clearance`, `unreadable_response`, `invalid_base64`, `invalid_text`, `invalid_xml`, `field_mismatch`, `invoice_hash_mismatch`, `missing_signature`, `invalid_signature`, `unsupported_signature`, `missing_qr_code` or `invalid_qr_code`; `field`: `uuid`, `id`, `issue_date_time`, `invoice_counter`, `seller` or `buyer` for `field_mismatch`, otherwise null; `message`. See [the cleared invoice](cleared-invoices.md). |
| `api_credentials_response_lost` | `http_status` or null; `message`. A request with an OTP, for first credentials or a renewal, got no complete response. `transient` and `resend_to_confirm` are false: [get a new OTP](credentials.md#renewal). |
| `api_renewal_response` | `http_status`; `reason`: `malformed_body`, `invalid_field` or `unexpected_disposition`; `field` or null. See [renewing credentials](credentials.md#renewal). |
| `client_state` | `reason`: `environment_mismatch`, `endpoint_mismatch`, `missing_request_id`, `invoice_not_simplified`, `invoice_not_standard` or `unsupported_language`; `diagnostics` with the message |
| `client_config` | `reason`: `invalid_timeout`, `invalid_connect_timeout`, `invalid_max_response_bytes`, `invalid_endpoint`, `insecure_endpoint`, `invalid_proxy`, `endpoint_variable` or `sandbox_only`. See [client settings](api-client.md#client-settings). |
| `submission_json` | `reason`: `malformed`, `invalid_invoice_encoding`, `uuid_mismatch` or `invoice_hash_mismatch`. See [the JSON that ZATCA receives](xml.md#submission-json). |

Errors from the API client (the `api_*` types, `network`, `invalid_response`, `http`,
`client_state` and `client_config`) also have three booleans, `transient`, `unsent` and `resend_to_confirm`, and
`retry_after_seconds` if the server asked to wait. They tell you
[what happened to the request](send-again.md). `transient` and `resend_to_confirm` are false for every
request [with an OTP](credentials.md#renewal) that left. `outcome` is `accepted`, `rejected`, `duplicate` or
`unknown` if the error has a readable response of ZATCA about the invoice, and missing otherwise.

The details are made for a log. The library does not add the credentials you sent. Of ZATCA's response:

- If a successful response should have had new credentials, its body is only `<redacted>`.
- In other responses, the fields `binarySecurityToken`, `secret`, `clearedInvoice` and `invoice` say `<redacted>`, also
  in JSON inside a text. So does any text that has an invoice as XML or Base64, or the token of a CSID, also in a
  repeated `Authorization` header.
- The rest is there as it came. It can name your customer, or repeat something else from your request.

For the response itself, [keep it](stored-responses.md#send).

#### CSRs, keys and certificates { #details-keys }

| Type | Fields |
| --- | --- |
| `csr_validation` | `field` (such as `invoice_type`), `diagnostics` |
| `csr_decode` | `diagnostics`. A saved CSR could not be read. |
| `csr_extension` | `extension`, `diagnostics` |
| `der_encode` | `context`, `diagnostics` |
| `binary_security_token` | `reason`: `invalid_base64` for the token, or `invalid_nested_base64` for the text inside it. See [certificates from a token](invoice-signing.md#binary-security-token). |
| `missing_property` | `path`, `key` |
| `properties_parse` | `path`, `diagnostics` |

#### Files and single values { #details-values }

| Type | Fields |
| --- | --- |
| `io` | `path`, `diagnostics` |
| `missing_field` | `field` |
| `invalid_value` | `field`, `value` |
| `invalid_environment`, `invalid_country_code`, `invalid_currency_code`, `invalid_timestamp`, `invalid_issue_date` | `value` |

#### The other types { #details-other }

These types have only a message, in `diagnostics`:
`xml_parse`, `xpath`, `qr_xml`, `qr_invalid_field`, `signing`, `invalid_subject`, `invalid_san`,
`csr_request`, `csr_build`, `csr_signature`, `certificate`, `unsupported_key`, `key_decode`, `key_encode`,
`network`, `invalid_response`, and `http`.

These types have no other fields: `invalid_decimal`, `decimal_out_of_range`,
`missing_seller_vat`, `missing_seller_name`, `missing_buyer_id`
and `invalid_vat_format`.
{% if slug != "rust" %}
A failure outside these cases has the type `binding_error`. If it is a mistake in the input of a request, it also has
`unsent`, which is true.
{% endif %}

The location in a diagnostic can be missing or null.

### When the strict check fails { #issuance-validation }

The [strict check](invoice-validation.md#issuance) of a signed invoice gives a validation error (code 2)
of the type `issuance_validation`{% if slug in ("python", "javascript", "csharp", "kotlin", "java", "dart") %}. It is an
`IssuanceValidation{{ "Error" if slug in ("python", "javascript") else "Exception" }}`, a subclass of `Validation{{ "Error" if slug in ("python", "javascript") else "Exception" }}`, with the
findings and the report as [objects](invoice-validation.md#findings), so you do not have to read them from the details{% endif %}:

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
[issuance report](invoice-validation.md#issuance-report), shortened here. Its `profile_report` can be
valid, as in this example, because it does not cover the counter and the certificate.

If the check cannot finish, the error is the one below.

### When a check could not finish { #local-zatca-execution-failures }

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
