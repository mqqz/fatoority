---
title: "ZATCA API - Report and Clear Invoices{{ in_language }}"
description: Send signed invoices to ZATCA in {{ language }}. Get credentials, report simplified invoices, clear standard ones and handle every response.
---

# Report and clear invoices

A simplified (B2C) invoice is **reported** within 24 hours. A standard (B2B)
invoice is **cleared** before the buyer gets it. Both need credentials.

You need [{{ "the command line installed" if slug == "cli" else "a project with the package installed" }}](../index.md#set-up-a-project) and
[a signed invoice](invoice-signing.md) saved as `signed.xml`. It must be signed
with the certificate that belongs to your credentials.

## Get credentials

<span id="obtain-credentials"></span>

You do this once per device.

1. [Create a CSR and private key](csr.md).{% if slug != "cli" %} To read the saved files again, use
   `{{ {"c": "fatoora_csr_from_pem", "rust": "Csr::from_pem"}.get(slug, "Csr." ~ name("from_pem")) }}` and {{ api("SigningKey.from_pem", c="fatoora_signing_key_from_pem") }}.{% endif %}
2. Get a one-time password (OTP) from the Fatoora portal. In the sandbox, use the
   one in the [developer portal](https://sandbox.zatca.gov.sa/IntegrationSandbox).
3. Exchange both for temporary credentials. Sign your sample invoices with the
   certificate in them, send the samples, and ask for the final credentials:

=== "CLI"

    These commands need `curl` 7.82 or later and `jq`.

    ```sh
    API=https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal

    # 1. Temporary credentials
    curl -s $API/compliance -H 'Accept-Version: V2' -H "OTP: $ZATCA_OTP" \
      --json "{\"csr\": \"$(base64 < csr.pem | tr -d '\n')\"}" > compliance.json

    # 2. Sign each sample invoice with the temporary certificate, and send it
    fatoora cert-info --credentials compliance.json --format pem > compliance.pem
    fatoora sign --invoice sample.xml --cert compliance.pem --key key.pem --signed-invoice sample-signed.xml
    fatoora invoice-request --invoice sample-signed.xml --api-request request.json
    curl -s $API/compliance/invoices -H 'Accept-Version: V2' \
      -u "$(jq -r '.binarySecurityToken + ":" + .secret' compliance.json)" --json @request.json

    # 3. Final credentials
    curl -s $API/production/csids -H 'Accept-Version: V2' \
      -u "$(jq -r '.binarySecurityToken + ":" + .secret' compliance.json)" \
      --json "$(jq '{compliance_request_id: .requestID}' compliance.json)" > credentials.json
    ```

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/api.dart:onboard"
    ```

=== "Other languages"

    {{ snippet("onboarding", "onboard") }}

Send one sample of each document your CSR allows: invoice, credit note and debit
note, for simplified and for standard invoices. Keep the key and the final token and
secret in a secret store.

## Sign with your certificate { #use-the-certificate }

The token of your credentials holds your certificate, so you do not need to store it
separately. Real invoices need the certificate of the **final** credentials:

=== "CLI"

    ```sh
    fatoora cert-info --credentials credentials.json --format pem > certificate.pem
    fatoora cert-info --cert certificate.pem # its expiry, VAT number and invoice types
    fatoora sign --invoice invoice.xml --cert certificate.pem --key key.pem --signed-invoice signed.xml
    ```

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/api.dart:signer"
    ```

=== "Other languages"

    {{ snippet("onboarding", "signer") }}

A key that does not belong to the certificate is an error. If the key is in an HSM or KMS,
[use the certificate to sign there](external-signing.md) instead of creating a signer.

!!! note "The sandbox gives everyone the same final certificate"

    The final certificate in the sandbox is ZATCA's public sample, not one for your key. Sign
    with the [practice certificate and key](invoice-signing.md), which are that sample, and send
    the invoice with the token and secret you got. In simulation and production, the
    certificate belongs to your own key.

{% if exists("guides/sandbox-walkthrough.md") %}
The [first sandbox invoice](sandbox-walkthrough.md) walks through this step by step.
{% endif %}

## Report an invoice

Set `ZATCA_TOKEN` and `ZATCA_SECRET` to the final credentials. This sends a real
request to the sandbox.

=== "CLI"

    The CLI prepares the request. Send it with `curl`:

    ```sh
    fatoora invoice-request --invoice signed.xml --api-request request.json

    curl -s https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/invoices/reporting/single \
      -u "$ZATCA_TOKEN:$ZATCA_SECRET" \
      -H 'Accept-Version: V2' -H 'Accept-Language: en' -H 'Clearance-Status: 0' \
      --json @request.json
    ```

    The invoice is accepted when the response has `"reportingStatus": "REPORTED"`. With HTTP 409, ZATCA already
    has it, whatever the body says. To see the status, add `-w '\n%{http_code}\n'`.

=== "Rust"

    Requests are `async`, so add a runtime:

    ```sh
    cargo add tokio --features macros,rt-multi-thread
    ```

    {{ example("api", output="Invoice reporting accepted") }}

=== "Python"

    {{ example("api", output="Invoice reporting accepted: ACCEPTED") }}

    In `asyncio` code, use `AsyncZatcaClient`; see
    [the asynchronous client](../reference/package.md#asynchronous-client).

=== "JavaScript"

    {{ example("api", output="Invoice reporting accepted") }}

    A call can take 60 seconds. To change that, create the client with
    `new ZatcaClient(config, { timeoutMs: 30_000 })`. Send from a server: your secret must not reach a browser.

=== "C#"

    {{ example("api", output="Invoice reporting accepted") }}

    The call blocks its thread. In an `async` method, use `Task.Run`, or send a
    [prepared request](../reference/stored-responses.md#http-failures-and-custom-transport)
    with your own `HttpClient`.

=== "Kotlin"

    {{ example("api", output="Invoice reporting accepted") }}

    The call blocks its thread. In a coroutine, use `reportSimplifiedInvoiceAsync`.

=== "Java"

    {{ example("api", output="Invoice reporting accepted") }}

    The call blocks its thread, so keep it off a UI thread.

=== "C"

    {{ example("api", output="Invoice reporting accepted.") }}

=== "Dart"

    {{ example("api") }}

    In an app, read the credentials from secure storage instead of the environment.

## Read the result

<span id="response-receipt-and-acceptance"></span>

A `200` status is not enough: ZATCA can send it and still reject the invoice.

```mermaid
flowchart TD
  sent["You sent a signed invoice"] --> good{"Accepted or duplicate?"}
  good -->|Yes| store["Store the response"]
  good -->|No| refused{"Rejected?"}
  refused -->|Yes| new["Fix the data and issue a new invoice"]
  refused -->|No| open{"No response, HTTP 429 or 5xx, or unclear?"}
  open -->|Yes| again["Send the same signed XML again"]
  open -->|No| fix["Fix the cause, such as the credentials"]
  classDef good fill:var(--fy-accepted-ground),stroke:var(--fy-accepted),color:var(--ink)
  classDef bad fill:var(--fy-rejected-ground),stroke:var(--fy-rejected),color:var(--ink)
  classDef wait fill:var(--fy-unknown-ground),stroke:var(--fy-unknown),color:var(--ink)
  class store good
  class new bad
  class again,fix wait
```

| Result | What to do |
| --- | --- |
| **Accepted**{ .fy-accepted } | Store the response with the invoice. Look at any warnings. |
| **Duplicate**{ .fy-duplicate } | ZATCA already has it. Treat it as sent. |
| **Rejected**{ .fy-rejected } | Read the messages, fix the data, and issue a **new** invoice. |
| **No response**{ .fy-unknown }, a timeout or a server error | ZATCA may have the invoice. Send **the same signed XML** again later. |

??? note "Unusual responses"

    | Result | What to do |
    | --- | --- |
    | **Unknown**{ .fy-unknown }: a response without a status that you know | This is no rejection. Send **the same signed XML** again. If the response is the same, look into it. |
    | HTTP 400 that does not clearly say that the invoice was rejected | Do **not** issue a new invoice. Keep the response and read its message. If it does not say what is wrong, ask ZATCA. |

{% if slug != "cli" %}
The `{{ "fatoora_validation_response_" if slug == "c" }}{{ name("ensure_accepted") }}` call in the example passes for an accepted invoice and for a duplicate. It
promises nothing else: a duplicate can have any status, and an accepted one can come without the cleared invoice.

The library sends each request once. `{{ "fatoora_validation_response_" if slug == "c" }}{{ name("should_resend_to_confirm") }}` {{ "and `fatoora_error_should_resend_to_confirm`" if slug == "c" else "on the response and on the error" }} {{ "tell" if slug == "c" else "tells" }} you when to send
the same XML again: see [Send again safely](../reference/send-again.md).
{% endif %}

!!! warning "Never build or sign an invoice twice"

    ZATCA recognizes a repeat by its UUID and hash. An invoice that you build again, with a new
    UUID or time, is a different invoice, so the sale could be reported twice. If you only sign it
    again, the hash stays the same, but the signature and the QR code change: your copy is then
    not the document that ZATCA has. Store the signed XML and send that.

## Clear a standard invoice

The steps are the same, with one difference: ZATCA stamps the invoice and sends it
back. **Give the buyer that version.**

=== "CLI"

    Send the same `request.json` to `/invoices/clearance/single` with
    `Clearance-Status: 1`. When the response has `"clearanceStatus": "CLEARED"`, decode the
    invoice:

    ```sh
    jq -r .clearedInvoice response.json | base64 -d > cleared.xml
    ```

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/api.dart:clear"
    ```

=== "Other languages"

    {{ snippet("onboarding", "clear") }}

{% if slug != "cli" %}
The example also checks that ZATCA returned the invoice you sent, and not another one. It returns no
invoice if ZATCA accepted yours without sending it back.
[The cleared invoice](../reference/cleared-invoices.md) explains what is checked, what is
not, and what each error means.

{% endif %}
Store the cleared invoice as soon as you get it. If you send the same invoice again, you get a duplicate. That response
normally has the cleared invoice too, but do not count on it: use the one you stored.
**When ZATCA has cleared an invoice, never give the buyer the XML you sent:** it does not have ZATCA's stamp.

### If ZATCA has disabled clearance { #clearance-disabled }

{% if slug != "cli" %}**New in 0.9**{ .fy-new } {% endif %}ZATCA can disable clearance for a time. It then responds to a clearance request with HTTP 303 and a message, and
standard invoices are reported instead.

{% if slug == "cli" %}
Read the message, because a proxy can send 303 too. ZATCA documents this one, with the spelling mistake:

```json
{ "message": "Clearance is deactiviated. Please use the /invoices/reporting/single endpoint instead." }
```

Only then send the **same** `request.json` to `/invoices/reporting/single` with `Clearance-Status: 0`. Do not
follow the redirect with `curl -L`. The invoice is reported when the response has `"reportingStatus": "REPORTED"`.
No invoice comes back then, and ZATCA's documents do not say what to give the buyer. Ask ZATCA.

If the report gets no response, send the same request to the same endpoint again. HTTP 409 can mean that the invoice was
already reported: read the message, and do not make a new invoice.
{% else %}
The library tells you, and you decide whether to report the same signed invoice:

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/api.dart:clear-or-report"
    ```

=== "Other languages"

    {{ snippet("onboarding", "clear-or-report") }}

When you report an invoice, no invoice comes back, only a status. ZATCA's documents do not say what to give the buyer
then, so ask ZATCA.
[When clearance is disabled](../reference/clearance-disabled.md) explains when to use this, and what nobody could test in simulation or production yet.
{% endif %}

## Next

- [Go live](go-live.md)
- [Renew your credentials](renewal.md)
- [Fix common errors](troubleshooting.md)
{% if exists("reference/api-client.md") %}
- [API client reference](../reference/api-client.md), with timeouts, proxies and every call
{% endif %}
