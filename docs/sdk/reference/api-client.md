---
title: ZATCA API Client Reference
description: Create a ZATCA API client in {{ language }}, report and clear invoices, read the response, and set timeouts, proxies and another address.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# API client

The client gets credentials from ZATCA and sends it signed invoices. For a walkthrough, see
[Report and clear invoices](../guides/api.md).

## Create a client

=== "Rust"

    ```rust
    use fatoora_core::api::ZatcaClient;
    use fatoora_core::config::Environment;

    let client = ZatcaClient::new(Environment::NonProduction)?;
    ```

    `new` returns `Result<ZatcaClient, ZatcaError>` and takes an `Environment` or a `Config`. So do
    `ZatcaClient::with_timeout(environment, timeout: Duration)` and `ZatcaClient::builder(environment)`,
    which sets [everything else](#client-settings). The methods are async: call them with `.await` on Tokio.

    A timeout is a `ZatcaError::NetworkError`, or a `ZatcaError::ResponseRead` while the response is being read.
    Both are `ErrorKind::Network`. If no connection was made, the error is `ZatcaError::ConnectFailed`, and
    nothing was sent.

=== "Python"

    ```python
    from fatoora import Config, Environment, ZatcaClient

    client = ZatcaClient(Config(Environment.NON_PRODUCTION))
    ```

    The [settings](#client-settings) are keyword arguments. Calls block until they finish. For `asyncio`, use
    [`AsyncZatcaClient`](#calls).

=== "JavaScript"

    ```js
    import { Config, Environment, ZatcaClient } from 'fatoority';

    const client = new ZatcaClient(Config.create(Environment.NonProduction));
    ```

    The second argument has the [settings](#client-settings). Calls return promises.

=== "C#"

    ```csharp
    using Fatoora;

    using var config = Config.Create(ZatcaEnvironment.NonProduction);
    using var client = ZatcaClient.Create(config);
    ```

    `ZatcaClient.WithTimeout(config, timeout)` also takes a `TimeSpan`, and `ZatcaClient.Create(config, options)`
    all the [settings](#client-settings). Zero, a negative time or a very long one throws an
    `ArgumentOutOfRangeException`. A request that takes longer than the timeout throws a `NetworkException`.

    Calls block until they finish. Dispose the client, credentials, responses, results and messages with `using`.

=== "Kotlin"

    ```kotlin
    import com.fatoora.*

    val client = Config.create(Environment.NonProduction).use { ZatcaClient.create(it) }
    ```

    The [settings](#client-settings) are named arguments of `create`. A call that takes longer than the timeout
    throws a `NetworkException`.

    **Each call blocks its thread.** In a coroutine, use the version whose name ends in `Async`, such as
    `reportSimplifiedInvoiceAsync`: see [coroutines](package.md#coroutines). Close the client, credentials,
    responses, results and messages with `use`.

=== "Java"

    ```java
    import com.fatoora.*;

    ZatcaClient client;
    try (Config config = Config.create(Environment.NonProduction)) {
        client = ZatcaClient.create(config);
    }
    ```

    `ZatcaClient.withTimeout(config, Duration.ofSeconds(30))` also sets the timeout, and a `ZatcaClientBuilder`
    [everything else](#client-settings). A call that takes longer throws a `NetworkException`.

    Calls block until they finish. Close the client, credentials, responses, results and messages.

=== "Dart"

    ```dart
    import 'package:fatoority/fatoority.dart';

    final client = ZatcaClient(Environment.nonProduction);
    ```

    The [settings](#client-settings) are named arguments. Pass `httpClient` for a proxy or your own certificates.
    A request that takes longer than `timeout` throws a
    `NetworkException`, and a timeout that is zero, negative or too long throws an `ArgumentError`.

    Calls return a `Future` and do not block the isolate. Arguments are read before the method returns, so you can
    dispose them while the request runs. `client.dispose()` stops running requests.

=== "C"

    ```c
    FatooraConfig *config = NULL;
    FatooraZatcaClient *client = NULL;
    if (fatoora_config_new(FATOORA_NON_PRODUCTION, &config, &error) == FATOORA_OK)
        fatoora_zatca_client_new(config, &client, &error);
    fatoora_config_free(config);
    ```

    `fatoora_zatca_client_with_timeout` also takes a timeout in milliseconds: zero is `FATOORA_INVALID_INPUT`, and a
    slower request returns `FATOORA_NETWORK`. A `FatooraZatcaClientBuilder` sets [everything else](#client-settings).
    Calls block until they finish.

Choose the [environment](configuration.md) that your credentials belong to. **Keep one client and use it for every
request.** It keeps its connections open, which saves time.

## Operations

| Operation | Needs | Returns |
| --- | --- | --- |
| Get compliance credentials | A [CSR](csr.md) and the OTP from the Fatoora portal | Compliance credentials (CCSID), with a request ID |
| Get production credentials | Compliance credentials with their request ID | Production credentials (PCSID) |
| Renew production credentials | Production credentials, a new CSR and an OTP | [Compliance or production credentials](credentials.md#renewal) |
| Check an invoice | A signed invoice and compliance credentials | A response. The invoice is not reported or cleared. |
| Report an invoice | A signed simplified invoice and production credentials | A response |
| Clear an invoice | A signed standard invoice and production credentials | A response, with the [cleared invoice](cleared-invoices.md) |
| Report a standard invoice | The same, and only [while ZATCA has disabled clearance](clearance-disabled.md) | A response, without a cleared invoice |

"Production credentials" is ZATCA's name for them in every environment, the sandbox included. The wrong kind of
invoice, or credentials from another environment, is an error before anything is sent.

Reporting, clearing and renewing also take a language for ZATCA's messages: `en`, which is the default, or `ar`.
Capitals and a region make no difference, so `ar-SA` works too. Another language is an error before anything is
sent. Do not ask for Arabic when you clear: the library only recognises in English that
[clearance is disabled](clearance-disabled.md).

[Calls](#calls) has the signatures.

## The response { #interpret-an-invoice-response }

**Check the outcome before you treat an invoice as reported or cleared.**
`{{ name("ensure_accepted") if slug != "c" else "fatoora_validation_response_ensure_accepted" }}` passes for accepted
and duplicate invoices, and fails for the others.

| Outcome | When you report or clear | When you check |
| --- | --- | --- |
| **Accepted**{ .fy-accepted } | `REPORTED` or `CLEARED` | `PASS` or `WARNING` |
| **Duplicate**{ .fy-duplicate } | ZATCA already has an invoice with this hash | |
| **Rejected**{ .fy-rejected } | `NOT_REPORTED` or `NOT_CLEARED` | `ERROR` |
| **Unknown**{ .fy-unknown } | The status is missing or not known, or it is good but there are errors | The same |

{% set error_outcome = {
  "rust": "error.outcome()", "python": "error.outcome", "javascript": "error.outcome", "csharp": "error.Outcome",
  "kotlin": "error.outcome", "java": "error.getOutcome()", "dart": "error.outcome",
  "c": "fatoora_error_outcome(error, &outcome)",
}[slug] %}
**A rejection arrives as a response (HTTP 200) or as an error (HTTP 400). Check the outcome, not the status.**
`{{ error_outcome }}` gives the outcome of an error. Not every HTTP 400 is a rejection: the outcome is unknown unless
ZATCA clearly says that it refused the invoice. {% if slug == "c" %}The function returns false{% elif slug in ("rust", "python") %}It is `None`{% else %}It is `null`{% endif %} if
no readable response came, or one with another error status than 400, whatever its body says. Then see
[Send again safely](send-again.md).

**A duplicate** is HTTP 409 when you report a simplified invoice and HTTP 208 when you clear. Treat it as accepted,
whatever the other statuses say. A 208 normally contains the cleared invoice. If it does not, see
[no usable invoice](cleared-invoices.md#no-cleared-invoice).

| Value | Content |
| --- | --- |
| HTTP status | The status of ZATCA's response |
| Validation results | Information, warnings and errors, and the status of the check |
| Reporting and clearance status | ZATCA's status for the invoice |
| Seller and buyer QR status | ZATCA's text |
| Cleared invoice | The invoice that ZATCA returned, in Base64 or as XML, without any check. [Match it](cleared-invoices.md) with yours instead. |

Every field of a message (type, code, category, text and status) can be missing.

## More about the client { #topics }

| You want to | Read |
| --- | --- |
| <span id="resubmission"></span><span id="send-the-same-xml"></span><span id="corrections"></span><span id="store-and-send"></span><span id="stored-file"></span>Send an invoice again after an error, correct one, or store it until you send it | [Send again safely](send-again.md) |
| <span id="cleared-invoice"></span><span id="no-cleared-invoice"></span><span id="cleared-invoice-signature"></span><span id="cleared-invoice-signer"></span>Check the invoice that ZATCA returned, before you give it to the buyer | [Cleared invoices](cleared-invoices.md) |
| <span id="clearance-disabled"></span>Report a standard invoice while ZATCA has disabled clearance | [When clearance is disabled](clearance-disabled.md) |
| <span id="prepared-requests"></span><span id="stored-responses"></span><span id="send"></span><span id="incomplete-responses"></span><span id="stored-response-functions"></span><span id="http-failures-and-custom-transport"></span>Keep ZATCA's response as it came, read it later, or send with your own HTTP code | [Store and decode responses](stored-responses.md) |
| <span id="credentials"></span><span id="renewal"></span><span id="unclear-renewal"></span>Load, renew or replace credentials | [Credentials and renewal](credentials.md) |

## Client settings { #client-settings }

The defaults are made for real use, so set only what you need:

| Setting | Default | What it does |
| --- | --- | --- |
| Timeout | 60 seconds | Limits the whole request, until the last byte of the response |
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
| Disabled clearance | Off | Only for the sandbox: it responds as if [ZATCA had disabled clearance](clearance-disabled.md#sandbox) |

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
[`client_config`](errors.md#details){% endif %}.

### Time and size

Keep the timeout long. A short one tells you sooner that something is wrong, but more often you do not know whether
ZATCA has the invoice, and have to [send the same XML again](send-again.md). We know of no published limit for how long
ZATCA can take. A developer has reported more than 30 seconds.

ZATCA accepts invoices of about 10 MB, and a cleared invoice comes back in Base64, which is a third
larger. That fits in 16 MiB. A larger response is a network error of the type
`api_response_too_large`. ZATCA did receive the request, so raise the limit and send the same XML again.
When a request for credentials is refused, the status is enough, so you get the same error as for an
empty response. That is also so when the connection breaks after the status.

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

Any response outside 2xx is an error, except a duplicate{# 409 #} and the HTTP 428 that comes with the credentials when
you [renew](credentials.md#renewal).

## Calls

<span id="http-operations"></span>

=== "Rust"

    The types are in `fatoora_core::api`.

    | Method on `client` | Returns after `.await` |
    | --- | --- |
    | `request_compliance_csid(csr: &Csr, otp: &str)` | `Result<ComplianceCsid, ZatcaError>` |
    | `request_production_csid(ccsid: &ComplianceCsid)` | `Result<ProductionCsid, ZatcaError>` |
    | `renew_csid(pcsid: &ProductionCsid, csr: &Csr, otp: &str, accept_language: Option<&str>)` | `Result<RenewalOutcome, ZatcaError>` |
    | `check_invoice_compliance(invoice: &SignedInvoice, credentials: &ComplianceCsid)` | `Result<ValidationResponse, ZatcaError>` |
    | `report_simplified_invoice(invoice: &SignedInvoice, credentials: &ProductionCsid, accept_language: Option<&str>)` | `Result<ValidationResponse, ZatcaError>` |
    | `clear_standard_invoice(invoice: &SignedInvoice, credentials: &ProductionCsid, accept_language: Option<&str>)` | `Result<ValidationResponse, ZatcaError>` |
    | `report_standard_invoice(invoice: &SignedInvoice, credentials: &ProductionCsid, accept_language: Option<&str>)`: only [while clearance is disabled](clearance-disabled.md) | `Result<ValidationResponse, ZatcaError>` |

    ### Responses

    | Method | Returns |
    | --- | --- |
    | `response.http_status()` | `Option<u16>` |
    | `response.outcome()` | `InvoiceOutcome::{Accepted, Rejected, Unknown, Duplicate}` |
    | `response.should_resend_to_confirm()` | `bool`. Whether [sending the invoice again](send-again.md) tells you what happened |
    | `response.ensure_accepted()` | `Result<(), ZatcaError>` |
    | `response.validation_results()` | `&ValidationResults` |
    | `response.reporting_status()` | `Option<&ReportingStatus>`: `Reported`, `NotReported`, `Other(String)` |
    | `response.clearance_status()` | `Option<&ClearanceStatus>`: `Cleared`, `NotCleared`, `Other(String)` |
    | `response.qr_seller_status()` / `qr_buyer_status()` | `Option<&str>` |
    | `response.match_cleared_invoice(&submitted)` | `Result<Option<ClearedInvoice>, ZatcaError>`: see [the cleared invoice](cleared-invoices.md) |
    | `response.cleared_invoice_base64()` | `Option<&str>` |
    | `response.cleared_invoice_xml()` | `Result<Option<String>, ZatcaError>` |
    | `results.status()` | `Option<&ValidationStatus>`: `Pass`, `Warning`, `Error`, `Other(String)` |
    | `results.info_messages()` / `warning_messages()` / `error_messages()` | `&[ValidationMessage]` |
    | `message.message_type()` | `Option<&MessageType>`: `Info`, `Warning`, `Error`, `Other(String)` |
    | `message.status()` | `Option<&ValidationStatus>` |
    | `message.code()` / `category()` / `message()` | `Option<&str>` |

    A status this version does not know is `Other`, with ZATCA's text. `as_str()` gives the text of
    any status. A response you serialize and read back has no HTTP status, so its outcome is
    `Unknown`: [store the response](stored-responses.md) instead. `ZatcaError::NotAccepted` retains the response. For HTTP failures,
    `ZatcaError::http_status()` provides the status when available;
    `HttpResponseError::body()` and `validation_response()` hold the body
    and the parsed response, if any. `Debug` leaves the cleared invoice and these bodies out, so you
    can log an error.

=== "Python"

    Import the types from `fatoora`.

    | Method on `client` | Returns |
    | --- | --- |
    | `request_compliance_csid(csr: Csr, otp: str)` | `ComplianceCsid` |
    | `request_production_csid(ccsid: ComplianceCsid)` | `ProductionCsid` |
    | `renew_csid(pcsid: ProductionCsid, csr: Csr, otp: str, accept_language: Optional[str] = None)` | `RenewalOutcome` |
    | `check_invoice_compliance(invoice: SignedInvoice, ccsid: ComplianceCsid)` | `ValidationResponse` |
    | `report_simplified_invoice(invoice: SignedInvoice, pcsid: ProductionCsid, *, accept_language: Optional[str] = None)` | `ValidationResponse` |
    | `clear_standard_invoice(invoice: SignedInvoice, pcsid: ProductionCsid, *, accept_language: Optional[str] = None)` | `ValidationResponse` |
    | `report_standard_invoice(invoice: SignedInvoice, pcsid: ProductionCsid, *, accept_language: Optional[str] = None)`: only [while clearance is disabled](clearance-disabled.md) | `ValidationResponse` |

    For invoices, `accept_language` is keyword-only.

    ### Responses

    | Property or method | Value |
    | --- | --- |
    | `response.http_status` | `Optional[int]` |
    | `response.outcome` | `InvoiceOutcome.ACCEPTED`, `.REJECTED`, `.UNKNOWN`, or `.DUPLICATE` |
    | `response.should_resend_to_confirm` | `bool`. Whether [sending the invoice again](send-again.md) tells you what happened |
    | `response.ensure_accepted()` | `None`; raises `ApiError` if not accepted. |
    | `response.validation_results` | `ValidationResults` |
    | `response.reporting_status` | `Optional[ReportingStatus]`: `REPORTED`, `NOT_REPORTED` |
    | `response.clearance_status` | `Optional[ClearanceStatus]`: `CLEARED`, `NOT_CLEARED` |
    | `response.qr_seller_status` / `qr_buyer_status` | `Optional[str]` |
    | `response.match_cleared_invoice(submitted)` | `Optional[ClearedInvoice]`: see [the cleared invoice](cleared-invoices.md) |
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

    ### Asynchronous client

    `AsyncZatcaClient(config: Config, *, timeout=None, connect_timeout=None, max_response_bytes=None, endpoint=None, proxy=None, disable_sandbox_clearance: bool = False, http_client: Optional[httpx.AsyncClient] = None)`
    has the same operations as `async def` methods. Its `prepare_` methods are not `async`, but `send` is. Install it with
    `pip install "fatoority[async]"`. See [Asynchronous client](package.md#asynchronous-client).

=== "JavaScript"

    Import the types from `fatoority`.

    | Method on `client` | Promise resolves to |
    | --- | --- |
    | `requestComplianceCsid(csr, otp, options = {})` | `ComplianceCsid` |
    | `requestProductionCsid(credentials, options = {})` | `ProductionCsid` |
    | `renewCsid(credentials, csr, otp, acceptLanguage = null, options = {})` | `RenewalOutcome` |
    | `checkInvoiceCompliance(invoice, credentials, options = {})` | `ValidationResponse` |
    | `reportSimplifiedInvoice(invoice, credentials, acceptLanguage = null, options = {})` | `ValidationResponse` |
    | `clearStandardInvoice(invoice, credentials, acceptLanguage = null, options = {})` | `ValidationResponse` |
    | `reportStandardInvoice(invoice, credentials, acceptLanguage = null, options = {})`: only [while clearance is disabled](clearance-disabled.md) | `ValidationResponse` |

    Every `options` takes `{ signal: AbortSignal }`, which you can use to
    cancel a call or limit its time. For browsers, CORS and your own `fetch`, see
    [API requests](package.md#api-requests).

    ### Responses

    | Member | Value |
    | --- | --- |
    | `response.httpStatus` | Number or `null` |
    | `response.outcome` | `InvoiceOutcome.Accepted`, `.Rejected`, `.Unknown`, or `.Duplicate` |
    | `response.shouldResendToConfirm` | `boolean`. Whether [sending the invoice again](send-again.md) tells you what happened |
    | `response.ensureAccepted()` | `undefined`; throws unless accepted. |
    | `response.validationResults()` | `ValidationResults` |
    | `response.reportingStatus` | `ReportingStatus` (`Reported`, `NotReported`, `Unknown`) or `null` |
    | `response.clearanceStatus` | `ClearanceStatus` (`Cleared`, `NotCleared`, `Unknown`) or `null` |
    | `response.reportingStatusRaw` / `clearanceStatusRaw` / `qrSellerStatus` / `qrBuyerStatus` | String or `null` |
    | `response.matchClearedInvoice(submitted)` | `ClearedInvoice` or `null`: see [the cleared invoice](cleared-invoices.md) |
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

=== "C#"

    | Method on `client` | Inputs in order | Returns |
    | --- | --- | --- |
    | `RequestComplianceCsid` | `Csr csr`, `string otp` | `ComplianceCsid` |
    | `RequestProductionCsid` | `ComplianceCsid credentials` | `ProductionCsid` |
    | `RenewCsid` | `ProductionCsid credentials`, `Csr csr`, `string otp`, `string? acceptLanguage` | `RenewalOutcome` |
    | `CheckInvoiceCompliance` | `SignedInvoice invoice`, `ComplianceCsid credentials` | `ValidationResponse` |
    | `ReportSimplifiedInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `string? acceptLanguage` | `ValidationResponse` |
    | `ClearStandardInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `string? acceptLanguage` | `ValidationResponse` |
    | `ReportStandardInvoice`, only [while clearance is disabled](clearance-disabled.md) | `SignedInvoice invoice`, `ProductionCsid credentials`, `string? acceptLanguage` | `ValidationResponse` |

    Pass `null` for the default language.

    ### Responses

    | Member | Returns |
    | --- | --- |
    | `response.HttpStatus` | `ushort?` |
    | `response.Outcome` | `InvoiceOutcome` (`Accepted`, `Rejected`, `Unknown`, `Duplicate`) |
    | `response.ShouldResendToConfirm` | `bool`. Whether [sending the invoice again](send-again.md) tells you what happened |
    | `response.EnsureAccepted()` | No value; throws unless accepted. |
    | `response.ValidationResults()` | `ValidationResults` |
    | `response.ReportingStatus` | `ReportingStatus?` (`Reported`, `NotReported`, `Unknown`) |
    | `response.ClearanceStatus` | `ClearanceStatus?` (`Cleared`, `NotCleared`, `Unknown`) |
    | `response.ReportingStatusRaw` / `ClearanceStatusRaw` / `QrSellerStatus` / `QrBuyerStatus` | `string?` |
    | `response.MatchClearedInvoice(submitted)` | `ClearedInvoice?`: see [the cleared invoice](cleared-invoices.md). Dispose it. |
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

=== "Kotlin"

    | Method on `client` | Inputs in order | Returns |
    | --- | --- | --- |
    | `requestComplianceCsid` | `csr: Csr`, `otp: String` | `ComplianceCsid` |
    | `requestProductionCsid` | `credentials: ComplianceCsid` | `ProductionCsid` |
    | `renewCsid` | `credentials: ProductionCsid`, `csr: Csr`, `otp: String`, `acceptLanguage: String?` | `RenewalOutcome` |
    | `checkInvoiceCompliance` | `invoice: SignedInvoice`, `credentials: ComplianceCsid` | `ValidationResponse` |
    | `reportSimplifiedInvoice` | `invoice: SignedInvoice`, `credentials: ProductionCsid`, `acceptLanguage: String?` | `ValidationResponse` |
    | `clearStandardInvoice` | `invoice: SignedInvoice`, `credentials: ProductionCsid`, `acceptLanguage: String?` | `ValidationResponse` |
    | `reportStandardInvoice`, only [while clearance is disabled](clearance-disabled.md) | `invoice: SignedInvoice`, `credentials: ProductionCsid`, `acceptLanguage: String?` | `ValidationResponse` |

    You can leave out the language.

    Each method has a [`suspend` version](package.md#coroutines) with the same inputs, whose name ends in `Async`.

    ### Responses

    | Member | Returns |
    | --- | --- |
    | `response.httpStatus` | `Int?` |
    | `response.outcome` | `InvoiceOutcome` (`Accepted`, `Rejected`, `Unknown`, `Duplicate`) |
    | `response.shouldResendToConfirm` | `Boolean`. Whether [sending the invoice again](send-again.md) tells you what happened |
    | `response.ensureAccepted()` | No value; throws unless accepted. |
    | `response.validationResults()` | `ValidationResults` |
    | `response.reportingStatus` | Nullable `ReportingStatus` (`Reported`, `NotReported`, `Unknown`) |
    | `response.clearanceStatus` | Nullable `ClearanceStatus` (`Cleared`, `NotCleared`, `Unknown`) |
    | `response.reportingStatusRaw` / `clearanceStatusRaw` / `qrSellerStatus` / `qrBuyerStatus` | `String?` |
    | `response.matchClearedInvoice(submitted)` | `ClearedInvoice?`: see [the cleared invoice](cleared-invoices.md). Close it. |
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

=== "Java"

    | Method on `client` | Inputs in order | Returns |
    | --- | --- | --- |
    | `requestComplianceCsid` | `Csr csr`, `String otp` | `ComplianceCsid` |
    | `requestProductionCsid` | `ComplianceCsid credentials` | `ProductionCsid` |
    | `renewCsid` | `ProductionCsid credentials`, `Csr csr`, `String otp`, `String acceptLanguage` | `RenewalOutcome` |
    | `checkInvoiceCompliance` | `SignedInvoice invoice`, `ComplianceCsid credentials` | `ValidationResponse` |
    | `reportSimplifiedInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |
    | `clearStandardInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |
    | `reportStandardInvoice`, only [while clearance is disabled](clearance-disabled.md) | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |

    You can leave out the language.

    ### Responses

    | Method | Returns |
    | --- | --- |
    | `response.getHttpStatus()` | `Integer`, or `null` |
    | `response.getOutcome()` | `InvoiceOutcome` (`Accepted`, `Rejected`, `Unknown`, `Duplicate`) |
    | `response.shouldResendToConfirm()` | `boolean`. Whether [sending the invoice again](send-again.md) tells you what happened |
    | `response.ensureAccepted()` | No value; throws unless accepted. |
    | `response.validationResults()` | `ValidationResults` |
    | `response.getReportingStatus()` | Nullable `ReportingStatus` (`Reported`, `NotReported`, `Unknown`) |
    | `response.getClearanceStatus()` | Nullable `ClearanceStatus` (`Cleared`, `NotCleared`, `Unknown`) |
    | `response.getReportingStatusRaw()` / `getClearanceStatusRaw()` / `getQrSellerStatus()` / `getQrBuyerStatus()` | Nullable `String` |
    | `response.matchClearedInvoice(submitted)` | Nullable `ClearedInvoice`: see [the cleared invoice](cleared-invoices.md). Close it. |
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

=== "Dart"

    | Method on `client` | Inputs in order | Returns a future of |
    | --- | --- | --- |
    | `requestComplianceCsid` | `Csr`, `String` OTP | `ComplianceCsid` |
    | `requestProductionCsid` | `ComplianceCsid` | `ProductionCsid` |
    | `renewCsid` | `ProductionCsid`, `Csr`, `String` OTP, `acceptLanguage:` | `RenewalOutcome` |
    | `checkInvoiceCompliance` | `SignedInvoice`, `ComplianceCsid` | `ValidationResponse` |
    | `reportSimplifiedInvoice` | `SignedInvoice`, `ProductionCsid`, `acceptLanguage:` | `ValidationResponse` |
    | `clearStandardInvoice` | `SignedInvoice`, `ProductionCsid`, `acceptLanguage:` | `ValidationResponse` |
    | `reportStandardInvoice`, only [while clearance is disabled](clearance-disabled.md) | `SignedInvoice`, `ProductionCsid`, `acceptLanguage:` | `ValidationResponse` |

    Arguments with a colon are optional and named. `acceptLanguage` is a `String`.

    ### Responses

    A `ValidationResponse` is plain Dart data, with nothing to dispose.

    | Member | Type |
    | --- | --- |
    | `httpStatus` | `int?` |
    | `outcome` | `InvoiceOutcome` (`accepted`, `rejected`, `unknown`, `duplicate`) |
    | `shouldResendToConfirm` | `bool`. Whether [sending the invoice again](send-again.md) tells you what happened |
    | `ensureAccepted()` | No value; throws `ApiException` unless accepted |
    | `reportingStatus` / `clearanceStatus` | `ReportingStatus?` / `ClearanceStatus?` |
    | `reportingStatusRaw` / `clearanceStatusRaw` / `qrSellerStatus` / `qrBuyerStatus` | `String?` |
    | `matchClearedInvoice(submitted)` | `ClearedInvoice?`: see [the cleared invoice](cleared-invoices.md) |
    | `clearedInvoiceBase64` / `clearedInvoiceXml` | `String?`; XML decoding can throw |
    | `validationResults.status` / `statusRaw` | `ValidationStatus?` / `String?` |
    | `validationResults.infos` / `warnings` / `errors` | `List<ValidationMessage>` |
    | `message.messageType` / `status` | `MessageType?` / `ValidationStatus?` |
    | `message.code` / `category` / `message` / `messageTypeRaw` / `statusRaw` | `String?` |

    Status enums are `null` when the field is absent and `unknown` when this version does
    not recognize the value; the matching `*Raw` property holds the exact text.

=== "C"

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
    ```

    Use `NULL` for the default language. For the credentials, see [Credentials and renewal](credentials.md#create).

    ### Responses

    Each getter takes `const FatooraValidationResponse *self`, the output argument
    below, then `FatooraError **error`. `ensure_accepted` takes only `self` and `error`.

    | Function | Output |
    | --- | --- |
    | `fatoora_validation_response_http_status` | `uint16_t *out`, `bool *has_value` |
    | `fatoora_validation_response_outcome` | `FatooraInvoiceOutcome *out` |
    | `fatoora_validation_response_should_resend_to_confirm` | `bool *out`. Whether [sending the invoice again](send-again.md) tells you what happened |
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

    `fatoora_validation_response_match_cleared_invoice` checks and returns the [cleared invoice](cleared-invoices.md).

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

    ### Ownership

    You own every result, and each one stays valid after you free the others. Release text with
    `fatoora_string_free`; release handles with their matching `_free` function, such
    as `fatoora_zatca_client_free`, `fatoora_compliance_csid_free`,
    `fatoora_production_csid_free`, `fatoora_renewal_outcome_free`, `fatoora_validation_response_free`,
    `fatoora_validation_results_free`, `fatoora_validation_message_free`,
    `fatoora_http_response_free`, or `fatoora_invoice_request_free`.

To send with your own HTTP code, prepare the request first: [prepared requests](stored-responses.md#prepared-requests).
