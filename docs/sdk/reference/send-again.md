---
title: Send a ZATCA Invoice Again Safely
description: What to do in {{ language }} after a timeout, a server error or a rejection from ZATCA, so that no invoice is lost or reported twice.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Send again safely

After a timeout or a server error, ZATCA may already have your invoice. **Send exactly the signed XML that you
stored**, and never a new copy. The library sends each request once, so when to send again is your decision.

## Ask the error { #resubmission }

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
{% set error_outcome = {
  "rust": "error.outcome()", "python": "error.outcome", "javascript": "error.outcome", "csharp": "error.Outcome",
  "kotlin": "error.outcome", "java": "error.getOutcome()", "dart": "error.outcome",
  "c": "fatoora_error_outcome(error, &outcome)",
}[slug] %}
| Question | Ask | You get |
| --- | --- | --- |
| Did ZATCA respond? | `{{ asks[0] }}` | The HTTP status, or `{{ asks[4] }}` if no response came |
| Did the request leave at all? | `{{ asks[1] }}` | True only if it certainly did not |
| Can the same request work later? | `{{ asks[2] }}` | True if the connection failed or broke, or for a timeout, HTTP 429 and HTTP 5xx |
| Can ZATCA have the invoice, and does sending it again tell me? | `{{ asks[5] }}` | True for the cases under [Not known](#not-known) |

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

If both are false, the outcome can still be open, as with HTTP 409 for a standard invoice. None of the four says that
ZATCA has the invoice. Only the outcome of a response does.

Ask only about errors of a request:

- Loading an invoice, a certificate or credentials gives errors that
  {% if slug == "rust" %}are not a `ZatcaError`{% else %}say nothing about a request: they have no status and are not unsent{% endif %}. Keep that code out of the part that handles a failed request.
- Reading or matching a [cleared invoice](cleared-invoices.md) can fail after ZATCA accepted the invoice. Such an error
  has the HTTP status of the response, or none if you check the signature. The outcome of the response is what counts, so
  store the response first.

## What to do in each case { #cases }

### ZATCA has it { #has-it }

| You have | What to do |
| --- | --- |
| A response with the outcome **Accepted**{ .fy-accepted } or **Duplicate**{ .fy-duplicate } | Store the response, and the cleared XML if there is any. Do not send the invoice again. The only exception is a [missing cleared invoice](cleared-invoices.md#no-cleared-invoice). |

### ZATCA refused it { #refused }

| You have | What to do |
| --- | --- |
| The outcome **Rejected**{ .fy-rejected }, from a response or from an error with HTTP 400 (`{{ error_outcome }}`) | Correct it as [a new invoice](#corrections), unless one of the two HTTP 400 messages in the [rare cases](#rare-cases) fits |

### Not known: send the same XML again { #not-known }

In these cases ZATCA may have the invoice. Wait, then send the same signed XML:

| You have | Also |
| --- | --- |
| A network error without an HTTP status, such as a timeout | Nothing else |
| HTTP 429 or 5xx | Wait for `{{ asks[3] }}` if it is there |
| A response with the outcome **Unknown**{ .fy-unknown } | If the second response is the same, look into it yourself |
| A network error with an HTTP status of 2xx: the response broke off or was too large | If it was too large, raise the [limit](api-client.md#client-settings) first |
| A successful status with a body that cannot be read | [Keep the response](stored-responses.md#send) |

### Fix something first { #fix-first }

| You have | What to do |
| --- | --- |
| An unsent request | Nothing reached ZATCA. If the error is transient, send it later. If not, fix the settings, the credentials, the input or the kind of invoice. |
| HTTP 401 or 403 | ZATCA refused the credentials. Fix them, then send the same signed XML. Only 401 has [the kind](errors.md#kinds) for refused credentials; 403 is an ordinary API error with that status. |
| HTTP 303 when you clear, and the error says that clearance is disabled | [Report the same signed invoice](clearance-disabled.md) |
| HTTP 413 | The invoice is too large, and ZATCA did not receive it. Make it smaller, as a new invoice. |
| Any other HTTP 303, 400 or 409 | Do not make a new invoice yet. See the [rare cases](#rare-cases). |
| Any other status | ZATCA or its gateway refused the request. Fix the cause first: see [Fix common errors](../guides/troubleshooting.md#send-to-zatca). |

??? note "Rare cases: HTTP 303, 400 and 409 that do not settle it"

    <span id="rare-cases"></span>Do not make a new invoice in any of these cases. [Keep the response](stored-responses.md#send) and read its message.

    | You have | What to do |
    | --- | --- |
    | HTTP 400 when you clear, and the message sends you to the other endpoint or says that the document has the wrong type | Nothing in the invoice is wrong. Ask ZATCA. |
    | HTTP 400 when you [report a standard invoice](clearance-disabled.md), and the message says that it is not a simplified document | It was not reported, and clearance is probably on again. Ask for clearance with the same signed invoice. If an earlier report of it got no response, ask ZATCA first. |
    | Any other HTTP 400 whose outcome is unknown, or that has none because the body cannot be read | ZATCA refused the request, but does not clearly say what it decided about the invoice. If the message does not say what is wrong, ask ZATCA. |
    | HTTP 303 when you clear, without the message that clearance is disabled | Not cleared, and the status does not say why. Another server on the way can redirect too. Ask ZATCA. Do not report the invoice only because of this status. |
    | HTTP 409 when you [report a standard invoice](clearance-disabled.md) | It may already be reported. Sending it again does not settle that. If the message does not say that the invoice was reported, ask ZATCA. |
    | A network error with HTTP 303, 400 or 409: the response broke off or was too large | The message is lost, and with it what ZATCA decided. Send the same signed XML once more to get it, and go on with the case that fits. If the response was too large, raise the [limit](api-client.md#client-settings) first. For a simplified invoice with HTTP 409, the complete response is the duplicate: ZATCA has it. |

{% if slug in ("javascript", "dart") %}
In {{ language }}, a failed connection counts as "not known", because the HTTP client does not say whether it was
connected. The next step is the same.{% if slug == "javascript" %} A browser hides the status of a redirect such as HTTP 303. There you get a network
error without a status that is not transient. The same request gives it again, so `shouldResendToConfirm` is false too.{% endif %}
{% elif slug == "python" %}
`AsyncZatcaClient` with your own `http_client` counts a failed connection as "not known", because that client may have
tried before.
{% endif %}

## Why the same XML { #send-the-same-xml }

ZATCA knows an invoice by its UUID and its [hash](invoice-hash.md). What you send again decides what it sees:

- Same bytes: a duplicate at worst.
- Signed again: same hash, but a different signature and QR code. ZATCA may then have another document than the one in
  your records or in the buyer's hands, and the hash does not show it.
- Built again with a new UUID or time: a new hash, so a second invoice.

**ZATCA only recognises a duplicate for 24 hours**, and says that it investigates repeated ones. If the first attempt
was longer ago, ask ZATCA what happened to the invoice before you send it again.

## What a queue needs { #queue }

The code above decides about one attempt. A queue also needs:

- a limit on the attempts for one invoice, after which a person looks at it
- a pause between them: `{{ asks[3] }}` if ZATCA gave one, and otherwise one that grows
- the time of the first attempt, because of the 24 hours
- the earlier attempts that got no response. One of them may have reached ZATCA, whatever a later attempt says. A refusal
  or [a disabled clearance](clearance-disabled.md) after such an attempt does not settle what happened to the invoice.

## Correct an invoice { #corrections }

| When it fails | Was it issued? | What to do |
| --- | --- | --- |
| Before you store and send it, in the [strict check](invoice-validation.md#issuance) for example | No | Fix the data. The next invoice takes the same place in the chain. |
| ZATCA refuses it | Yes | Keep it with ZATCA's response. Make a new invoice with a new UUID and time, in the [next place in the chain](invoice-model.md#chain-position). |
| ZATCA accepted it, and the sale changes later | Yes, and it stays valid | Issue a [credit or debit note](../guides/invoice-recipes.md#credit-note) that names it. |

**Make a new invoice only if the outcome is rejected.** {{ "`ZatcaError::NotAccepted`" if slug == "rust" else "The error" }} from
`{{ "fatoora_validation_response_" if slug == "c" }}{{ name("ensure_accepted") }}` also comes for an unknown outcome, and an error with HTTP 400 can have an unknown
outcome or none. When the law asks for a note, and what else you owe after a refusal, is a question for ZATCA or
your tax adviser.

## Store it until you send it { #store-and-send }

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

Do not store prepared requests: they contain your credentials. The client only adds the credentials when it sends,
so a new secret needs no new invoice. It does not check whether the credentials belong to the certificate that
signed the invoice.

If another program sends your invoices, give it the
[JSON that ZATCA receives](xml.md#submission-json). It has no credentials either.

### Keep the file unchanged { #stored-file }

Reading fails if the signature, the hash or the QR code does not match the content of the invoice. That
is not a check of the whole file. The [hash](invoice-hash.md) leaves some parts out, so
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

## What we could not confirm { #not-confirmed }

- What a standard invoice gets that you [report](clearance-disabled.md) a second time. HTTP 409 can mean that it was
  already reported.
- Whether ZATCA accepts an invoice that was signed before you [renewed](credentials.md#renewal). Send what is waiting
  before you renew.
