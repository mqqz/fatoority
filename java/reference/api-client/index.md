# API client

Source: https://docs.fatoority.com/java/reference/api-client/

The client gets credentials from ZATCA and sends it signed invoices. For a walkthrough, see
[Report and clear invoices](https://docs.fatoority.com/java/guides/api/).

## Create a client

```java
import com.fatoora.*;

ZatcaClient client;
try (Config config = Config.create(Environment.NonProduction)) {
    client = ZatcaClient.create(config);
}
```

`ZatcaClient.withTimeout(config, Duration.ofSeconds(30))` also sets the timeout, and a `ZatcaClientBuilder`
[everything else](https://docs.fatoority.com/java/reference/api-client/#client-settings). A call that takes longer throws a `NetworkException`.

Calls block until they finish. Close the client, credentials, responses, results and messages.

Choose the [environment](https://docs.fatoority.com/java/reference/configuration/) that your credentials belong to. **Keep one client and use it for every
request.** It keeps its connections open, which saves time.

## Operations

| Operation | Needs | Returns |
| --- | --- | --- |
| Get compliance credentials | A [CSR](https://docs.fatoority.com/java/reference/csr/) and the OTP from the Fatoora portal | Compliance credentials (CCSID), with a request ID |
| Get production credentials | Compliance credentials with their request ID | Production credentials (PCSID) |
| Renew production credentials | Production credentials, a new CSR and an OTP | [Compliance or production credentials](https://docs.fatoority.com/java/reference/credentials/#renewal) |
| Check an invoice | A signed invoice and compliance credentials | A response. The invoice is not reported or cleared. |
| Report an invoice | A signed simplified invoice and production credentials | A response |
| Clear an invoice | A signed standard invoice and production credentials | A response, with the [cleared invoice](https://docs.fatoority.com/java/reference/cleared-invoices/) |
| Report a standard invoice | The same, and only [while ZATCA has disabled clearance](https://docs.fatoority.com/java/reference/clearance-disabled/) | A response, without a cleared invoice |

"Production credentials" is ZATCA's name for them in every environment, the sandbox included. The wrong kind of
invoice, or credentials from another environment, is an error before anything is sent.

Reporting, clearing and renewing also take a language for ZATCA's messages: `en`, which is the default, or `ar`.
Capitals and a region make no difference, so `ar-SA` works too. Another language is an error before anything is
sent. Do not ask for Arabic when you clear: the library only recognises in English that
[clearance is disabled](https://docs.fatoority.com/java/reference/clearance-disabled/).

[Calls](https://docs.fatoority.com/java/reference/api-client/#calls) has the signatures.

## The response

**Check the outcome before you treat an invoice as reported or cleared.**
`ensureAccepted` passes for accepted
and duplicate invoices, and fails for the others.

| Outcome | When you report or clear | When you check |
| --- | --- | --- |
| **Accepted** | `REPORTED` or `CLEARED` | `PASS` or `WARNING` |
| **Duplicate** | ZATCA already has an invoice with this hash | |
| **Rejected** | `NOT_REPORTED` or `NOT_CLEARED` | `ERROR` |
| **Unknown** | The status is missing or not known, or it is good but there are errors | The same |

**A rejection arrives as a response (HTTP 200) or as an error (HTTP 400). Check the outcome, not the status.**
`error.getOutcome()` gives the outcome of an error. Not every HTTP 400 is a rejection: the outcome is unknown unless
ZATCA clearly says that it refused the invoice. It is `null` if
no readable response came, or one with another error status than 400, whatever its body says. Then see
[Send again safely](https://docs.fatoority.com/java/reference/send-again/).

**A duplicate** is HTTP 409 when you report a simplified invoice and HTTP 208 when you clear. Treat it as accepted,
whatever the other statuses say. A 208 normally contains the cleared invoice. If it does not, see
[no usable invoice](https://docs.fatoority.com/java/reference/cleared-invoices/#no-cleared-invoice).

| Value | Content |
| --- | --- |
| HTTP status | The status of ZATCA's response |
| Validation results | Information, warnings and errors, and the status of the check |
| Reporting and clearance status | ZATCA's status for the invoice |
| Seller and buyer QR status | ZATCA's text |
| Cleared invoice | The invoice that ZATCA returned, in Base64 or as XML, without any check. [Match it](https://docs.fatoority.com/java/reference/cleared-invoices/) with yours instead. |

Every field of a message (type, code, category, text and status) can be missing.

## More about the client

| You want to | Read |
| --- | --- |
| Send an invoice again after an error, correct one, or store it until you send it | [Send again safely](https://docs.fatoority.com/java/reference/send-again/) |
| Check the invoice that ZATCA returned, before you give it to the buyer | [Cleared invoices](https://docs.fatoority.com/java/reference/cleared-invoices/) |
| Report a standard invoice while ZATCA has disabled clearance | [When clearance is disabled](https://docs.fatoority.com/java/reference/clearance-disabled/) |
| Keep ZATCA's response as it came, read it later, or send with your own HTTP code | [Store and decode responses](https://docs.fatoority.com/java/reference/stored-responses/) |
| Load, renew or replace credentials | [Credentials and renewal](https://docs.fatoority.com/java/reference/credentials/) |

## Client settings

The defaults are made for real use, so set only what you need:

| Setting | Default | What it does |
| --- | --- | --- |
| Timeout | 60 seconds | Limits the whole request, until the last byte of the response |
| Connect timeout | 10 seconds | Limits the DNS lookup, the connection and the TLS handshake. It is part of the timeout. |
| Largest response | 16 MiB | Stops reading a response that is larger |
| Endpoint | The address of the [environment](https://docs.fatoority.com/java/reference/configuration/) | Sends the requests to another address |
| Proxy | The one of the system | Sends the requests through a proxy, or never through one |
| Disabled clearance | Off | Only for the sandbox: it responds as if [ZATCA had disabled clearance](https://docs.fatoority.com/java/reference/clearance-disabled/#sandbox) |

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

An endpoint or another setting that the library cannot use
is an error before anything is sent, with the details type
[`client_config`](https://docs.fatoority.com/java/reference/errors/#details).

### Time and size

Keep the timeout long. A short one tells you sooner that something is wrong, but more often you do not know whether
ZATCA has the invoice, and have to [send the same XML again](https://docs.fatoority.com/java/reference/send-again/). We know of no published limit for how long
ZATCA can take. A developer has reported more than 30 seconds.

ZATCA accepts invoices of about 10 MB, and a cleared invoice comes back in Base64, which is a third
larger. That fits in 16 MiB. A larger response is a network error of the type
`api_response_too_large`. ZATCA did receive the request, so raise the limit and send the same XML again.
When a request for credentials is refused, the status is enough, so you get the same error as for an
empty response. That is also so when the connection breaks after the status.

### Another address

Set the endpoint to test against your own server, or to go through a gateway that you are allowed to
use. **That server gets your credentials and invoices.** The operation is added to the end:
`https://gateway.example/zatca` becomes `https://gateway.example/zatca/invoices/reporting/single`.

- The environment still decides which credentials the client takes.
- The address cannot have a user name, a query or a fragment.
- A production client needs `https`. Only `localhost` and the other addresses of the same machine can use `http`, and not together with a [proxy that you set](https://docs.fatoority.com/java/reference/api-client/#proxies).

The address only ever comes from your code. Until 0.8 the environment variable
`FATOORA_ZATCA_BASE_URL` could change it. Now a client does not start while that variable is set,
unless you set the endpoint: [how to change this](https://docs.fatoority.com/java/upgrading/0.9/#base-url).

### Proxies

A request to an `https` address uses the proxy of the system: `HTTPS_PROXY`, `ALL_PROXY` and
`NO_PROXY`, and on Windows and macOS also the system settings. The proxy only passes the encrypted
connection on, so it cannot read your credentials. A request to a plain `http` address never uses it.

A proxy that you set yourself gets every request, whatever `NO_PROXY` says. With a plain `http` endpoint
it can read them, so a production client does not accept the two together.

### What is sent, and how often

One call sends one request to ZATCA. The client never sends it again, not even when the server refuses
it at the HTTP/2 level, and it never follows a redirect. If an open connection closes before the first
byte of the request went out, the client uses a new connection. ZATCA has seen nothing then, so this is
not a second request.

Any response outside 2xx is an error, except a duplicate and the HTTP 428 that comes with the credentials when
you [renew](https://docs.fatoority.com/java/reference/credentials/#renewal).

## Calls

| Method on `client` | Inputs in order | Returns |
| --- | --- | --- |
| `requestComplianceCsid` | `Csr csr`, `String otp` | `ComplianceCsid` |
| `requestProductionCsid` | `ComplianceCsid credentials` | `ProductionCsid` |
| `renewCsid` | `ProductionCsid credentials`, `Csr csr`, `String otp`, `String acceptLanguage` | `RenewalOutcome` |
| `checkInvoiceCompliance` | `SignedInvoice invoice`, `ComplianceCsid credentials` | `ValidationResponse` |
| `reportSimplifiedInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |
| `clearStandardInvoice` | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |
| `reportStandardInvoice`, only [while clearance is disabled](https://docs.fatoority.com/java/reference/clearance-disabled/) | `SignedInvoice invoice`, `ProductionCsid credentials`, `String acceptLanguage` | `ValidationResponse` |

You can leave out the language.

### Responses

| Method | Returns |
| --- | --- |
| `response.getHttpStatus()` | `Integer`, or `null` |
| `response.getOutcome()` | `InvoiceOutcome` (`Accepted`, `Rejected`, `Unknown`, `Duplicate`) |
| `response.shouldResendToConfirm()` | `boolean`. Whether [sending the invoice again](https://docs.fatoority.com/java/reference/send-again/) tells you what happened |
| `response.ensureAccepted()` | No value; throws unless accepted. |
| `response.validationResults()` | `ValidationResults` |
| `response.getReportingStatus()` | Nullable `ReportingStatus` (`Reported`, `NotReported`, `Unknown`) |
| `response.getClearanceStatus()` | Nullable `ClearanceStatus` (`Cleared`, `NotCleared`, `Unknown`) |
| `response.getReportingStatusRaw()` / `getClearanceStatusRaw()` / `getQrSellerStatus()` / `getQrBuyerStatus()` | Nullable `String` |
| `response.matchClearedInvoice(submitted)` | Nullable `ClearedInvoice`: see [the cleared invoice](https://docs.fatoority.com/java/reference/cleared-invoices/). Close it. |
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

To send with your own HTTP code, prepare the request first: [prepared requests](https://docs.fatoority.com/java/reference/stored-responses/#prepared-requests).
