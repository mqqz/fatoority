---
title: ZATCA API Client Reference
description: Every ZATCA API call in fatoority for {{ language }}, with its inputs, the response, duplicates, errors, timeouts, and custom HTTP transport.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# API client

The client gets credentials from ZATCA and sends it signed invoices. For a walkthrough, see
[Send invoices](../guides/api.md).

## Operations

| Operation | Needs | Returns |
| --- | --- | --- |
| Get compliance credentials | A [CSR](csr.md) and the OTP from the Fatoora portal | Compliance credentials (CCSID), with a request ID |
| Get production credentials | Compliance credentials with their request ID | Production credentials (PCSID) |
| Renew production credentials | Production credentials, a new CSR and an OTP | [Compliance or production credentials](#renewal) |
| Check an invoice | A signed invoice and compliance credentials | A response. The invoice is not reported or cleared. |
| Report an invoice | A signed simplified invoice and production credentials | A response |
| Clear an invoice | A signed standard invoice and production credentials | A response, with the cleared invoice |
| Report a standard invoice | The same, and only [while ZATCA has disabled clearance](#clearance-disabled) | A response, without a cleared invoice |

"Production credentials" is ZATCA's name for them in every environment, the sandbox included.
Sending the wrong kind of invoice, or credentials from another
[environment](configuration.md), is an error before anything is sent.

| Input | Value |
| --- | --- |
| Token and secret | From the credentials. Keep them out of your logs. |
| Language | `en` for English messages, which is the default, or `ar` for Arabic ones. Capitals and a region make no difference, so `ar-SA` works too. Another language is an error before anything is sent. Do not ask for Arabic when you clear: that [clearance is disabled](#clearance-disabled) is only recognised in English. |

## The response { #interpret-an-invoice-response }

A response is not always good news. **Check the outcome before you treat an invoice as
reported or cleared.** `{{ name("ensure_accepted") if slug != "c" else "fatoora_validation_response_ensure_accepted" }}`
passes for accepted and duplicate invoices, and fails for the others.

| Outcome | When you report or clear | When you check |
| --- | --- | --- |
| Accepted | `REPORTED` or `CLEARED` | `PASS` or `WARNING` |
| Rejected | `NOT_REPORTED` or `NOT_CLEARED` | `ERROR` |
| Duplicate | ZATCA already has an invoice with this hash | |
| Unknown | The status is missing or not known, or it is good but there are errors | The same |

{% set error_outcome = {
  "rust": "error.outcome()", "python": "error.outcome", "javascript": "error.outcome", "csharp": "error.Outcome",
  "kotlin": "error.outcome", "java": "error.getOutcome()", "dart": "error.outcome",
  "c": "fatoora_error_outcome(error, &outcome)",
}[slug] %}
**A rejection comes in two forms.** With HTTP 200 it is a response with the outcome rejected. With HTTP 400 it is
an error. **But not every HTTP 400 is a rejection**: the outcome is unknown if the answer does not clearly say that ZATCA refused
the invoice. So look at the outcome, not at the status. Ask the error in the same way: `{{ error_outcome }}` is the outcome that ZATCA gave with it, {% if slug == "c" %}and returns false{% elif slug == "rust" %}or `None`{% elif slug == "python" %}or `None`{% else %}or `null`{% endif %} if the
error is no answer that could be read: nothing arrived, it broke off, or it had another error status than 400, whatever its body
says. Then see [sending an invoice again](#resubmission).

A duplicate is HTTP 409 when you report a simplified invoice and HTTP 208 when you clear. Treat it as accepted,
whatever the other statuses say. A 208 normally contains the cleared invoice. If it does not,
look for it in an earlier response. See [no usable invoice](#no-cleared-invoice).

| Value | Content |
| --- | --- |
| HTTP status | The status ZATCA answered with |
| Validation results | Information, warnings and errors, and the status of the check |
| Reporting and clearance status | ZATCA's status for the invoice |
| Seller and buyer QR status | ZATCA's text |
| Cleared invoice | The invoice that ZATCA returned, in Base64 or as XML, without any check. [Match it](#cleared-invoice) with yours instead. |

Every field of a message (type, code, category, text and status) can be missing.

## Sending an invoice again { #resubmission }

The client never tries again by itself, because only you can decide that. When a request fails, ZATCA may
still have received the invoice. A program that sends invoices from a queue needs to know four things:

{% set asks = {
  "rust": ["error.http_status()", "error.is_unsent()", "error.is_transient()", "error.retry_after()", "None", "error.should_resend_to_confirm()"],
  "python": ["error.http_status", "error.is_unsent", "error.is_transient", "error.retry_after", "None", "error.should_resend_to_confirm"],
  "javascript": ["error.httpStatus", "error.isUnsent", "error.isTransient", "error.retryAfterMs", "null", "error.shouldResendToConfirm"],
  "csharp": ["error.HttpStatus", "error.IsUnsent", "error.IsTransient", "error.RetryAfter", "null", "error.ShouldResendToConfirm"],
  "kotlin": ["error.httpStatus", "error.isUnsent", "error.isTransient", "error.retryAfter", "null", "error.shouldResendToConfirm"],
  "java": ["error.getHttpStatus()", "error.isUnsent()", "error.isTransient()", "error.getRetryAfter()", "null", "error.shouldResendToConfirm()"],
  "dart": ["error.httpStatus", "error.isUnsent", "error.isTransient", "error.retryAfter", "null", "error.shouldResendToConfirm"],
  "c": ["fatoora_error_http_status(error)", "fatoora_error_is_unsent(error)", "fatoora_error_is_transient(error)", "fatoora_error_retry_after_seconds(error, &seconds)", "0", "fatoora_error_should_resend_to_confirm(error)"],
}[slug] %}
| Question | Ask | |
| --- | --- | --- |
| Did ZATCA answer? | `{{ asks[0] }}` | The HTTP status, or `{{ asks[4] }}` if no answer came |
| Did the request leave at all? | `{{ asks[1] }}` | True only if it certainly did not |
| Can the same request work later? | `{{ asks[2] }}` | True if the connection failed or broke, or for a timeout, HTTP 429 and HTTP 5xx |
| Can ZATCA have the invoice, and does sending it again tell me? | `{{ asks[5] }}` | True for the rows with **yes** in the table below |

**None of them says "ZATCA has the invoice".** Only the outcome of a response does. If a request has no
answer and is not unsent, nobody knows.

**Put the same signed XML back into the queue if one of the last two is true.** A response has the
last one too: `{{ "fatoora_validation_response_should_resend_to_confirm" if slug == "c" else "response." ~ asks[5].split(".")[1] }}`. It is true if the outcome is unknown, except
for a compliance check, which neither reports nor clears anything:

{% if slug == "rust" %}
```rust
let send_again = match &result {
    Ok(response) => response.should_resend_to_confirm(),
    Err(error) => error.should_resend_to_confirm() || error.is_transient(),
};
```
{% elif slug == "python" %}
```python
try:
    response = client.report_simplified_invoice(invoice, credentials)
    send_again = response.should_resend_to_confirm
except FatooraError as error:
    send_again = error.should_resend_to_confirm or error.is_transient
```
{% elif slug == "javascript" %}
```javascript
let sendAgain;
try {
  const response = await client.reportSimplifiedInvoice(invoice, credentials);
  sendAgain = response.shouldResendToConfirm;
} catch (error) {
  if (!(error instanceof FatooraError)) throw error;
  sendAgain = error.shouldResendToConfirm || error.isTransient;
}
```
{% elif slug == "csharp" %}
```csharp
bool sendAgain;
try
{
    using var response = client.ReportSimplifiedInvoice(invoice, credentials);
    sendAgain = response.ShouldResendToConfirm;
}
catch (FatooraException error)
{
    sendAgain = error.ShouldResendToConfirm || error.IsTransient;
}
```
{% elif slug == "kotlin" %}
```kotlin
val sendAgain = try {
    client.reportSimplifiedInvoice(invoice, credentials).use { it.shouldResendToConfirm }
} catch (error: FatooraException) {
    error.shouldResendToConfirm || error.isTransient
}
```
{% elif slug == "java" %}
```java
boolean sendAgain;
try (ValidationResponse response = client.reportSimplifiedInvoice(invoice, credentials)) {
    sendAgain = response.shouldResendToConfirm();
} catch (FatooraException error) {
    sendAgain = error.shouldResendToConfirm() || error.isTransient();
}
```
{% elif slug == "dart" %}
```dart
bool sendAgain;
try {
  final response = await client.reportSimplifiedInvoice(invoice, credentials);
  sendAgain = response.shouldResendToConfirm;
} on FatooraException catch (error) {
  sendAgain = error.shouldResendToConfirm || error.isTransient;
}
```
{% elif slug == "c" %}
```c
bool send_again = false;
FatooraStatus status = fatoora_zatca_client_report_simplified_invoice(
    client, invoice, credentials, NULL, &response, &error);
if (status == FATOORA_OK) {
    status = fatoora_validation_response_should_resend_to_confirm(response, &send_again, &error);
} else {
    send_again = fatoora_error_should_resend_to_confirm(error) || fatoora_error_is_transient(error);
}
```
{% endif %}

This is the answer for one attempt, not a retry policy. A queue also needs:

- **A limit** on the attempts for one invoice. After that, a person looks at it.
- **A pause** between them: `{{ asks[3] }}` if ZATCA gave one, and otherwise one that grows.
- **The time of the first attempt.** ZATCA only recognises a duplicate [for 24 hours](#send-the-same-xml), and says that it
  investigates repeated ones.
- **The earlier attempts without an answer.** One of them may have reached ZATCA, whatever a later attempt says. A refusal
  or [a disabled clearance](#clearance-disabled) after such an attempt does not settle what happened to the invoice.

If it is false, the outcome can still be open. The table has the cases, such as HTTP 409 for a standard invoice.

Only ask about errors of a request. Loading an invoice, a certificate or credentials gives errors that
{% if slug == "rust" %}are not a `ZatcaError`{% else %}say nothing about a request: they have no status and are not unsent{% endif %}. Keep that code out of the part that handles a failed request.

Working with the [cleared invoice](#cleared-invoice) can fail after ZATCA accepted it, and says nothing about the request
either. If you read or match it, the error has the HTTP status of the answer. If you check its signature, there is no
status, because nothing is sent. The outcome of the response is what counts, so store the response first.

| You have | What happened | Does sending it again tell you? | What to do |
| --- | --- | --- | --- |
| An accepted or duplicate response | ZATCA has the invoice | No | Store the response, and the cleared XML if there is any. Do not send it again. The only exception is a [missing cleared invoice](#no-cleared-invoice). |
| The outcome rejected, from a response or from an error with HTTP 400 (`{{ error_outcome }}`) | ZATCA refused it | No | Correct it as [a new invoice](#corrections), unless one of the next two rows fits |
| HTTP 400 when you clear, and the message sends you to the other endpoint or says that the document has the wrong type | Nothing in the invoice is wrong | No | Do not correct or replace it. [Keep the answer](#send) and ask ZATCA. |
| HTTP 400 when you [report a standard invoice](#clearance-disabled), and the message says that it is not a simplified document | Not reported. Clearance is probably on again. Developers report this answer, but ZATCA does not document it. | No | Ask for clearance with the same signed invoice. If an earlier report of it got no answer, ask ZATCA first. |
| Any other HTTP 400: the outcome is unknown, or there is none because the body cannot be read | The request was refused, but the answer does not clearly say what ZATCA decided about the invoice | No | Do not make a new invoice. [Keep the answer](#send) and read its message. If it does not say what is wrong, ask ZATCA. |
| An unknown response | ZATCA answered, but not clearly | **Yes** | Send the same signed XML again. If the answer is the same, look into it yourself. |
| An unsent request | Nothing reached ZATCA | No | If it is transient, send it later. If not, fix the cause: the settings, the credentials, the input or the kind of invoice. |
| A network error without an HTTP status | **Not known**: ZATCA may have it | **Yes** | Wait, then send the same signed XML again |
| A network error with an HTTP status of 2xx | **Not known**: an answer came, but broke off or was too large | **Yes** | The same. If it was too large, raise the [limit](#client-settings) first. |
| A network error with HTTP 303, 400 or 409 | ZATCA answered, but its message is lost, and with it what was decided. HTTP 400 alone does not prove a rejection. | No | Do not make a new invoice yet. Send the same signed XML once more to get the message, and go on with the row that fits it. If the answer was too large, raise the [limit](#client-settings) first. For a simplified invoice with HTTP 409, the complete answer is the duplicate response: ZATCA has it. |
| HTTP 401 or 403 | The credentials were refused | No | Fix them, then send the same signed XML |
| HTTP 429 or 5xx | ZATCA or its gateway has a problem now. Treat it as **not known**. | **Yes** | Wait for `{{ asks[3] }}` if it is there, then send the same signed XML again |
| A successful status that cannot be read | **Not known** | **Yes** | [Keep the answer](#send) and send the same signed XML again |
| HTTP 303 when you clear, and the error says that clearance is disabled | ZATCA neither cleared nor reported it | No | [Report the same signed invoice](#clearance-disabled) |
| Any other HTTP 303 when you clear | Not cleared, and the status does not say why. Another server on the way can redirect too. | No | [Keep the answer](#send) and ask ZATCA. Do not report the invoice only because of this status, and do not make a new one. |
| HTTP 409 when you [report a standard invoice](#clearance-disabled) | **Not known**: it may already be reported. Sending it again does not settle that. | No | Keep the answer and read its message. Do not make a new invoice. If the message does not say that the invoice was reported, ask ZATCA. |
| HTTP 413 | The invoice is too large, and ZATCA did not receive it | No | Make it smaller, as a new invoice |
| Any other HTTP status | ZATCA or its gateway refused the request | No | Fix the cause first. [Troubleshooting](../guides/troubleshooting.md#send-to-zatca) has the common ones. |

Limit how often you try.{% if slug in ("javascript", "dart") %} In {{ language }}, a failed connection counts as "not known", because the HTTP client does not
say whether it was connected. That is the safe side: the next step is the same.{% if slug == "javascript" %} A browser hides the status
of a redirect such as HTTP 303. There you get a network error without a status that is not transient, and the same request gives
it again, so `shouldResendToConfirm` is false too.{% endif %}{% elif slug == "python" %} `AsyncZatcaClient` with your own `http_client` counts a failed connection as "not known",
because that client may have tried before.{% endif %}

<a id="send-the-same-xml"></a>
**Send the exact signed XML that you stored.** ZATCA knows an invoice by its UUID and its hash, so
the same bytes give you a duplicate at worst. What a standard invoice gets that you
[report](#clearance-disabled) again is not confirmed. HTTP 409 can mean that it was already reported. If you build it again, with a new UUID or time, it has a
new hash and counts as a second invoice. If you only sign the same invoice again, it
[keeps its hash](xml-and-schemas.md#the-invoice-hash), but the signature and the QR code are new. ZATCA may then
have another document than the one in your records or in the buyer's hands, and the hash does not show it.

**ZATCA only recognises a duplicate for 24 hours**, and says that it investigates repeated ones. The library does not
know when you sent the invoice first. If the
first time was longer ago, ask ZATCA what happened to the invoice before you send it again.

### A corrected invoice { #corrections }

| When it fails | Was it issued? | What to do |
| --- | --- | --- |
| Before you store and send it, in the [strict check](invoice-validation.md#issuance) for example | No | Fix the data. The next invoice takes the same place in the chain. |
| ZATCA refuses it | Yes | Keep it with ZATCA's answer. Make a new invoice with a new UUID and time, in the [next place in the chain](invoice-model.md#chain-position). |
| ZATCA accepted it, and the sale changes later | Yes, and it stays valid | Issue a [credit or debit note](../guides/invoice-recipes.md#credit-note) that names it. |

{{ "`ZatcaError::NotAccepted`" if slug == "rust" else "The error" }} from `{{ "fatoora_validation_response_" if slug == "c" }}{{ name("ensure_accepted") }}` also comes for an **unknown** response, which is no refusal,
and an error with HTTP 400 can have an unknown outcome or none. After one of these, only make a new invoice if the outcome is
rejected. When the law asks for a note, and what else you owe after a refusal, is a question for
ZATCA or your tax adviser.

## Storing an invoice until you send it { #store-and-send }

Store the signed XML as soon as you have it, before you send anything. After a restart, read it and
send it. This needs credentials, but not the signing key, and ZATCA gets the exact bytes that you stored:

=== "Rust"

    ```rust
    let invoice = SignedInvoice::from_xml(&stored_xml)?;
    let response = client
        .report_simplified_invoice(&invoice, &credentials, None)
        .await?;
    ```

=== "Python"

    ```python
    invoice = SignedInvoice.from_xml(stored_xml)
    response = client.report_simplified_invoice(invoice, credentials)
    ```

=== "JavaScript"

    ```javascript
    const invoice = SignedInvoice.fromXml(storedXml);
    const response = await client.reportSimplifiedInvoice(invoice, credentials);
    ```

=== "C#"

    ```csharp
    using var invoice = SignedInvoice.FromXml(storedXml);
    using var response = client.ReportSimplifiedInvoice(invoice, credentials);
    ```

=== "Kotlin"

    ```kotlin
    val invoice = SignedInvoice.fromXml(storedXml)
    val response = client.reportSimplifiedInvoice(invoice, credentials)
    ```

=== "Java"

    ```java
    SignedInvoice invoice = SignedInvoice.fromXml(storedXml);
    ValidationResponse response = client.reportSimplifiedInvoice(invoice, credentials);
    ```

=== "Dart"

    ```dart
    final invoice = SignedInvoice.fromXml(storedXml);
    final response = await client.reportSimplifiedInvoice(invoice, credentials);
    ```

=== "C"

    ```c
    FatooraSignedInvoice *invoice = NULL;
    FatooraValidationResponse *response = NULL;
    if (fatoora_signed_invoice_from_xml(stored_xml, &invoice, &error) == FATOORA_OK) {
        fatoora_zatca_client_report_simplified_invoice(client, invoice, credentials,
            NULL, &response, &error);
    }
    ```

Do not store prepared requests: they contain your credentials.

The credentials are only added when you send, so a new secret needs no new invoice. The library does not
check whether the credentials belong to the certificate that signed the invoice. We do not know whether
ZATCA accepts an invoice that was signed before you [renewed](#renewal), so send what is waiting before
you renew.

If another program sends your invoices, give it the
[JSON that ZATCA receives](xml.md#submission-json). It has no credentials either.

### Keep the file unchanged { #stored-file }

Reading fails if the signature, the hash or the QR code does not match the content of the invoice. That
is not a check of the whole file. The hash [leaves some parts out](xml-and-schemas.md#the-invoice-hash), so
you get no error for other line endings, an added comment, or a change in the unsigned parts around the
signature. The changed file is then what ZATCA gets.

- Store the XML as UTF-8 bytes, and do not let anything convert the line endings.
{% if slug == "python" %}
  Write it with `Path("signed.xml").write_bytes(signed.xml.encode())`, because `write_text` changes the
  line endings on Windows. Read it with `SignedInvoice.from_file("signed.xml")`.
{% elif slug == "c" %}
  Open the file with `"wb"` and `"rb"`, because `"w"` changes the line endings on Windows.
{% endif %}
- To notice every change, store your own SHA-256 of the file and compare it before you send.

## The cleared invoice { #cleared-invoice }

ZATCA sends a cleared invoice back with its own signature and QR code. Before you give it to the
buyer, check that it is the invoice you sent:

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/api.dart:clear"
    ```

=== "Other languages"

    {{ snippet("onboarding", "clear") }}

`{{ "fatoora_validation_response_" if slug == "c" }}{{ name("match_cleared_invoice") }}` works for a [stored response](#stored-responses) too. It checks these things, in this order:

1. The response answers a clearance request, and ZATCA accepted the invoice or already had it.
2. If the response has an invoice, it is Base64 of readable XML. If it has none, you get {{ {"rust": "`None`", "python": "`None`", "c": "`FATOORA_OK` with `NULL`"}.get(slug, "`null`") }}, and the other checks are left out.
3. It has your UUID, invoice number, issue time, counter, seller and buyer.
4. It has your [invoice hash](xml-and-schemas.md#the-invoice-hash), calculated again. So nothing else in the content changed either.
5. It has a signature that your key did not make, and a QR code with the values of the invoice, that hash and
   that signature.

You get the exact XML that ZATCA returned, with its UUID, invoice hash and QR code. **Store this XML
without changes, and print this QR code.**

To read its data, parse the XML as a finalized invoice. Parsing it as a signed invoice fails, because
that is for invoices with a taxpayer's signature.

### If there is no usable invoice { #no-cleared-invoice }

First store the response, so that you still have it after an error.

**ZATCA can accept an invoice without returning it.** You then get {{ {"rust": "`None`", "python": "`None`", "c": "`FATOORA_OK` with `NULL`"}.get(slug, "`null`") }} and no error. Look for an earlier
response with the invoice. If there is none, you can send the same signed XML once more, within 24 hours of the
first time. If that does not return it either, ask ZATCA. Do not give the buyer the XML you sent.

If ZATCA did not accept the invoice, the error is the same as from
`{{ "fatoora_validation_response_" if slug == "c" }}{{ name("ensure_accepted") }}`. Any other error is {% if slug == "rust" %}`ZatcaError::ClearedInvoice` with a `ClearedInvoiceProblem`{% elif slug == "c" %}`FATOORA_PARSE` with the type [`api_cleared_invoice`](errors.md#details) and a `reason`{% else %}a `ClearedInvoice{{ "Error" if slug in ("python", "javascript") else "Exception" }}` with a `{{ {"csharp": "Reason", "java": "getReason()"}.get(slug, "reason") }}`{% endif %}:

| {{ "Problem" if slug == "rust" else "Reason" }} | Meaning | What to do |
| --- | --- | --- |
| {{ "`NotClearance`" if slug == "rust" else "`not_clearance`" }} | The response answers a report or a compliance check | Fix your code |
| {{ "`UnreadableResponse`" if slug == "rust" else "`unreadable_response`" }} | ZATCA says that it already has the invoice (HTTP 208), but the body of the answer cannot be read. The invoice may have been in it. | Keep the answer, and do the same as for an answer without the invoice |
| {{ "`InvalidBase64`, `InvalidText`, `InvalidXml`" if slug == "rust" else "`invalid_base64`, `invalid_text`, `invalid_xml`" }} | The invoice cannot be read | Keep the response and ask ZATCA |
| {{ "`FieldMismatch`, `InvoiceHashMismatch`" if slug == "rust" else "`field_mismatch`, `invoice_hash_mismatch`" }} | It is another invoice, or it was changed. {% if slug == "rust" %}`FieldMismatch` has the field.{% else %}For `field_mismatch`, `field` is `uuid`, `id`, `issue_date_time`, `invoice_counter`, `seller` or `buyer`. For `invoice_hash_mismatch` it is null, because the difference is somewhere else.{% endif %} | Check that you passed the invoice that belongs to this response |
| {{ "`MissingSignature`, `MissingQrCode`, `InvalidQrCode`" if slug == "rust" else "`missing_signature`, `missing_qr_code`, `invalid_qr_code`" }} | The new signature or QR code is missing or wrong | Do not give it to the buyer. Keep the response and ask ZATCA. |

**None of these means that ZATCA rejected the invoice**, so do not issue it again as a new one. The
library never sends anything by itself.

### Checking the new signature { #cleared-invoice-signature }

Matching only checks that the new signature is not made with your key. To check the signature itself, call
`{{ "fatoora_cleared_invoice_" if slug == "c" }}{{ name("verify_signature") }}`. It fails with a
{{ "problem" if slug == "rust" else "`reason`" }}:

- {{ "`InvalidSignature`" if slug == "rust" else "`invalid_signature`" }}: the signature, the certificate, the QR code and the invoice do not belong together.
- {{ "`UnsupportedSignature`" if slug == "rust" else "`unsupported_signature`" }}: this version cannot check this kind of signature, for example when there are two. The signature can still be good.

!!! warning "In the sandbox this always fails"

    The sandbox puts a sample certificate in the invoice that does not belong to its signature, so you
    get {{ "`InvalidSignature`" if slug == "rust" else "`invalid_signature`" }}. Only check the signature in simulation and production.

### Who signed { #cleared-invoice-signer }

`{{ "fatoora_cleared_invoice_" if slug == "c" }}{{ name("signer_certificate") }}` gives the certificate that is next to the new
signature in the XML. Use it to record who signed, or to notice that ZATCA signs with another key
than before. It is read and not checked: checking the signature says whether its key made the
signature, and nothing says that the certificate is ZATCA's.

To compare two certificates, compare `{{ "fatoora_certificate_" if slug == "c" }}{{ name("public_key_spki_der") }}`, the bytes of the key. It
works for every kind of key. The simulation signs with a P-256 key, for which
`{{ name("public_key") }}` on the certificate is an error, because the library only signs with secp256k1.

It fails with {{ "`UnsupportedSignature`" if slug == "rust" else "`unsupported_signature`" }} if the XML does not have exactly one certificate that can
be read.

### What these checks do not prove

- **That the certificate is ZATCA's.** The library checks no issuer, expiry or revocation, because we know of
  no published certificate to compare with. Anyone can sign an invoice with a certificate of their own.
- **That the response came from ZATCA.** That depends on the `https` connection, and later on how you
  protect your storage.
- **That production signs in the same way.** We checked this with answers from the sandbox and the
  simulation environment. [What we found](https://docs.fatoority.com/development/cleared-invoice-evidence/) has all the sources.

## Standard invoices while clearance is disabled { #clearance-disabled }

{% set told = {
  "rust": ["`response.reporting_status()` is `Some(&ReportingStatus::Reported)`", "`response.clearance_status()` is `Some(&ClearanceStatus::Cleared)`"],
  "python": ["`response.reporting_status` is `ReportingStatus.REPORTED`", "`response.clearance_status` is `ClearanceStatus.CLEARED`"],
  "javascript": ["`response.reportingStatus` is `ReportingStatus.Reported`", "`response.clearanceStatus` is `ClearanceStatus.Cleared`"],
  "csharp": ["`response.ReportingStatus` is `ReportingStatus.Reported`", "`response.ClearanceStatus` is `ClearanceStatus.Cleared`"],
  "kotlin": ["`response.reportingStatus` is `ReportingStatus.Reported`", "`response.clearanceStatus` is `ClearanceStatus.Cleared`"],
  "java": ["`response.getReportingStatus()` is `ReportingStatus.Reported`", "`response.getClearanceStatus()` is `ClearanceStatus.Cleared`"],
  "dart": ["`response.reportingStatus` is `ReportingStatus.reported`", "`response.clearanceStatus` is `ClearanceStatus.cleared`"],
  "c": ["`fatoora_validation_response_reporting_status` gives `FATOORA_REPORTING_STATUS_REPORTED`", "`fatoora_validation_response_clearance_status` gives `FATOORA_CLEARANCE_STATUS_CLEARED`"],
}[slug] %}
ZATCA can disable clearance for a time, for example in an emergency. A standard invoice, credit note or
debit note is then reported instead of cleared. Always ask for clearance first. If ZATCA says that
clearance is disabled, you get {% if slug == "rust" %}`ZatcaError::ClearanceDisabled`{% elif slug in ("python", "javascript") %}a `ClearanceDisabledError`{% elif slug == "c" %}an error for which `fatoora_error_is_clearance_disabled` is true{% else %}a `ClearanceDisabledException`{% endif %}, and can
pass **the same signed invoice** to `{{ "fatoora_zatca_client_" if slug == "c" }}{{ name("report_standard_invoice") }}`:

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/api.dart:clear-or-report"
    ```

=== "Other languages"

    {{ snippet("onboarding", "clear-or-report") }}

- **It is your decision.** The library never sends the second request by itself. Both requests have the same
  document, with the same UUID, counter and hashes, so do not build or sign the invoice again.
- **Report only after this error.** If the clearance ended with a timeout, a server error or a broken answer, ask for
  clearance again. For another redirect, [ask ZATCA](#resubmission).
- **Every clearance of this invoice counts, not only the last.** The example is for an invoice that was not sent before.
  If an earlier clearance of it got no answer, ZATCA may have cleared it then, and a report would make it cleared and
  reported. Ask ZATCA what happened to it before you report.
- **If the report itself gets no answer**, ZATCA may have the invoice. Report the same signed invoice again, and do
  not go back to clearance.
- **If the report is refused with HTTP 400 because the invoice is not a simplified document**, clearance is probably on
  again. Ask for clearance with the same signed invoice, unless an [earlier report got no answer](#resubmission).
- **Ask for clearance again with the next invoice.** Only ZATCA's answer tells you that clearance is back.
- **A reported invoice is not a cleared one.** ZATCA only answers `REPORTED`, and sends back no stamp, QR code or
  invoice. Store which of the two happened. {{ told[0] }} for a reported invoice, and {{ told[1] }} for a cleared one. Call
  `{{ "fatoora_validation_response_" if slug == "c" }}{{ name("match_cleared_invoice") }}` only for a cleared one: it fails for the other{% if slug != "rust" %} with the reason `not_clearance`{% endif %}.
- **ZATCA's documents do not say what to give the buyer** of a reported standard invoice. Ask ZATCA before you need it.
- **HTTP 409 is an error here**, not a duplicate, because ZATCA describes it only for simplified invoices. The invoice
  may still be reported already, for example if you did not get the first answer. Read the message, and do not make a new invoice.

**You can try this in the sandbox**, although clearance works there. Create the client with the
[setting](#client-settings) `{{ {"rust": "ZatcaClientBuilder::disable_sandbox_clearance", "python": "disable_sandbox_clearance=True", "csharp": "DisableSandboxClearance = true", "java": "disableSandboxClearance()", "kotlin": "disableSandboxClearance = true", "c": "fatoora_zatca_client_builder_disable_sandbox_clearance"}.get(slug, "disableSandboxClearance: true") }}`. Every clearance then gets this error, and the
sandbox accepts the report of the same signed invoice. You cannot create such a client for simulation or
production, nor with their address as its endpoint.

An HTTP 303 alone does not prove that clearance is disabled, because a proxy can redirect too. The library also looks for
the English message of ZATCA's API documentation. Any other 303 is an ordinary {% if slug == "rust" %}`ZatcaError::Response`{% elif slug == "c" %}`FATOORA_API` error{% elif slug in ("python", "javascript") %}`ApiError`{% else %}`ApiException`{% endif %}. So do not
ask for Arabic messages when you clear. The sandbox answers in English even then, but we do not know what simulation and
production do.{% if slug == "javascript" %} A browser hides every 303, so there
you only get a `NetworkError`. Send from a server.{% endif %}

!!! warning "Not confirmed in simulation or production"

    ZATCA said in August 2025 that it had never disabled clearance. The library follows ZATCA's documents, and the
    sandbox answers as they say, but nobody could check simulation or production yet. If ZATCA uses another
    message there, you get the ordinary error. Read its text and ask ZATCA before you report the invoice.

    The same goes for another status. In June 2024 a developer got this message with HTTP 400, which is an ordinary error
    too. Nothing in the invoice is wrong then, so do not correct or replace it. Keep the answer and ask ZATCA.

    [What we found](https://docs.fatoority.com/development/clearance-disabled-evidence/) has all the sources.

## Reading a stored response { #stored-responses }

If your program stops after ZATCA answered, it does not have to send the invoice again to know the
result. Store the answer, and read it again whenever you need it:

| Store | Why |
| --- | --- |
| The operation: reporting, clearance, compliance check or standard reporting | The body does not say which request it answers, and the same answer can mean different things. HTTP 409 is a duplicate for reporting, which is for simplified invoices, and an error for the others. A standard invoice may [be reported already](#clearance-disabled) then. |
| The HTTP status | A duplicate, for example, only shows in the status. Its body can be empty. |
| The body, byte for byte | It has everything else |
| Whether the body is complete | The connection can break in the middle. What arrived is not ZATCA's answer, but it shows that ZATCA answered. |
| The limit that the body exceeded, if it did | An answer that is too large is another error than one that broke off: the same request gets it again until you raise the limit. |
| How long the server asks you to wait, if it says | An error such as HTTP 429 has it from the headers, which the body does not have. |

Reading needs no client, no credentials and no invoice, and sends nothing. You get the same
response as the first time, or the same kind of error. If the body claims to have another status or operation, that is
ignored: only the values you stored count.

{% if slug == "rust" %}
The example keeps the operation and the status as JSON, so add `serde_json`:

```sh
cargo add serde_json
```

{% endif %}
{{ example("recovery", output="Stored the answer. Run this again to read it.") }}

Run it a second time to see the outcome.

### Keep the answer before you decode it { #send }

`{{ {"python": "client.report_simplified_invoice", "rust": "client.report_simplified_invoice", "csharp": "client.ReportSimplifiedInvoice", "c": "fatoora_zatca_client_report_simplified_invoice"}.get(slug, "client.reportSimplifiedInvoice") }}`
and the other calls only give you the decoded result. To get the answer itself, do the same in three steps:
prepare the request, send it, and decode the response. `{{ {"csharp": "Store"}.get(slug, "store") }}` is the function of the
example above. It keeps [an answer that broke off](#incomplete-responses) too, marked as not complete.
If the gateway sends a request ID in the headers, keep that as well: it helps when you ask ZATCA for support.

=== "Rust"

    ```rust
    let request = client.prepare_report_simplified_invoice(
        &invoice, &credentials, None,
    )?;
    let response = client.send(&request).await?;
    store(request.operation(), &response)?;
    let result = request.decode_response(&response)?;
    ```

=== "Python"

    ```python
    request = client.prepare_report_simplified_invoice(invoice, credentials)
    response = client.send(request)
    store(request.operation, response)
    result = request.decode_response(response)
    ```

=== "JavaScript"

    ```js
    const request = client.prepareReportSimplifiedInvoice(invoice, credentials);
    const response = await client.send(request);
    store(request.operation, response);
    const result = request.decodeResponse(response);
    ```

=== "C#"

    ```csharp
    using var request = client.PrepareReportSimplifiedInvoice(invoice, credentials);
    using var response = client.Send(request);
    Store(request.Operation, response);
    using var result = request.DecodeResponse(response);
    ```

=== "Kotlin"

    ```kotlin
    client.prepareReportSimplifiedInvoice(invoice, credentials).use { request ->
        client.send(request).use { response ->
            store(request.operation, response)
            request.decodeResponse(response).use { result -> println(result.outcome) }
        }
    }
    ```

=== "Java"

    ```java
    try (InvoiceRequest request = client.prepareReportSimplifiedInvoice(invoice, credentials);
         ZatcaHttpResponse response = client.send(request)) {
        store(request.getOperation(), response);
        try (ValidationResponse result = request.decodeResponse(response)) {
            System.out.println(result.getOutcome());
        }
    }
    ```

=== "Dart"

    ```dart
    final request = client.prepareReportSimplifiedInvoice(invoice, credentials);
    final response = await client.send(request);
    store(request.operation!, response);
    final result = request.decodeResponse(response);
    request.dispose();
    ```

=== "C"

    ```c
    FatooraInvoiceRequest *request = NULL;
    FatooraHttpResponse *response = NULL;
    FatooraValidationResponse *result = NULL;
    if (fatoora_zatca_client_prepare_report_simplified_invoice(
            client, invoice, credentials, NULL, &request, &error) == FATOORA_OK &&
        fatoora_zatca_client_send_invoice_request(client, request, &response, &error) == FATOORA_OK) {
        store(FATOORA_OPERATION_REPORTING, response);
        fatoora_invoice_request_decode_response(request, response, &result, &error);
    }
    fatoora_validation_response_free(result);
    fatoora_http_response_free(response);
    fatoora_invoice_request_free(request);
    ```

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

{% set names = {
  "rust": ["status()", "body()", "is_complete()", "headers()` and `header(name)", "retry_after()", "exceeded_limit()"],
  "python": ["status", "body", "is_complete", "headers` and `header(name)", "retry_after", "exceeded_limit"],
  "javascript": ["status", "body", "isComplete", "headers", "retryAfterMs", "exceededLimit"],
  "csharp": ["Status", "Body()", "IsComplete", "HeadersJson` and `Header(name)", "RetryAfter", "ExceededLimit"],
  "kotlin": ["status", "body()", "isComplete", "headersJson` and `header(name)", "retryAfter", "exceededLimit"],
  "java": ["getStatus()", "body()", "isComplete()", "getHeadersJson()` and `header(name)", "getRetryAfter()", "getExceededLimit()"],
  "dart": ["status", "body", "isComplete", "headers", "retryAfter", "exceededLimit"],
  "c": ["fatoora_http_response_status", "fatoora_http_response_body", "fatoora_http_response_is_complete", "fatoora_http_response_headers_json` and `fatoora_http_response_header", "fatoora_http_response_retry_after_seconds", "fatoora_http_response_exceeded_limit"],
}[slug] %}
| {{ "Function" if slug == "c" else "On the response" }} | Content |
| --- | --- |
| `{{ names[0] }}` | The HTTP status |
| `{{ names[1] }}` | The bytes of the body, unchanged. If the body is not complete, the part that arrived. |
| `{{ names[2] }}` | Whether the whole body arrived. If you store an answer that broke off, [store this too](#incomplete-responses). |
| `{{ names[5] }}` | The limit in bytes, if the body was not read to the end because it is larger. Nothing for a complete body and for one that broke off. [Store this too](#incomplete-responses). |
| `{{ names[3] }}` | All headers. If the gateway sends a request ID, it is here, and it helps when you ask ZATCA for support. |
| `{{ names[4] }}` | How long the server asks you to wait, from the `Retry-After` header, if it is there |

#### An answer that broke off { #incomplete-responses }

An answer without its whole body still has a status, and that can tell you what to do next. So store it too, with
the fact that it is not complete and the limit that it exceeded, and give both back when you decode it. A body
that broke off and one above the limit are different errors: the same request can get the whole body of the
first, and gets the second again until you [raise the limit](#client-settings).

=== "Rust"

    ```rust
    let headers = retry_after.map(|seconds| ("retry-after".to_owned(), seconds.to_string()));
    let mut response = HttpResponse::new(status, headers, body);
    if let Some(limit) = exceeded_limit {
        response = response.too_large(limit);
    } else if !is_complete {
        response = response.interrupted("the stored body is incomplete");
    }
    let result = ValidationResponse::decode_response(operation, &response);
    ```

=== "Python"

    ```python
    headers = {} if retry_after is None else {"Retry-After": str(retry_after)}  # seconds
    response = HttpResponse(status, headers, body, is_complete=is_complete, exceeded_limit=exceeded_limit)
    result = ValidationResponse.decode_response(operation, response)
    ```

=== "JavaScript"

    ```javascript
    const headers = retryAfterMs === null ? {} : { 'retry-after': String(retryAfterMs / 1000) };
    const response = new HttpResponse(status, headers, body, { isComplete, exceededLimit });
    const result = ValidationResponse.decodeResponse(operation, response);
    ```

=== "C#"

    ```csharp
    var headers = new Dictionary<string, IEnumerable<string>>();
    if (retryAfterSeconds is { } seconds) headers["Retry-After"] = [seconds.ToString()];
    using var response = ZatcaHttpResponse.Create(status, headers, body, isComplete, exceededLimit);
    using var result = ValidationResponse.DecodeResponse(operation, response);
    ```

=== "Kotlin"

    ```kotlin
    val headers = if (retryAfterSeconds == null) emptyMap() else mapOf("Retry-After" to listOf("$retryAfterSeconds"))
    ZatcaHttpResponse.create(status, headers, body, isComplete, exceededLimit).use { response ->
        val result = ValidationResponse.decodeResponse(operation, response)
    }
    ```

=== "Java"

    ```java
    Map<String, List<String>> headers = retryAfterSeconds == null ? Collections.emptyMap()
        : Collections.singletonMap("Retry-After", Collections.singletonList(retryAfterSeconds.toString()));
    try (ZatcaHttpResponse response = ZatcaHttpResponse.create(status, headers, body, isComplete, exceededLimit);
         ValidationResponse result = ValidationResponse.decodeResponse(operation, response)) {
        // Use the result.
    }
    ```

=== "Dart"

    ```dart
    final response = ZatcaHttpResponse(
      status: status,
      headers: {if (retryAfterSeconds != null) 'Retry-After': '$retryAfterSeconds'},
      body: body,
      isComplete: isComplete,
      exceededLimit: exceededLimit,
    );
    final result = ValidationResponse.decodeResponse(operation, response);
    ```

=== "C"

    ```c
    FatooraHttpResponse *response = NULL;
    FatooraValidationResponse *result = NULL;
    /* has_limit and limit are what fatoora_http_response_exceeded_limit gave. retry_after is the
       number of seconds as text, or NULL. */
    if (fatoora_http_response_new(status, body, body_len, &response, &error) == FATOORA_OK &&
        (!retry_after ||
         fatoora_http_response_add_header(response, "Retry-After", retry_after, &error) == FATOORA_OK) &&
        (has_limit ? fatoora_http_response_mark_too_large(response, limit, &error) == FATOORA_OK
                   : is_complete || fatoora_http_response_mark_incomplete(response, &error) == FATOORA_OK)) {
        fatoora_validation_response_decode_response(operation, response, &result, &error);
    }
    fatoora_validation_response_free(result);
    fatoora_http_response_free(response);
    ```

This follows the same rules as decoding with the prepared request. An incomplete answer is never accepted and
never a duplicate. If the body matters, you get {% if slug == "rust" %}`ZatcaError::ResponseRead`, or `ResponseTooLarge` with the limit{% elif slug == "c" %}`FATOORA_NETWORK`{% else %}a `Network{{ "Error" if slug in ("python", "javascript") else "Exception" }}`{% endif %}{% if slug != "rust" %}, of the type `api_response_read` or `api_response_too_large`{% endif %}. If it does not, such as for HTTP 503,
you get the error of the status. The error [says whether to send the same signed XML again](#resubmission).

A request only goes to the address it was prepared for. A client with another endpoint refuses it.

{% if slug not in ("python", "dart") %}
You can also [send the request with your own HTTP code](#http-failures-and-custom-transport).
{% endif %}

You can store the answer to a request for credentials too. Instead of the operation, store two things that the
answer does not say:

| Store | Why |
| --- | --- |
| What you asked for: compliance credentials, production credentials or a renewal | Each has [its own function](#stored-response-functions) to read the answer, and **more than one can read the same successful body**. The wrong one can give you compliance credentials as production ones, without an error. |
| The [environment](configuration.md) | The credentials only work there. The prepared request has it. |

The other values are the same: the status, the body, whether it is complete, the limit that it exceeded and how
long to wait. Make the response from them [as above](#incomplete-responses), then use the function of the request.
Here for production credentials:

=== "Rust"

    ```rust
    let credentials = ProductionCsid::decode_response(env, &response)?;
    ```

=== "Python"

    ```python
    credentials = ProductionCsid.decode_response(env, response)
    ```

=== "JavaScript"

    ```javascript
    const credentials = ProductionCsid.decodeResponse(environment, response);
    ```

=== "C#"

    ```csharp
    using var credentials = ProductionCsid.DecodeResponse(environment, response);
    ```

=== "Kotlin"

    ```kotlin
    val credentials = ProductionCsid.decodeResponse(environment, response)
    ```

=== "Java"

    ```java
    ProductionCsid credentials = ProductionCsid.decodeResponse(environment, response);
    ```

=== "Dart"

    ```dart
    final credentials = ProductionCsid.decodeResponse(environment, response);
    ```

=== "C"

    ```c
    FatooraProductionCsid *credentials = NULL;
    fatoora_production_csid_decode_response(environment, response, &credentials, &error);
    ```

You get the same credentials or the same kind of error as from the prepared request. If part of a body with
credentials is missing, you get an error. For a request with an OTP the credentials are lost:
[ask again with a new OTP](#unclear-renewal). The exchange for production credentials has no OTP, so send the same
request again. If the body was above the limit, [raise the limit](#client-settings) first.

The body has the token and the secret, so **store it as carefully as a password**, also if it broke off.

Reading a stored answer does not prove that it came from ZATCA. Protect your storage from changes.

## Renewing credentials { #renewal }

You renew with your current production credentials, a new CSR and an OTP. The answer has one of
two kinds of credentials:

| Outcome | ZATCA's answer | Credentials | What to do |
| --- | --- | --- | --- |
| Compliance required | HTTP 428, `NOT_COMPLIANT` | Compliance | Check your sample invoices, then get the production credentials |
| Renewed | HTTP 200, `ISSUED` | Production | Use them |

Expect compliance credentials, because the new certificate has to pass the same checks as the
first one did. **You cannot report or clear invoices with these credentials.** The
[sandbox](configuration.md) skips the checks and renews at once, so your own tests there never
reach the first case. The certificate it renews to is a sample that does not match your key, so
you cannot sign with it.

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/renewal.dart:renew"
    ```

=== "Other languages"

    {{ snippet("renewal", "renew") }}

Sign the samples with [the certificate in the compliance credentials](../guides/api.md#use-the-certificate)
and the key of the new CSR. Send the same documents as when you
[got your first credentials](../guides/api.md#get-credentials).

Keep the old credentials and use them until you have the new production credentials. Then store
the new key, certificate and secret together, and stop using the old ones: ZATCA revokes them.

### When the answer is not clear { #unclear-renewal }

If the status and ZATCA's `dispositionMessage` do not match, or the request ID, token or secret is
missing, you get an error of the type
{% if slug == "rust" %}`ZatcaError::RenewalResponse`{% else %}[`api_renewal_response`](errors.md#details){% endif %} and no credentials. The error says what is
wrong, but never shows the token or the secret.

The new credentials are also lost when no answer arrives, or the connection breaks before the answer
is complete. That is a network error of the type
{% if slug == "rust" %}`ZatcaError::CredentialsResponseLost`{% else %}[`api_credentials_response_lost`](errors.md#details){% endif %}, also for your first
credentials. It is not transient and does not ask you to send again: ZATCA takes an OTP only once, also
when the request failed, so the same request does not work a second time. In both cases, renew again
with a new OTP.

The same goes for a complete answer with an error, such as HTTP 429 or 5xx. For an invoice that is transient, but
not for a request with an OTP. Wait if the error says how long, then ask again with a new OTP. The exchange of compliance
credentials for production credentials has no OTP, so that request can be sent again.
{% if slug in ("javascript", "dart") %}

This client cannot tell a connection that failed from an answer that did not arrive, so you get
this error for both. If nothing was sent, the OTP is still good.
{% endif %}

The old credentials may be gone as well. They are expected to keep working if the lost answer
asked for compliance checks, because ZATCA revokes them when it issues the final ones. If the lost
answer had the final ones, as in the sandbox, the old ones are revoked. The device list of the Fatoora
portal shows the state of the device.

To keep ZATCA's answer whatever it says, [send the request in steps](#send) and store the answer before you
decode it.

## Client settings { #client-settings }

The defaults are made for real use, so set only what you need:

| Setting | Default | What it does |
| --- | --- | --- |
| Timeout | 60 seconds | Limits the whole request, until the last byte of the answer |
{% if slug != "javascript" %}
| Connect timeout | 10 seconds | Limits the DNS lookup, the connection and the TLS handshake. It is part of the timeout. |
{% endif %}
| Largest response | 16 MiB | Stops reading a response that is larger |
| Endpoint | The address of the [environment](configuration.md) | Sends the requests to another address |
{% if slug == "javascript" %}
| Proxy | Up to `fetch` | Use your own `fetch` |
{% elif slug == "dart" %}
| Proxy | The one in the environment variables | Set it on your own `httpClient` |
{% else %}
| Proxy | The one of the system | Sends the requests through a proxy, or never through one |
{% endif %}
| Disabled clearance | Off | Only for the sandbox: it answers as if [ZATCA had disabled clearance](#clearance-disabled) |

=== "Rust"

    ```rust
    use std::time::Duration;

    let client = ZatcaClient::builder(Environment::Production)
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(5))
        .build()?;
    ```

    | Method on the builder | Takes |
    | --- | --- |
    | `timeout` / `connect_timeout` | `Duration` |
    | `max_response_bytes` | `usize` |
    | `endpoint` / `proxy` | `impl Into<String>` |
    | `no_proxy` / `disable_sandbox_clearance` | Nothing |

    `ZatcaClient::builder` takes an `Environment` or a `Config`. `build()` returns
    `Result<ZatcaClient, ZatcaError>`. A setting that cannot be used, such as
    a timeout of zero, is `ZatcaError::ClientConfig` with a `ClientConfigProblem`.
    `client.timeout()`, `connect_timeout()`, `max_response_bytes()` and `endpoint()` return what a
    client uses.

=== "Python"

    ```python
    client = ZatcaClient(Config(Environment.PRODUCTION), timeout=30, connect_timeout=5)
    ```

    | Argument | Takes |
    | --- | --- |
    | `timeout` / `connect_timeout` | Seconds, or a `timedelta` |
    | `max_response_bytes` | `int` |
    | `endpoint` | `str` |
    | `proxy` | A URL as `str`, or `False` for no proxy |
    | `disable_sandbox_clearance` | `bool` |

    `AsyncZatcaClient` takes the same arguments. If you pass it your own `http_client`, set the connect
    timeout and the proxy there: setting them in both places raises `ValueError`.

=== "JavaScript"

    ```js
    const client = new ZatcaClient(config, { timeoutMs: 30_000 });
    ```

    | Option | Takes |
    | --- | --- |
    | `timeoutMs` | Milliseconds, at most 2147483647 (about 24 days) |
    | `maxResponseBytes` | Number |
    | `endpoint` | String |
    | `disableSandboxClearance` | Boolean |
    | `fetch` | Your own `fetch` function |

    An `AbortSignal` that you pass with a call can end it sooner, but not extend it. There is no connect
    timeout, because `fetch` does not say when it is connected. `fetch` can also open a compressed
    response: the limit counts the bytes after that.

=== "C#"

    ```csharp
    using var client = ZatcaClient.Create(config, new ZatcaClientOptions
    {
        Timeout = TimeSpan.FromSeconds(30),
        ConnectTimeout = TimeSpan.FromSeconds(5),
    });
    ```

    | Property of `ZatcaClientOptions` | Takes |
    | --- | --- |
    | `Timeout` / `ConnectTimeout` | `TimeSpan` |
    | `MaxResponseBytes` | `long` |
    | `Endpoint` / `Proxy` | `Uri` |
    | `UseProxy` | `false` for no proxy, not even the one in `Proxy` |
    | `DisableSandboxClearance` | `bool` |

=== "Kotlin"

    ```kotlin
    import kotlin.time.Duration.Companion.seconds

    val client = ZatcaClient.create(config, timeout = 30.seconds, connectTimeout = 5.seconds)
    ```

    | Argument | Takes |
    | --- | --- |
    | `timeout` / `connectTimeout` | `kotlin.time.Duration` |
    | `maxResponseBytes` | `Long` |
    | `endpoint` / `proxy` | `String` |
    | `useProxy` | `false` for no proxy, not even the one in `proxy` |
    | `disableSandboxClearance` | `Boolean` |

    A time or a size that is out of range throws an `IllegalArgumentException` that names the setting.
    `ZatcaClientBuilder` is for Java, which has no named arguments.

=== "Java"

    ```java
    ZatcaClient client = ZatcaClientBuilder.create(config)
        .setTimeout(Duration.ofSeconds(30))
        .setConnectTimeout(Duration.ofSeconds(5))
        .build();
    ```

    | Method on the builder | Takes |
    | --- | --- |
    | `setTimeout` / `setConnectTimeout` | `java.time.Duration` |
    | `setMaxResponseBytes` | `long` |
    | `setEndpoint` / `setProxy` | `String` |
    | `disableProxy` / `disableSandboxClearance` | Nothing |

    A time or a size that is out of range throws an `IllegalArgumentException` that names the setting.
    Close the `Config` after `build()`, not before. The builder needs no closing.

=== "Dart"

    ```dart
    final client = ZatcaClient(
      Environment.production,
      timeout: const Duration(seconds: 30),
      connectTimeout: const Duration(seconds: 5),
    );
    ```

    | Argument | Takes |
    | --- | --- |
    | `timeout` / `connectTimeout` | `Duration` |
    | `maxResponseBytes` | `int` |
    | `endpoint` | `Uri` |
    | `disableSandboxClearance` | `bool` |
    | `httpClient` | Your own `http.Client`, for example with a proxy. Set the connect timeout there. |

    The client can open a compressed response: the limit counts the bytes after that.

=== "C"

    ```c
    FatooraZatcaClientBuilder *builder = NULL;
    FatooraZatcaClient *client = NULL;
    if (fatoora_zatca_client_builder_new(config, &builder, &error) == FATOORA_OK &&
        fatoora_zatca_client_builder_set_timeout(builder, 30000, &error) == FATOORA_OK &&
        fatoora_zatca_client_builder_set_connect_timeout(builder, 5000, &error) == FATOORA_OK &&
        fatoora_zatca_client_builder_build(builder, &client, &error) == FATOORA_OK) {
        /* use client */
    }
    fatoora_zatca_client_builder_free(builder);
    ```

    The other settings follow the same pattern. Timeouts are `uint32_t` milliseconds.

    | Function after `fatoora_zatca_client_builder_` | Takes |
    | --- | --- |
    | `set_timeout` / `set_connect_timeout` | `uint32_t` |
    | `set_max_response_bytes` | `uint32_t` |
    | `set_endpoint` / `set_proxy` | `const char *` |
    | `disable_proxy` / `disable_sandbox_clearance` | Nothing |

{% if slug == "rust" %}
A setting that cannot be used
{% else %}
An endpoint or another setting that the library cannot use
{% endif %}
is an error before anything is sent{% if slug != "rust" %}, with the details type
[`client_config`](errors.md#details){% endif %}. **Keep one client and use it for every request.** It
keeps its connections open, which saves time.

### Time and size

We know of no published limit for how long ZATCA can take to answer. A developer has reported more
than 30 seconds. With a shorter timeout you find out sooner that something is wrong, but more often you do
not know whether ZATCA has the invoice. Then [send the same XML again](#resubmission).

ZATCA accepts invoices of about 10 MB, and a cleared invoice comes back in Base64, which is a third
larger. That fits in 16 MiB. A larger response is a network error of the type
`api_response_too_large`. ZATCA did receive the request, so raise the limit and send the same XML again.
When a request for credentials is refused, the status is enough, so you get the same error as for an
empty answer. That is also so when the connection breaks after the status.

### Another address { #endpoint }

Set the endpoint to test against your own server, or to go through a gateway that you are allowed to
use. **That server gets your credentials and invoices.** The operation is added to the end:
`https://gateway.example/zatca` becomes `https://gateway.example/zatca/invoices/reporting/single`.

- The environment still decides which credentials the client takes.
- The address cannot have a user name, a query or a fragment.
- A production client needs `https`. Only `localhost` and the other addresses of the same machine can use `http`{% if slug not in ("javascript", "dart") %}, and not together with a [proxy that you set](#proxies){% endif %}.
{% if slug != "javascript" %}

The address only ever comes from your code. Until 0.8 the environment variable
`FATOORA_ZATCA_BASE_URL` could change it. Now a client does not start while that variable is set,
unless you set the endpoint: [how to change this](../upgrading/0.9.md#base-url).
{% endif %}
{% if slug not in ("javascript", "dart") %}

### Proxies { #proxies }

A request to an `https` address uses the proxy of the system: `HTTPS_PROXY`, `ALL_PROXY` and
`NO_PROXY`, and on Windows and macOS also the system settings. The proxy only passes the encrypted
connection on, so it cannot read your credentials. A request to a plain `http` address never uses it.

A proxy that you set yourself gets every request, whatever `NO_PROXY` says. With a plain `http` endpoint
it can read them, so a production client does not accept the two together.
{% elif slug == "dart" %}

### Proxies { #proxies }

A request to an `https` address uses the proxy in the environment variable `HTTPS_PROXY`, except for the
hosts in `NO_PROXY`. The proxy only passes the encrypted connection on, so it cannot read your
credentials. `ALL_PROXY` and the proxy settings of the device are not used. A request to a plain `http`
address always connects directly.

To choose a proxy yourself, or to never use one, pass your own `httpClient`:

```dart
import 'dart:io';
import 'package:http/io_client.dart';

final http = HttpClient()
  ..connectionTimeout = const Duration(seconds: 10)
  ..findProxy = (_) => 'PROXY proxy.example:3128'; // or 'DIRECT' for no proxy
final client = ZatcaClient(Environment.production, httpClient: IOClient(http));
```

Your `httpClient` then decides about proxies for every address, also a plain `http` one.
{% endif %}

### What is sent, and how often

{% if slug in ("javascript", "dart") %}
The library sends one request for each call. It never sends it again, and never follows a redirect.
{% if slug == "javascript" %}
What happens below that, such as a connection that is opened again, is up to `fetch`.
{% else %}
What happens below that, such as a connection that is opened again, is up to the HTTP client.
{% endif %}
{% else %}
One call sends one request to ZATCA. The client never sends it again, not even when the server refuses
it at the HTTP/2 level, and it never follows a redirect. If an open connection closes before the first
byte of the request went out, the client uses a new connection. ZATCA has seen nothing then, so this is
not a second request.
{% if slug == "python" %}

This is about `ZatcaClient`. `AsyncZatcaClient` has the same settings, and sends
through httpx. If you pass your own `http_client`, its transport decides about proxies, connections and
repeated requests.
{% endif %}
{% endif %}

## HTTP failures and custom transport

Any answer outside 2xx is an error, except a duplicate{# 409 #} and the HTTP 428 that comes
with the credentials when you [renew](#renewal). Redirects are not followed.

If all you want is ZATCA's answer as it came, [let the client send the prepared request](#send).

{% if slug == "python" %}
To use your own HTTP client, pass one to the
[asynchronous client](package.md#asynchronous-client), or
{% else %}
To send requests with your own HTTP code,
{% endif %}
prepare a request, send its method, address, headers
and body unchanged, and decode the answer. Decode failures too, do not
follow redirects, and do not log the headers: they contain your credentials. The endpoint is part of
the address. The other [settings](#client-settings) do not apply: time limits, the size of the
answer and repeated requests are up to your code.

Give the library the headers of the answer too. Only they say how long to wait before you
[send the invoice again](#resubmission):

=== "Rust"

    ```rust
    let response = HttpResponse::new(status, headers, body); // headers: pairs of a name and a value
    let result = request.decode_response(&response)?;
    ```

=== "Python"

    ```python
    # `answer` is a response of httpx.
    response = HttpResponse(answer.status_code, answer.headers, answer.content)
    result = request.decode_response(response)
    ```

=== "JavaScript"

    ```js
    // `answer` is a Response of `fetch`. With `node:https`, pass `answer.statusCode`, `answer.headers` and the body.
    const response = new HttpResponse(answer.status, answer.headers, new Uint8Array(await answer.arrayBuffer()));
    const result = request.decodeResponse(response);
    ```

=== "C#"

    ```csharp
    // `answer` is an HttpResponseMessage.
    using var response = ZatcaHttpResponse.Create(
        (ushort)answer.StatusCode, answer.Headers, await answer.Content.ReadAsByteArrayAsync());
    using var result = request.DecodeResponse(response);
    ```

=== "Kotlin"

    ```kotlin
    // `answer` is a Response of OkHttp.
    ZatcaHttpResponse.create(answer.code, answer.headers.toMultimap(), answer.body!!.bytes()).use { response ->
        request.decodeResponse(response).use { result -> println(result.outcome) }
    }
    ```

=== "Java"

    ```java
    // `answer` is a java.net.http.HttpResponse<byte[]>.
    try (ZatcaHttpResponse response = ZatcaHttpResponse.create(
             answer.statusCode(), answer.headers().map(), answer.body());
         ValidationResponse result = request.decodeResponse(response)) {
        System.out.println(result.getOutcome());
    }
    ```

=== "Dart"

    ```dart
    // `answer` is a Response of package:http.
    final response = ZatcaHttpResponse(
      status: answer.statusCode,
      headers: answer.headers,
      body: answer.bodyBytes,
    );
    final result = request.decodeResponse(response);
    ```

=== "C"

    ```c
    FatooraHttpResponse *response = NULL;
    FatooraValidationResponse *result = NULL;
    if (fatoora_http_response_new(http_status, body, body_len, &response, &error) == FATOORA_OK) {
        if (retry_after) /* NULL if the answer does not have it, like most answers */
            fatoora_http_response_add_header(response, "Retry-After", retry_after, NULL);
        fatoora_invoice_request_decode_response(request, response, &result, &error);
    }
    fatoora_validation_response_free(result);
    fatoora_http_response_free(response);
    ```

    Call `fatoora_http_response_add_header` once for each header that the answer has. `Retry-After` and `Date` are the
    ones that matter here. Decode the answer even if a header cannot be added.

If the answer broke off, say so when you make the response: see [an answer that broke off](#incomplete-responses).
{% if slug == "c" %}`fatoora_invoice_request_decode`{% else %}`{{ name("decode") }}`{% endif %} is shorter and only takes the status and the body. So its error never says how long to wait, and the body has to be complete.

## Calls

=== "Rust"

    The types are in `fatoora_core::api`.
    `ZatcaClient::new(environment)` returns `Result<ZatcaClient, ZatcaError>`.
    `ZatcaClient::with_timeout(environment, timeout: Duration)` also sets the timeout, and
    `ZatcaClient::builder(environment)` sets [everything else](#client-settings). A timeout is a `ZatcaError::NetworkError`, or a
    `ZatcaError::ResponseRead` while the answer is being read. Both are `ErrorKind::Network`. All
    three take an `Environment` or a `Config`. If no connection was made, the error is
    `ZatcaError::ConnectFailed`, and nothing was sent.
    The methods are async, so call them with `.await` on Tokio.

    ### HTTP operations

    | Method on `client` | Returns after `.await` |
    | --- | --- |
    | `request_compliance_csid(csr: &Csr, otp: &str)` | `Result<ComplianceCsid, ZatcaError>` |
    | `request_production_csid(ccsid: &ComplianceCsid)` | `Result<ProductionCsid, ZatcaError>` |
    | `renew_csid(pcsid: &ProductionCsid, csr: &Csr, otp: &str, accept_language: Option<&str>)` | `Result<RenewalOutcome, ZatcaError>` |
    | `check_invoice_compliance(invoice: &SignedInvoice, credentials: &ComplianceCsid)` | `Result<ValidationResponse, ZatcaError>` |
    | `report_simplified_invoice(invoice: &SignedInvoice, credentials: &ProductionCsid, accept_language: Option<&str>)` | `Result<ValidationResponse, ZatcaError>` |
    | `clear_standard_invoice(invoice: &SignedInvoice, credentials: &ProductionCsid, accept_language: Option<&str>)` | `Result<ValidationResponse, ZatcaError>` |
    | `report_standard_invoice(invoice: &SignedInvoice, credentials: &ProductionCsid, accept_language: Option<&str>)`: only [while clearance is disabled](#clearance-disabled) | `Result<ValidationResponse, ZatcaError>` |

    ### Credentials

    `ProductionCsid::new(env, request_id, token, secret)` creates production credentials, and
    `ComplianceCsid::new` compliance credentials. They are aliases for `CsidCredentials<Production>`
    and `CsidCredentials<Compliance>`. Arguments are `Environment`,
    `Option<String>`, and two `impl Into<String>` values.

    | Accessor | Returns |
    | --- | --- |
    | `credentials.env()` | `Environment` |
    | `credentials.request_id()` | `Option<&str>` |
    | `credentials.binary_security_token()` / `credentials.secret()` | `&str` |
    | `credentials.certificate()` | `Result<Certificate, CertificateError>`, read from the [binary security token](invoice-signing.md#binary-security-token) |

    `RenewalOutcome` is `ComplianceRequired(ComplianceCsid)` or `Renewed(ProductionCsid)`.

    ### Responses

    | Method | Returns |
    | --- | --- |
    | `response.http_status()` | `Option<u16>` |
    | `response.outcome()` | `InvoiceOutcome::{Accepted, Rejected, Unknown, Duplicate}` |
    | `response.should_resend_to_confirm()` | `bool`. Whether [sending the invoice again](#resubmission) tells you what happened |
    | `response.ensure_accepted()` | `Result<(), ZatcaError>` |
    | `response.validation_results()` | `&ValidationResults` |
    | `response.reporting_status()` | `Option<&ReportingStatus>`: `Reported`, `NotReported`, `Other(String)` |
    | `response.clearance_status()` | `Option<&ClearanceStatus>`: `Cleared`, `NotCleared`, `Other(String)` |
    | `response.qr_seller_status()` / `qr_buyer_status()` | `Option<&str>` |
    | `response.match_cleared_invoice(&submitted)` | `Result<Option<ClearedInvoice>, ZatcaError>`: see [the cleared invoice](#cleared-invoice) |
    | `cleared.xml()` / `into_xml()` | `&str` / `String` |
    | `cleared.uuid()` / `invoice_hash()` / `qr_code()` | `&InvoiceUuid` / `&InvoiceHash` / `&str` |
    | `cleared.verify_signature()` | `Result<(), ZatcaError>` |
    | `cleared.signer_certificate()` | `Result<Certificate, ZatcaError>`: see [who signed](#cleared-invoice-signer) |
    | `response.cleared_invoice_base64()` | `Option<&str>` |
    | `response.cleared_invoice_xml()` | `Result<Option<String>, ZatcaError>` |
    | `results.status()` | `Option<&ValidationStatus>`: `Pass`, `Warning`, `Error`, `Other(String)` |
    | `results.info_messages()` / `warning_messages()` / `error_messages()` | `&[ValidationMessage]` |
    | `message.message_type()` | `Option<&MessageType>`: `Info`, `Warning`, `Error`, `Other(String)` |
    | `message.status()` | `Option<&ValidationStatus>` |
    | `message.code()` / `category()` / `message()` | `Option<&str>` |

    A status this version does not know is `Other`, with ZATCA's text. `as_str()` gives the text of
    any status. A response you serialize and read back has no HTTP status, so its outcome is
    `Unknown`: [store the answer](#stored-responses) instead. `ZatcaError::NotAccepted` retains the response. For HTTP failures,
    `ZatcaError::http_status()` provides the status when available;
    `HttpResponseError::body()` and `validation_response()` hold the body
    and the parsed response, if any. `Debug` leaves the cleared invoice and these bodies out, so you
    can log an error.

    ### Stored responses { #stored-response-functions }

    | Function | Returns |
    | --- | --- |
    | `ValidationResponse::decode_response(operation: InvoiceOperation, response: &HttpResponse)` | `Result<ValidationResponse, ZatcaError>` |
    | `ComplianceCsid::decode_response(env: Environment, response: &HttpResponse)` | `Result<ComplianceCsid, ZatcaError>` |
    | `ProductionCsid::decode_response(env: Environment, response: &HttpResponse)` | `Result<ProductionCsid, ZatcaError>` |
    | `RenewalOutcome::decode_response(env: Environment, response: &HttpResponse)` | `Result<RenewalOutcome, ZatcaError>` |

    `InvoiceOperation` is `Reporting`, `Clearance`, `Compliance` or `StandardReporting`. It implements `Serialize` and
    `Deserialize`, and more operations can be added. Make the `HttpResponse` [from what you stored](#incomplete-responses). These functions also work on `wasm32` targets. See [Reading a stored response](#stored-responses).

    ### Prepared requests

    Prefix each HTTP method above with `prepare_` and use the same arguments. These
    synchronous methods return `Result<ComplianceRequest, ZatcaError>` for CSR issuance,
    `Result<ProductionRequest, ZatcaError>` for production issuance,
    `Result<RenewalRequest, ZatcaError>` for renewal, and
    `Result<InvoiceRequest, ZatcaError>` for invoice operations.

    `prepared.request()` borrows an `HttpRequest`. Its `method()` and `url()` return
    `&str`, `headers()` returns `&[(String, String)]`, and `body()` returns `&[u8]`.
    `operation()` on an `InvoiceRequest` returns its `InvoiceOperation`, and `env()` on the other
    requests returns their `Environment`.
    `prepared.decode(status: u16, body: &[u8])` returns the corresponding response,
    credentials or `RenewalOutcome` in `Result<_, ZatcaError>`.
    `client.send(&prepared)` returns `Result<HttpResponse, ZatcaError>` after `.await`. It takes any
    `&impl AsRef<HttpRequest>`, so a prepared request or its `HttpRequest`.
    `prepared.decode_response(&response)` decodes [what it returns](#send).
    `HttpResponse::new(status, headers, body)` makes one yourself, from
    [your own HTTP client](#http-failures-and-custom-transport) or for a test. The request owns its data, so it can outlive the client, invoice and credentials.

=== "Python"

    Import `ZatcaClient`, `ComplianceCsid`, `ProductionCsid`, and
    `InvoiceOutcome` from `fatoora`. Construct `ZatcaClient(config: Config)`, with
    [settings](#client-settings) as keyword arguments. Calls block until they finish.

    ### HTTP operations

    | Method on `client` | Returns |
    | --- | --- |
    | `request_compliance_csid(csr: Csr, otp: str)` | `ComplianceCsid` |
    | `request_production_csid(ccsid: ComplianceCsid)` | `ProductionCsid` |
    | `renew_csid(pcsid: ProductionCsid, csr: Csr, otp: str, accept_language: Optional[str] = None)` | `RenewalOutcome` |
    | `check_invoice_compliance(invoice: SignedInvoice, ccsid: ComplianceCsid)` | `ValidationResponse` |
    | `report_simplified_invoice(invoice: SignedInvoice, pcsid: ProductionCsid, *, accept_language: Optional[str] = None)` | `ValidationResponse` |
    | `clear_standard_invoice(invoice: SignedInvoice, pcsid: ProductionCsid, *, accept_language: Optional[str] = None)` | `ValidationResponse` |
    | `report_standard_invoice(invoice: SignedInvoice, pcsid: ProductionCsid, *, accept_language: Optional[str] = None)`: only [while clearance is disabled](#clearance-disabled) | `ValidationResponse` |

    `accept_language` is keyword-only.

    ### Credentials

    `ComplianceCsid(env: Environment, *, token: str, secret: str, request_id: Optional[str] = None)`
    builds compliance credentials from stored values; `ProductionCsid(...)` takes the
    same arguments. The `env` property is an `Environment`; `binary_security_token` and
    `secret` are `str`; `request_id` is `Optional[str]`, `None` when absent.
    The `certificate` property is the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token).

    `RenewalOutcome` is `ComplianceRequired` or `Renewed`. Both have `credentials`: a
    `ComplianceCsid` or a `ProductionCsid`.

    ### Responses

    | Property or method | Value |
    | --- | --- |
    | `response.http_status` | `Optional[int]` |
    | `response.outcome` | `InvoiceOutcome.ACCEPTED`, `.REJECTED`, `.UNKNOWN`, or `.DUPLICATE` |
    | `response.should_resend_to_confirm` | `bool`. Whether [sending the invoice again](#resubmission) tells you what happened |
    | `response.ensure_accepted()` | `None`; raises `ApiError` if not accepted. |
    | `response.validation_results` | `ValidationResults` |
    | `response.reporting_status` | `Optional[ReportingStatus]`: `REPORTED`, `NOT_REPORTED` |
    | `response.clearance_status` | `Optional[ClearanceStatus]`: `CLEARED`, `NOT_CLEARED` |
    | `response.qr_seller_status` / `qr_buyer_status` | `Optional[str]` |
    | `response.match_cleared_invoice(submitted)` | `Optional[ClearedInvoice]`: see [the cleared invoice](#cleared-invoice) |
    | `cleared.xml` / `uuid` / `invoice_hash` / `qr_code` | `str` |
    | `cleared.verify_signature()` | `None`; raises `ClearedInvoiceError` if the check fails. |
    | `cleared.signer_certificate` | `Certificate` (property): see [who signed](#cleared-invoice-signer) |
    | `response.cleared_invoice_base64` | `Optional[str]` |
    | `response.cleared_invoice_xml` | `Optional[str]`; raises `ClearedInvoiceError` for invalid content. |
    | `results.status` | `Optional[ValidationStatus]`: `PASS`, `WARNING`, `ERROR` |
    | `results.info_messages` / `warning_messages` / `error_messages` | `list[ValidationMessage]` |
    | `message.message_type` | `Optional[MessageType]`: `INFO`, `WARNING`, `ERROR` |
    | `message.status` | `Optional[ValidationStatus]` |
    | `message.code` / `category` / `message` | `Optional[str]` |

    The status enums are `str` subclasses whose values are the wire text, so
    `response.reporting_status == "REPORTED"` holds. A value this version does not
    recognize is a member whose `name` is `"OTHER"` and whose `value` is the text ZATCA sent.

    ### Stored responses { #stored-response-functions }

    | Function | Returns |
    | --- | --- |
    | `ValidationResponse.decode_response(operation: InvoiceOperation, response: HttpResponse)` | `ValidationResponse` |
    | `ComplianceCsid.decode_response(env: Environment, response: HttpResponse)` | `ComplianceCsid` |
    | `ProductionCsid.decode_response(env: Environment, response: HttpResponse)` | `ProductionCsid` |
    | `decode_renewal_response(env: Environment, response: HttpResponse)` | `RenewalOutcome` |

    `InvoiceOperation` is `REPORTING`, `CLEARANCE`, `COMPLIANCE` or `STANDARD_REPORTING`. The functions raise the same errors
    as the client, a `ValueError` for a number that is not in the enum, and a `TypeError` for a member
    of another enum. Make the `HttpResponse` [from what you stored](#incomplete-responses). See [Reading a stored response](#stored-responses).

    ### Prepared requests

    Prefix each HTTP method above with `prepare_` and use the same arguments. These methods send
    nothing. They return an `InvoiceRequest` for invoices, and a `ComplianceRequest`,
    `ProductionRequest` or `RenewalRequest` for credentials.

    | Member | Value |
    | --- | --- |
    | `client.send(request)` | `HttpResponse`: [the answer as it came](#send) |
    | `request.decode_response(response)` | What the HTTP method returns, from an `HttpResponse` |
    | `HttpResponse(status: int, headers, body: bytes, *, is_complete: bool = True, exceeded_limit: int | None = None)` | An answer to [your own HTTP client](#http-failures-and-custom-transport). `headers` has `items()`, like those of most HTTP libraries, or is pairs of a name and a value. |
    | `request.decode(status: int, body: bytes)` | What the HTTP method returns, without the headers |
    | `request.method` / `url` / `body` | `str` / `str` / `bytes` |
    | `request.headers` | `list[tuple[str, str]]`. They contain your credentials, so do not log them. |
    | `request.operation` | The `InvoiceOperation` of an `InvoiceRequest` |
    | `request.env` | The `Environment` of the others |

    ### Asynchronous client

    `AsyncZatcaClient(config: Config, *, timeout=None, connect_timeout=None, max_response_bytes=None, endpoint=None, proxy=None, http_client: Optional[httpx.AsyncClient] = None)`
    has the same operations as `async def` methods. Its `prepare_` methods are not `async`, but `send` is. Install it with
    `pip install "fatoority[async]"`. See [Asynchronous client](package.md#asynchronous-client).

=== "JavaScript"

    Import `ZatcaClient`, `ComplianceCsid`, `ProductionCsid`, and `InvoiceOutcome`
    from `fatoority`. Create `new ZatcaClient(config, options)`. The
    [options](#client-settings) can be left out. Calls return promises; use `await`.

    ### HTTP operations

    | Method on `client` | Promise resolves to |
    | --- | --- |
    | `requestComplianceCsid(csr, otp, options = {})` | `ComplianceCsid` |
    | `requestProductionCsid(credentials, options = {})` | `ProductionCsid` |
    | `renewCsid(credentials, csr, otp, acceptLanguage = null, options = {})` | `RenewalOutcome` |
    | `checkInvoiceCompliance(invoice, credentials, options = {})` | `ValidationResponse` |
    | `reportSimplifiedInvoice(invoice, credentials, acceptLanguage = null, options = {})` | `ValidationResponse` |
    | `clearStandardInvoice(invoice, credentials, acceptLanguage = null, options = {})` | `ValidationResponse` |
    | `reportStandardInvoice(invoice, credentials, acceptLanguage = null, options = {})`: only [while clearance is disabled](#clearance-disabled) | `ValidationResponse` |

    Every `options` takes `{ signal: AbortSignal }`, which you can use to
    cancel a call or limit its time. For browsers, CORS and your own `fetch`, see
    [API requests](package.md#api-requests).

    ### Credentials

    `ComplianceCsid.create(environment, requestId, token, secret)` returns compliance
    credentials; `ProductionCsid.create` returns production credentials. Pass an `Environment`
    (`Environment.NonProduction`, `.Simulation`, or `.Production`), a string or `null`
    request ID, and string token/secret. The `env` property is the `Environment`;
    `binarySecurityToken` and `secret` are strings and `requestId` is a string or `null`.
    `certificate()` returns the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token).

    `RenewalOutcome` is a plain object. Its `kind` is `'ComplianceRequired'` or `'Renewed'`, and its
    `credentials` are a `ComplianceCsid` or a `ProductionCsid`.

    ### Responses

    | Member | Value |
    | --- | --- |
    | `response.httpStatus` | Number or `null` |
    | `response.outcome` | `InvoiceOutcome.Accepted`, `.Rejected`, `.Unknown`, or `.Duplicate` |
    | `response.shouldResendToConfirm` | `boolean`. Whether [sending the invoice again](#resubmission) tells you what happened |
    | `response.ensureAccepted()` | `undefined`; throws unless accepted. |
    | `response.validationResults()` | `ValidationResults` |
    | `response.reportingStatus` | `ReportingStatus` (`Reported`, `NotReported`, `Unknown`) or `null` |
    | `response.clearanceStatus` | `ClearanceStatus` (`Cleared`, `NotCleared`, `Unknown`) or `null` |
    | `response.reportingStatusRaw` / `clearanceStatusRaw` / `qrSellerStatus` / `qrBuyerStatus` | String or `null` |
    | `response.matchClearedInvoice(submitted)` | `ClearedInvoice` or `null`: see [the cleared invoice](#cleared-invoice) |
    | `cleared.xml` / `uuid` / `invoiceHash` / `qrCode` | String |
    | `cleared.verifySignature()` | `undefined`; throws `ClearedInvoiceError` if the check fails. |
    | `cleared.signerCertificate()` | `Certificate`: see [who signed](#cleared-invoice-signer) |
    | `response.clearedInvoiceBase64` / `clearedInvoiceXml` | String or `null`; reading the XML can throw. |
    | `results.status` | `ValidationStatus` (`Pass`, `Warning`, `Error`, `Unknown`) or `null` |
    | `results.statusRaw` | String or `null` |
    | `results.infos()` / `warnings()` / `errors()` | Array of `ValidationMessage` |
    | `message.messageType` | `MessageType` (`Info`, `Warning`, `Error`, `Unknown`) or `null` |
    | `message.status` | `ValidationStatus` or `null` |
    | `message.messageTypeRaw` / `statusRaw` / `code` / `category` / `message` | String or `null` |

    Status enums are `null` when the field is absent and `Unknown` when it is
    present but not recognized by this version; the matching `*Raw`
    property holds the exact text. Compare with `=== ReportingStatus.Reported`, or read
    the name from `.value`.

    ### Stored responses { #stored-response-functions }

    | Function | Returns |
    | --- | --- |
    | `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
    | `decodeRenewalResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.Reporting`, `.Clearance`, `.Compliance` or `.StandardReporting`, and `response` is
    an `HttpResponse` that you make [from what you stored](#incomplete-responses). The functions throw the same errors as
    the client, and a `TypeError` for another type of response. See
    [Reading a stored response](#stored-responses).

    ### Prepared requests

    Each method above has a `prepare` counterpart with the same arguments, without `options`:
    `prepareRequestComplianceCsid`, `prepareRequestProductionCsid`, `prepareRenewCsid`,
    `prepareCheckInvoiceCompliance`, `prepareReportSimplifiedInvoice`,
    `prepareClearStandardInvoice` and `prepareReportStandardInvoice`. They send nothing, and are not promises. They return
    `ComplianceRequest`, `ProductionRequest`, `RenewalRequest`, or `InvoiceRequest`
    according to the operation.

    `await client.send(request, options = {})` gives you [the answer as it came](#send), an `HttpResponse`.
    `request.decodeResponse(response)` returns what the method above returns.
    `new HttpResponse(status, headers, body, { isComplete: true, exceededLimit: null })` makes one from [your own HTTP code](#http-failures-and-custom-transport). You can leave out the options.

    `request.method`, `url`, and `headersJson` are strings; `body()` returns
    `Bytes`; `toUint8Array()` copies it. `request.operation` is the `InvoiceOperation` of an
    `InvoiceRequest`, and `request.env` the `Environment` of the others. `request.decode(status, body)` takes an HTTP
    status number and a `Uint8Array` and returns the corresponding credentials or validation response.
    `await sendPrepared(request, { fetch, signal, timeoutMs, maxResponseBytes })` sends and decodes in one
    step, with a `fetch` for this request. For a renewal, all of them give you the same
    [`RenewalOutcome`](#renewal).

=== "C#"

    `ZatcaClient.Create(config: Config)` returns a client;
    `ZatcaClient.WithTimeout(config, timeout: TimeSpan)` also sets the timeout, and
    `ZatcaClient.Create(config, options)` sets [everything else](#client-settings).
    A request that takes longer throws a `NetworkException`. Zero, a negative time or a very long one
    throws an `ArgumentOutOfRangeException`.
    Calls block until they finish. Dispose the client, credentials, responses, results and messages with `using`.

    ### HTTP operations

    | Method on `client` | Inputs in order | Returns |
    | --- | --- | --- |
    | `RequestComplianceCsid` | `Csr csr`, `string otp` | `ComplianceCsid` |
    | `RequestProductionCsid` | `ComplianceCsid credentials` | `ProductionCsid` |
    | `RenewCsid` | `ProductionCsid credentials`, `Csr csr`, `string otp`, `string? acceptLanguage` | `RenewalOutcome` |
    | `CheckInvoiceCompliance` | `SignedInvoice invoice`, `ComplianceCsid credentials` | `ValidationResponse` |
    | `ReportSimplifiedInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `string? acceptLanguage` | `ValidationResponse` |
    | `ClearStandardInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `string? acceptLanguage` | `ValidationResponse` |
    | `ReportStandardInvoice`, only [while clearance is disabled](#clearance-disabled) | `SignedInvoice invoice`, `ProductionCsid credentials`, `string? acceptLanguage` | `ValidationResponse` |

    Pass `null` for the default language.

    ### Credentials

    `ComplianceCsid.Create(environment, requestId, token, secret)` returns
    compliance credentials; `ProductionCsid.Create` returns production credentials.
    Pass a `ZatcaEnvironment` (`NonProduction`, `Simulation`, or `Production`), a
    nullable `string` request ID, and `string` token/secret. The `Env` property
    returns `ZatcaEnvironment`; `BinarySecurityToken` and `Secret` return `string`;
    `RequestId` returns `string?`.
    `Certificate()` returns the `Certificate` in the [binary security token](invoice-signing.md#binary-security-token).
    Dispose it.

    `RenewalOutcome` is a `RenewalOutcome.ComplianceRequired` or a `RenewalOutcome.Renewed`. Both
    have `Credentials`: a `ComplianceCsid` or a `ProductionCsid`. Dispose those; the outcome itself
    needs no `using`.

    ### Responses

    | Member | Returns |
    | --- | --- |
    | `response.HttpStatus` | `ushort?` |
    | `response.Outcome` | `InvoiceOutcome` (`Accepted`, `Rejected`, `Unknown`, `Duplicate`) |
    | `response.ShouldResendToConfirm` | `bool`. Whether [sending the invoice again](#resubmission) tells you what happened |
    | `response.EnsureAccepted()` | No value; throws unless accepted. |
    | `response.ValidationResults()` | `ValidationResults` |
    | `response.ReportingStatus` | `ReportingStatus?` (`Reported`, `NotReported`, `Unknown`) |
    | `response.ClearanceStatus` | `ClearanceStatus?` (`Cleared`, `NotCleared`, `Unknown`) |
    | `response.ReportingStatusRaw` / `ClearanceStatusRaw` / `QrSellerStatus` / `QrBuyerStatus` | `string?` |
    | `response.MatchClearedInvoice(submitted)` | `ClearedInvoice?`: see [the cleared invoice](#cleared-invoice). Dispose it. |
    | `cleared.Xml` / `Uuid` / `InvoiceHash` / `QrCode` | `string` |
    | `cleared.VerifySignature()` | No value; throws if the check fails. |
    | `cleared.SignerCertificate()` | `Certificate`: see [who signed](#cleared-invoice-signer). Dispose it. |
    | `response.ClearedInvoiceBase64` / `ClearedInvoiceXml` | `string?`; XML decoding can throw. |
    | `results.Status` | `ValidationStatus?` (`Pass`, `Warning`, `Error`, `Unknown`) |
    | `results.StatusRaw` | `string?` |
    | `results.Infos` / `Warnings` / `Errors` | `IReadOnlyList<ValidationMessageData>`, with nothing to dispose |
    | `message.MessageType` | `MessageType?` (`Info`, `Warning`, `Error`, `Unknown`) |
    | `message.Status` | `ValidationStatus?` |
    | `message.MessageTypeRaw` / `StatusRaw` / `Code` / `Category` / `Message` | `string?` |

    Status enums are `null` when the field is absent and `Unknown` when it is present
    but not recognized by this version; the matching `*Raw` property returns
    the exact text.

    ### Stored responses { #stored-response-functions }

    | Method | Returns |
    | --- | --- |
    | `ValidationResponse.DecodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.DecodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.DecodeResponse(environment, response)` | `ProductionCsid` |
    | `RenewalOutcome.DecodeResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.Reporting`, `Clearance`, `Compliance` or `StandardReporting`, `environment` is a
    `ZatcaEnvironment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](#incomplete-responses). The methods throw the same
    exceptions as the client, and an `ArgumentOutOfRangeException` for a number that is not in the enum. See [Reading a stored response](#stored-responses).

    ### Prepared requests

    Use the seven methods `PrepareRequestComplianceCsid`,
    `PrepareRequestProductionCsid`, `PrepareRenewCsid`,
    `PrepareCheckInvoiceCompliance`, `PrepareReportSimplifiedInvoice`,
    `PrepareClearStandardInvoice` and `PrepareReportStandardInvoice` with the same inputs as their HTTP
    counterparts. They return `ComplianceRequest` for compliance credentials,
    `ProductionRequest` for production credentials, `RenewalRequest` for renewal, and
    `InvoiceRequest` for invoice operations, without sending HTTP.

    The `request.Method`, `Url`, and `HeadersJson` properties
    return `string`; `Body()` returns owned `Bytes`. `Operation` is the `InvoiceOperation` of an
    `InvoiceRequest`, and `Env` the `ZatcaEnvironment` of the others.
    `request.Decode(status, body)` accepts `ushort` HTTP status and
    `byte[]` response body, and returns what the HTTP counterpart returns.
    `client.Send(request)` returns a `ZatcaHttpResponse`, [the answer as it came](#send), and
    `request.DecodeResponse(response)` decodes it. Dispose both.
    `ZatcaHttpResponse.Create(status, headers, body, isComplete = true, exceededLimit = null)` makes one from
    [your own HTTP client](#http-failures-and-custom-transport), with
    `IEnumerable<KeyValuePair<string, IEnumerable<string>>>` for the headers.
    A prepared request owns its data, so you can dispose the inputs first.

=== "Kotlin"

    `ZatcaClient.create(config)` takes a `Config` and returns a client. It has
    [settings](#client-settings) as named arguments. `ZatcaClient.withTimeout(config, timeout)` is the
    same as `create` with a `timeout`. A call that takes longer than the timeout throws a
    `NetworkException`. Zero, a negative time or a very long one throws an `IllegalArgumentException`.
    Calls block until they finish. Close the client, credentials, responses, results and messages with `use`.

    ### HTTP operations

    | Method on `client` | Inputs in order | Returns |
    | --- | --- | --- |
    | `requestComplianceCsid` | `csr: Csr`, `otp: String` | `ComplianceCsid` |
    | `requestProductionCsid` | `credentials: ComplianceCsid` | `ProductionCsid` |
    | `renewCsid` | `credentials: ProductionCsid`, `csr: Csr`, `otp: String`, `acceptLanguage: String?` | `RenewalOutcome` |
    | `checkInvoiceCompliance` | `invoice: SignedInvoice`, `credentials: ComplianceCsid` | `ValidationResponse` |
    | `reportSimplifiedInvoice` | `invoice: SignedInvoice`, `credentials: ProductionCsid`, `acceptLanguage: String?` | `ValidationResponse` |
    | `clearStandardInvoice` | `invoice: SignedInvoice`, `credentials: ProductionCsid`, `acceptLanguage: String?` | `ValidationResponse` |
    | `reportStandardInvoice`, only [while clearance is disabled](#clearance-disabled) | `invoice: SignedInvoice`, `credentials: ProductionCsid`, `acceptLanguage: String?` | `ValidationResponse` |

    You can leave out the language.

    ### Credentials

    `ComplianceCsid.create(environment, requestId, token, secret)` returns
    compliance credentials; `ProductionCsid.create` returns production credentials.
    Pass an `Environment` (`NonProduction`, `Simulation`, or `Production`), a nullable
    `String` request ID, and `String` token/secret. The `env` property is an
    `Environment`; `binarySecurityToken`, `secret` and the nullable `requestId` are
    `String` properties.
    `certificate()` returns the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token). Close it.

    `RenewalOutcome` is a sealed class: `RenewalOutcome.ComplianceRequired` or
    `RenewalOutcome.Renewed`. Both have `credentials`: a `ComplianceCsid` or a `ProductionCsid`.
    Close those; the outcome itself has no `close`.

    ### Responses

    | Member | Returns |
    | --- | --- |
    | `response.httpStatus` | `Int?` |
    | `response.outcome` | `InvoiceOutcome` (`Accepted`, `Rejected`, `Unknown`, `Duplicate`) |
    | `response.shouldResendToConfirm` | `Boolean`. Whether [sending the invoice again](#resubmission) tells you what happened |
    | `response.ensureAccepted()` | No value; throws unless accepted. |
    | `response.validationResults()` | `ValidationResults` |
    | `response.reportingStatus` | Nullable `ReportingStatus` (`Reported`, `NotReported`, `Unknown`) |
    | `response.clearanceStatus` | Nullable `ClearanceStatus` (`Cleared`, `NotCleared`, `Unknown`) |
    | `response.reportingStatusRaw` / `clearanceStatusRaw` / `qrSellerStatus` / `qrBuyerStatus` | `String?` |
    | `response.matchClearedInvoice(submitted)` | `ClearedInvoice?`: see [the cleared invoice](#cleared-invoice). Close it. |
    | `cleared.xml` / `uuid` / `invoiceHash` / `qrCode` | `String` |
    | `cleared.verifySignature()` | No value; throws `ClearedInvoiceException` if the check fails. |
    | `cleared.signerCertificate()` | `Certificate`: see [who signed](#cleared-invoice-signer). Close it. |
    | `response.clearedInvoiceBase64` / `clearedInvoiceXml` | `String?`; XML decoding can throw. |
    | `results.status` | Nullable `ValidationStatus` (`Pass`, `Warning`, `Error`, `Unknown`) |
    | `results.statusRaw` | `String?` |
    | `results.infos` / `warnings` / `errors` | `List<ValidationMessageData>`, with nothing to close |
    | `message.messageType` | Nullable `MessageType` (`Info`, `Warning`, `Error`, `Unknown`) |
    | `message.status` | Nullable `ValidationStatus` |
    | `message.messageTypeRaw` / `statusRaw` / `code` / `category` / `message` | `String?` |

    Status enums are `null` when the field is absent and `Unknown` when it is present
    but not recognized by this version; the matching `*Raw` property holds
    the exact text.

    ### Stored responses { #stored-response-functions }

    | Method | Returns |
    | --- | --- |
    | `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
    | `RenewalOutcome.decodeResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.Reporting`, `Clearance`, `Compliance` or `StandardReporting`, `environment` is an
    `Environment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](#incomplete-responses). The methods throw the same exceptions as
    the client. See [Reading a stored response](#stored-responses).

    ### Prepared requests

    Use the seven methods `prepareRequestComplianceCsid`,
    `prepareRequestProductionCsid`, `prepareRenewCsid`,
    `prepareCheckInvoiceCompliance`, `prepareReportSimplifiedInvoice`,
    `prepareClearStandardInvoice` and `prepareReportStandardInvoice` with the same inputs as their HTTP
    counterparts. They return `ComplianceRequest` for compliance credentials,
    `ProductionRequest` for production credentials, `RenewalRequest` for renewal, and
    `InvoiceRequest` for invoice operations, without sending HTTP.

    The `request.method`, `url`, and `headersJson` properties
    are `String`; `body()` returns owned `Bytes`. `operation` is the `InvoiceOperation` of an
    `InvoiceRequest`, and `env` the `Environment` of the others.
    `request.decode(status, body)` accepts `Int` HTTP status and
    `ByteArray` response body, and returns what the HTTP counterpart returns.
    `client.send(request)`, or `client.sendAsync(request)` in a coroutine, returns a `ZatcaHttpResponse`,
    [the answer as it came](#send), and `request.decodeResponse(response)` decodes it. Close both.
    `ZatcaHttpResponse.create(status, headers, body)` makes one, complete unless you add `false` or the limit that it exceeded, from
    [your own HTTP client](#http-failures-and-custom-transport), with a `Map<String, List<String>>` for the headers.
    A prepared request owns its data, so you can close the client and inputs first.

=== "Java"

    `ZatcaClient.create(config)` takes `Config` and
    returns a client; `ZatcaClient.withTimeout(config, Duration.ofSeconds(30))` takes a
    `java.time.Duration` as the timeout. A `ZatcaClientBuilder` sets
    [everything else](#client-settings). A call that takes longer throws a
    `NetworkException`. Zero, a negative time or a very long one throws an `IllegalArgumentException`.
    Calls block until they finish. Close the client, credentials, responses, results and messages.

    ### HTTP operations

    | Method on `client` | Inputs in order | Returns |
    | --- | --- | --- |
    | `requestComplianceCsid` | `Csr csr`, `String otp` | `ComplianceCsid` |
    | `requestProductionCsid` | `ComplianceCsid credentials` | `ProductionCsid` |
    | `renewCsid` | `ProductionCsid credentials`, `Csr csr`, `String otp`, `String acceptLanguage` | `RenewalOutcome` |
    | `checkInvoiceCompliance` | `SignedInvoice invoice`, `ComplianceCsid credentials` | `ValidationResponse` |
    | `reportSimplifiedInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |
    | `clearStandardInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |
    | `reportStandardInvoice`, only [while clearance is disabled](#clearance-disabled) | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |

    You can leave out the language.

    ### Credentials

    `ComplianceCsid.create(environment, requestId, token, secret)` returns
    compliance credentials; `ProductionCsid.create` returns production credentials.
    Pass an `Environment` (`NonProduction`, `Simulation`, or `Production`), a nullable
    `String` request ID, and `String` token/secret. `getEnv()` returns `Environment`;
    `getBinarySecurityToken()`, `getSecret()` and the nullable `getRequestId()`
    return `String`.
    `certificate()` returns the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token). Close it.

    ### Responses

    | Method | Returns |
    | --- | --- |
    | `response.getHttpStatus()` | `Integer`, or `null` |
    | `response.getOutcome()` | `InvoiceOutcome` (`Accepted`, `Rejected`, `Unknown`, `Duplicate`) |
    | `response.shouldResendToConfirm()` | `boolean`. Whether [sending the invoice again](#resubmission) tells you what happened |
    | `response.ensureAccepted()` | No value; throws unless accepted. |
    | `response.validationResults()` | `ValidationResults` |
    | `response.getReportingStatus()` | Nullable `ReportingStatus` (`Reported`, `NotReported`, `Unknown`) |
    | `response.getClearanceStatus()` | Nullable `ClearanceStatus` (`Cleared`, `NotCleared`, `Unknown`) |
    | `response.getReportingStatusRaw()` / `getClearanceStatusRaw()` / `getQrSellerStatus()` / `getQrBuyerStatus()` | Nullable `String` |
    | `response.matchClearedInvoice(submitted)` | Nullable `ClearedInvoice`: see [the cleared invoice](#cleared-invoice). Close it. |
    | `cleared.getXml()` / `getUuid()` / `getInvoiceHash()` / `getQrCode()` | `String` |
    | `cleared.verifySignature()` | No value; throws `ClearedInvoiceException` if the check fails. |
    | `cleared.signerCertificate()` | `Certificate`: see [who signed](#cleared-invoice-signer). Close it. |
    | `response.getClearedInvoiceBase64()` / `getClearedInvoiceXml()` | Nullable `String`; XML decoding can throw. |
    | `results.getStatus()` | Nullable `ValidationStatus` (`Pass`, `Warning`, `Error`, `Unknown`) |
    | `results.getStatusRaw()` | Nullable `String` |
    | `results.getInfos()` / `getWarnings()` / `getErrors()` | `List<ValidationMessageData>`, with nothing to close |
    | `message.getMessageType()` | Nullable `MessageType` (`Info`, `Warning`, `Error`, `Unknown`) |
    | `message.getStatus()` | Nullable `ValidationStatus` |
    | `message.getMessageTypeRaw()` / `getStatusRaw()` / `getCode()` / `getCategory()` / `getMessage()` | Nullable `String` |

    Status enums are `null` when the field is absent and `Unknown` when it is present
    but not recognized by this version; the matching `get*Raw()` getter returns
    the exact text.

    ### Stored responses { #stored-response-functions }

    | Method | Returns |
    | --- | --- |
    | `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
    | `RenewalOutcome.decodeResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.Reporting`, `Clearance`, `Compliance` or `StandardReporting`, `environment` is an
    `Environment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](#incomplete-responses). The methods throw the same exceptions as
    the client. See [Reading a stored response](#stored-responses).

    ### Prepared requests

    Use the seven methods `prepareRequestComplianceCsid`,
    `prepareRequestProductionCsid`, `prepareRenewCsid`,
    `prepareCheckInvoiceCompliance`, `prepareReportSimplifiedInvoice`,
    `prepareClearStandardInvoice` and `prepareReportStandardInvoice` with the same inputs as their HTTP
    counterparts. They return `ComplianceRequest` for compliance credentials,
    `ProductionRequest` for production credentials, `RenewalRequest` for renewal, and
    `InvoiceRequest` for invoice operations, without sending HTTP.

    `request.getMethod()`, `getUrl()`, and `getHeadersJson()`
    return `String`; `body()` returns owned `Bytes`. `getOperation()` returns the `InvoiceOperation`
    of an `InvoiceRequest`, and `getEnv()` the `Environment` of the others.
    `request.decode(status, body)` accepts `int` HTTP status and
    `byte[]` response body, and returns what the HTTP counterpart returns.
    `client.send(request)` returns a `ZatcaHttpResponse`, [the answer as it came](#send), and
    `request.decodeResponse(response)` decodes it. Close both.
    `ZatcaHttpResponse.create(status, headers, body)` makes one, complete unless you add `false` or the limit that it exceeded, from
    [your own HTTP client](#http-failures-and-custom-transport), with a `Map<String, List<String>>` for the headers.
    A prepared request owns its data, so you can close the client and inputs first.

=== "Dart"

    `ZatcaClient(environment)` creates a client, with [settings](#client-settings) as named
    arguments. A request that takes longer than `timeout` throws `NetworkException`, and a zero,
    negative or too-long timeout throws `ArgumentError`. Pass `httpClient` for a proxy or your own
    certificate policy.

    HTTP methods return a `Future` and do not block the isolate. Arguments are read before
    the method returns, so you can dispose them while the request runs. `client.dispose()`
    stops running requests.

    ### HTTP operations

    | Method on `client` | Inputs in order | Returns a future of |
    | --- | --- | --- |
    | `requestComplianceCsid` | `Csr`, `String` OTP | `ComplianceCsid` |
    | `requestProductionCsid` | `ComplianceCsid` | `ProductionCsid` |
    | `renewCsid` | `ProductionCsid`, `Csr`, `String` OTP, `acceptLanguage:` | `RenewalOutcome` |
    | `checkInvoiceCompliance` | `SignedInvoice`, `ComplianceCsid` | `ValidationResponse` |
    | `reportSimplifiedInvoice` | `SignedInvoice`, `ProductionCsid`, `acceptLanguage:` | `ValidationResponse` |
    | `clearStandardInvoice` | `SignedInvoice`, `ProductionCsid`, `acceptLanguage:` | `ValidationResponse` |
    | `reportStandardInvoice`, only [while clearance is disabled](#clearance-disabled) | `SignedInvoice`, `ProductionCsid`, `acceptLanguage:` | `ValidationResponse` |

    Arguments with a colon are optional and named. `acceptLanguage` is a `String`.

    ### Credentials

    `ComplianceCsid` and `ProductionCsid` share one constructor shape:
    `ProductionCsid(environment: ..., binarySecurityToken: ..., secret: ..., requestId: ...)`,
    where `requestId` is optional. The same names are properties.
    `certificate()` returns the `Certificate` in the
    [binary security token](invoice-signing.md#binary-security-token). Call `dispose()` on
    it when you finish.

    `RenewalOutcome` is a sealed class: `ComplianceRequired` or `Renewed`. Both have `credentials`:
    a `ComplianceCsid` or a `ProductionCsid`.

    ### Responses

    A `ValidationResponse` is plain Dart data, with nothing to dispose.

    | Member | Type |
    | --- | --- |
    | `httpStatus` | `int?` |
    | `outcome` | `InvoiceOutcome` (`accepted`, `rejected`, `unknown`, `duplicate`) |
    | `shouldResendToConfirm` | `bool`. Whether [sending the invoice again](#resubmission) tells you what happened |
    | `ensureAccepted()` | No value; throws `ApiException` unless accepted |
    | `reportingStatus` / `clearanceStatus` | `ReportingStatus?` / `ClearanceStatus?` |
    | `reportingStatusRaw` / `clearanceStatusRaw` / `qrSellerStatus` / `qrBuyerStatus` | `String?` |
    | `matchClearedInvoice(submitted)` | `ClearedInvoice?`: see [the cleared invoice](#cleared-invoice) |
    | `cleared.xml` / `uuid` / `invoiceHash` / `qrCode` | `String` |
    | `cleared.verifySignature()` | No value; throws `ClearedInvoiceException` if the check fails |
    | `cleared.signerCertificate()` | `Certificate`: see [who signed](#cleared-invoice-signer) |
    | `clearedInvoiceBase64` / `clearedInvoiceXml` | `String?`; XML decoding can throw |
    | `validationResults.status` / `statusRaw` | `ValidationStatus?` / `String?` |
    | `validationResults.infos` / `warnings` / `errors` | `List<ValidationMessage>` |
    | `message.messageType` / `status` | `MessageType?` / `ValidationStatus?` |
    | `message.code` / `category` / `message` / `messageTypeRaw` / `statusRaw` | `String?` |

    Status enums are `null` when the field is absent and `unknown` when this version does
    not recognize the value; the matching `*Raw` property holds the exact text.

    ### Stored responses { #stored-response-functions }

    | Constructor | Creates |
    | --- | --- |
    | `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
    | `RenewalOutcome.decodeResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.reporting`, `clearance`, `compliance` or `standardReporting`, `environment` is an
    `Environment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](#incomplete-responses). They throw the same exceptions as
    the client. See [Reading a stored response](#stored-responses).

    ### Prepared requests

    Each HTTP method has a `prepare` counterpart with the same inputs, such as
    `prepareReportSimplifiedInvoice`. It returns a `PreparedRequest<T>` without sending
    anything. `client.send(request)` gives you [the answer as it came](#send), a `ZatcaHttpResponse`, and
    `request.decodeResponse(response)` decodes it. To use your own HTTP code, send its `method`, `url` (`Uri`), `headers` (`Map<String, String>`) and `body`
    (`Uint8List`) unchanged, then decode a
    [`ZatcaHttpResponse` of your own](#http-failures-and-custom-transport), or call `decode(status, body)`.
    Both return what the HTTP method returns. `environment` is the environment of the request, and
    `operation` the `InvoiceOperation`, or `null` for a request for credentials.
    Pass non-2xx responses through decoding too, and disable redirects. Do not log the
    headers: they contain credentials. Call `dispose()` afterwards.

=== "C"

    ### Client and credentials

    ```c
    FatooraStatus fatoora_zatca_client_new(
        const FatooraConfig *config, FatooraZatcaClient **out, FatooraError **error);
    FatooraStatus fatoora_zatca_client_with_timeout(
        const FatooraConfig *config, uint32_t timeout_ms, FatooraZatcaClient **out,
        FatooraError **error);
    FatooraStatus fatoora_zatca_client_request_compliance_csid(
        const FatooraZatcaClient *self, const FatooraCsr *csr, const char *otp,
        FatooraComplianceCsid **out, FatooraError **error);
    FatooraStatus fatoora_zatca_client_request_production_csid(
        const FatooraZatcaClient *self, const FatooraComplianceCsid *credentials,
        FatooraProductionCsid **out, FatooraError **error);
    FatooraStatus fatoora_zatca_client_renew_csid(
        const FatooraZatcaClient *self, const FatooraProductionCsid *credentials,
        const FatooraCsr *csr, const char *otp, const char *accept_language,
        FatooraRenewalOutcome **out, FatooraError **error);
    FatooraStatus fatoora_renewal_outcome_compliance_csid(
        const FatooraRenewalOutcome *self, FatooraComplianceCsid **out, FatooraError **error);
    FatooraStatus fatoora_renewal_outcome_production_csid(
        const FatooraRenewalOutcome *self, FatooraProductionCsid **out, FatooraError **error);
    FatooraStatus fatoora_zatca_client_check_invoice_compliance(
        const FatooraZatcaClient *self, const FatooraSignedInvoice *invoice,
        const FatooraComplianceCsid *credentials, FatooraValidationResponse **out,
        FatooraError **error);
    FatooraStatus fatoora_zatca_client_report_simplified_invoice(
        const FatooraZatcaClient *self, const FatooraSignedInvoice *invoice,
        const FatooraProductionCsid *credentials, const char *accept_language,
        FatooraValidationResponse **out, FatooraError **error);
    FatooraStatus fatoora_zatca_client_clear_standard_invoice(
        const FatooraZatcaClient *self, const FatooraSignedInvoice *invoice,
        const FatooraProductionCsid *credentials, const char *accept_language,
        FatooraValidationResponse **out, FatooraError **error);
    FatooraStatus fatoora_zatca_client_report_standard_invoice(
        const FatooraZatcaClient *self, const FatooraSignedInvoice *invoice,
        const FatooraProductionCsid *credentials, const char *accept_language,
        FatooraValidationResponse **out, FatooraError **error);
    FatooraStatus fatoora_compliance_csid_new(
        FatooraEnvironment environment, const char *request_id, const char *token,
        const char *secret, FatooraComplianceCsid **out, FatooraError **error);
    FatooraStatus fatoora_production_csid_new(
        FatooraEnvironment environment, const char *request_id, const char *token,
        const char *secret, FatooraProductionCsid **out, FatooraError **error);
    ```

    Calls block until they finish. `_with_timeout` also sets the timeout, in milliseconds. A
    slower request returns `FATOORA_NETWORK`. Zero is `FATOORA_INVALID_INPUT`. A
    `FatooraZatcaClientBuilder` sets [everything else](#client-settings).

    A `FatooraRenewalOutcome` has compliance or production credentials. The getter for the other
    kind writes `NULL` and returns `FATOORA_OK`.

    Environment values are `FATOORA_NON_PRODUCTION`, `FATOORA_SIMULATION`, and
    `FATOORA_PRODUCTION`. Any other enum value returns `FATOORA_INVALID_INPUT`.
    Use `NULL` for absent request ID or language.
    Credential getters start with `fatoora_compliance_csid_` or
    `fatoora_production_csid_`, take `const` credential pointer, output pointer, and
    `FatooraError **error`. `env` writes `FatooraEnvironment`; `request_id`, `binary_security_token`,
    and `secret` write owned `char *`, with `NULL` for absent request ID.
    `certificate` writes an owned `FatooraCertificate *`, read from the
    [binary security token](invoice-signing.md#binary-security-token); free it with
    `fatoora_certificate_free`.

    ### Responses

    Each getter takes `const FatooraValidationResponse *self`, the output argument
    below, then `FatooraError **error`. `ensure_accepted` takes only `self` and `error`.

    | Function | Output |
    | --- | --- |
    | `fatoora_validation_response_http_status` | `uint16_t *out`, `bool *has_value` |
    | `fatoora_validation_response_outcome` | `FatooraInvoiceOutcome *out` |
    | `fatoora_validation_response_should_resend_to_confirm` | `bool *out`. Whether [sending the invoice again](#resubmission) tells you what happened |
    | `fatoora_validation_response_ensure_accepted` | No output; `FATOORA_OK` only if accepted. |
    | `fatoora_validation_response_validation_results` | `FatooraValidationResults **out` |
    | `fatoora_validation_response_reporting_status` | `FatooraReportingStatus *out`, `bool *has_value` |
    | `fatoora_validation_response_reporting_status_raw` | `char **out` |
    | `fatoora_validation_response_clearance_status` | `FatooraClearanceStatus *out`, `bool *has_value` |
    | `fatoora_validation_response_clearance_status_raw` | `char **out` |
    | `fatoora_validation_response_qr_seller_status` | `char **out` |
    | `fatoora_validation_response_qr_buyer_status` | `char **out` |
    | `fatoora_validation_response_cleared_invoice_base64` | `char **out` |
    | `fatoora_validation_response_cleared_invoice_xml` | `char **out`; decoding can fail. |

    `fatoora_validation_response_match_cleared_invoice` also takes the submitted
    `FatooraSignedInvoice` and writes a `FatooraClearedInvoice`, or `NULL` if ZATCA accepted the
    invoice without returning it: see [the cleared invoice](#cleared-invoice). It is yours: free it with
    `fatoora_cleared_invoice_free`. It stays valid after you free the response. Its functions use
    the prefix `fatoora_cleared_invoice_`: `xml`, `uuid`, `invoice_hash` and `qr_code` write a
    `char **out`, `verify_signature` takes only `self` and `error`, and `signer_certificate`
    writes a `FatooraCertificate **out` that you free: see [who signed](#cleared-invoice-signer).

    Optional text returns `NULL` for absence, distinct from a present empty string.
    Status enum getters set `*has_value` to `false` when the field is absent; a present
    value this version does not recognize is written as the `*_UNKNOWN`
    enumerator (such as `FATOORA_REPORTING_STATUS_UNKNOWN`), and the `_raw` getter
    returns the exact text.
    Result getters use the `fatoora_validation_results_` prefix:
    `status(self, FatooraValidationStatus *out, bool *has_value, error)` returns the
    optional status and `status_raw(self, char **out, error)` its text;
    `info_len`, `warning_len`, and `error_len` use `size_t *out`;
    `info_message`, `warning_message`, and `error_message` take `self`, zero-based
    `size_t index`, `FatooraValidationMessage **out`, and `error`. Indexes must be below
    the corresponding length.

    Message getters use `fatoora_validation_message_` with suffixes `message_type_raw`,
    `code`, `category`, `message`, and `status_raw`. Each takes `self`, `char **out`, and
    `error`, returning optional owned text. `message_type` writes
    `FatooraMessageType *out` and `status` writes `FatooraValidationStatus *out`, each
    with `bool *has_value`.

    ### Stored responses { #stored-response-functions }

    ```c
    FatooraStatus fatoora_validation_response_decode_response(
        FatooraInvoiceOperation operation, const FatooraHttpResponse *response,
        FatooraValidationResponse **out, FatooraError **error);
    FatooraStatus fatoora_compliance_csid_decode_response(
        FatooraEnvironment environment, const FatooraHttpResponse *response,
        FatooraComplianceCsid **out, FatooraError **error);
    FatooraStatus fatoora_production_csid_decode_response(
        FatooraEnvironment environment, const FatooraHttpResponse *response,
        FatooraProductionCsid **out, FatooraError **error);
    FatooraStatus fatoora_renewal_outcome_decode_response(
        FatooraEnvironment environment, const FatooraHttpResponse *response,
        FatooraRenewalOutcome **out, FatooraError **error);
    ```

    `operation` is `FATOORA_OPERATION_REPORTING`, `FATOORA_OPERATION_CLEARANCE`, `FATOORA_OPERATION_COMPLIANCE` or
    `FATOORA_OPERATION_STANDARD_REPORTING`. Make the response
    [from what you stored](#incomplete-responses). It stays yours: you can free it before the result. The functions return the
    same status codes as the client. See [Reading a stored response](#stored-responses).

    ### Prepared requests

    Add `prepare_` after `fatoora_zatca_client_` in the seven HTTP function names above.
    Inputs are identical; the output changes to `FatooraComplianceRequest **` for CSR
    issuance, `FatooraProductionRequest **` for production issuance,
    `FatooraRenewalRequest **` for renewal, or `FatooraInvoiceRequest **` for invoice operations.

    Request accessors use `fatoora_compliance_request_`, `fatoora_production_request_`,
    `fatoora_renewal_request_`, or `fatoora_invoice_request_`. `method`, `url`, and `headers_json` take `self`,
    `char **out`, and `error`; `body` uses `FatooraBytes **out`.
    `fatoora_invoice_request_operation` writes a `FatooraInvoiceOperation`, and `env` of the other
    three a `FatooraEnvironment`.
    `decode` takes `self`, `uint16_t status`, `const uint8_t *body`, `size_t body_len`,
    the output pointer of the HTTP function, and `error`.

    `fatoora_zatca_client_send_invoice_request`, and the same with `compliance`, `production` and
    `renewal`, take `self`, the request, `FatooraHttpResponse **out` and `error`. They give you
    [the answer as it came](#send). `decode_response` of the request takes `self`,
    `const FatooraHttpResponse *response`, the output pointer of the HTTP function, and `error`.
    `fatoora_http_response_new` and `fatoora_http_response_add_header` make a response from
    [your own HTTP code](#http-failures-and-custom-transport), and `fatoora_http_response_mark_incomplete` says that
    [its body broke off](#incomplete-responses), or `fatoora_http_response_mark_too_large` that it is above a limit. The [functions for stored responses](#stored-response-functions) decode it without the request.
    `fatoora_http_response_retry_after_seconds` writes `uint32_t *out` and `bool *has_value`.
    The request owns its data, so you can free the client and inputs first.

    ### Ownership

    You own every result, and each one stays valid after you free the others. Release text with
    `fatoora_string_free`; release handles with their matching `_free` function, such
    as `fatoora_zatca_client_free`, `fatoora_compliance_csid_free`,
    `fatoora_production_csid_free`, `fatoora_renewal_outcome_free`, `fatoora_validation_response_free`,
    `fatoora_validation_results_free`, `fatoora_validation_message_free`,
    `fatoora_http_response_free`, or `fatoora_invoice_request_free`.
