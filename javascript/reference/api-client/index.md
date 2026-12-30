# API client

Source: https://docs.fatoority.com/javascript/reference/api-client/

The client gets credentials from ZATCA and sends it signed invoices. For a walkthrough, see
[Report and clear invoices](https://docs.fatoority.com/javascript/guides/api/).

## Create a client

```js
import { Config, Environment, ZatcaClient } from 'fatoority';

const client = new ZatcaClient(Config.create(Environment.NonProduction));
```

The second argument has the [settings](https://docs.fatoority.com/javascript/reference/api-client/#client-settings). Calls return promises.

Choose the [environment](https://docs.fatoority.com/javascript/reference/configuration/) that your credentials belong to. **Keep one client and use it for every
request.** It keeps its connections open, which saves time.

## Operations

| Operation | Needs | Returns |
| --- | --- | --- |
| Get compliance credentials | A [CSR](https://docs.fatoority.com/javascript/reference/csr/) and the OTP from the Fatoora portal | Compliance credentials (CCSID), with a request ID |
| Get production credentials | Compliance credentials with their request ID | Production credentials (PCSID) |
| Renew production credentials | Production credentials, a new CSR and an OTP | [Compliance or production credentials](https://docs.fatoority.com/javascript/reference/credentials/#renewal) |
| Check an invoice | A signed invoice and compliance credentials | A response. The invoice is not reported or cleared. |
| Report an invoice | A signed simplified invoice and production credentials | A response |
| Clear an invoice | A signed standard invoice and production credentials | A response, with the [cleared invoice](https://docs.fatoority.com/javascript/reference/cleared-invoices/) |
| Report a standard invoice | The same, and only [while ZATCA has disabled clearance](https://docs.fatoority.com/javascript/reference/clearance-disabled/) | A response, without a cleared invoice |

"Production credentials" is ZATCA's name for them in every environment, the sandbox included. The wrong kind of
invoice, or credentials from another environment, is an error before anything is sent.

Reporting, clearing and renewing also take a language for ZATCA's messages: `en`, which is the default, or `ar`.
Capitals and a region make no difference, so `ar-SA` works too. Another language is an error before anything is
sent. Do not ask for Arabic when you clear: the library only recognises in English that
[clearance is disabled](https://docs.fatoority.com/javascript/reference/clearance-disabled/).

[Calls](https://docs.fatoority.com/javascript/reference/api-client/#calls) has the signatures.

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
`error.outcome` gives the outcome of an error. Not every HTTP 400 is a rejection: the outcome is unknown unless
ZATCA clearly says that it refused the invoice. It is `null` if
no readable response came, or one with another error status than 400, whatever its body says. Then see
[Send again safely](https://docs.fatoority.com/javascript/reference/send-again/).

**A duplicate** is HTTP 409 when you report a simplified invoice and HTTP 208 when you clear. Treat it as accepted,
whatever the other statuses say. A 208 normally contains the cleared invoice. If it does not, see
[no usable invoice](https://docs.fatoority.com/javascript/reference/cleared-invoices/#no-cleared-invoice).

| Value | Content |
| --- | --- |
| HTTP status | The status of ZATCA's response |
| Validation results | Information, warnings and errors, and the status of the check |
| Reporting and clearance status | ZATCA's status for the invoice |
| Seller and buyer QR status | ZATCA's text |
| Cleared invoice | The invoice that ZATCA returned, in Base64 or as XML, without any check. [Match it](https://docs.fatoority.com/javascript/reference/cleared-invoices/) with yours instead. |

Every field of a message (type, code, category, text and status) can be missing.

## More about the client

| You want to | Read |
| --- | --- |
| Send an invoice again after an error, correct one, or store it until you send it | [Send again safely](https://docs.fatoority.com/javascript/reference/send-again/) |
| Check the invoice that ZATCA returned, before you give it to the buyer | [Cleared invoices](https://docs.fatoority.com/javascript/reference/cleared-invoices/) |
| Report a standard invoice while ZATCA has disabled clearance | [When clearance is disabled](https://docs.fatoority.com/javascript/reference/clearance-disabled/) |
| Keep ZATCA's response as it came, read it later, or send with your own HTTP code | [Store and decode responses](https://docs.fatoority.com/javascript/reference/stored-responses/) |
| Load, renew or replace credentials | [Credentials and renewal](https://docs.fatoority.com/javascript/reference/credentials/) |

## Client settings

The defaults are made for real use, so set only what you need:

| Setting | Default | What it does |
| --- | --- | --- |
| Timeout | 60 seconds | Limits the whole request, until the last byte of the response |
| Largest response | 16 MiB | Stops reading a response that is larger |
| Endpoint | The address of the [environment](https://docs.fatoority.com/javascript/reference/configuration/) | Sends the requests to another address |
| Proxy | Up to `fetch` | Use your own `fetch` |
| Disabled clearance | Off | Only for the sandbox: it responds as if [ZATCA had disabled clearance](https://docs.fatoority.com/javascript/reference/clearance-disabled/#sandbox) |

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

An endpoint or another setting that the library cannot use
is an error before anything is sent, with the details type
[`client_config`](https://docs.fatoority.com/javascript/reference/errors/#details).

### Time and size

Keep the timeout long. A short one tells you sooner that something is wrong, but more often you do not know whether
ZATCA has the invoice, and have to [send the same XML again](https://docs.fatoority.com/javascript/reference/send-again/). We know of no published limit for how long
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
- A production client needs `https`. Only `localhost` and the other addresses of the same machine can use `http`.

### What is sent, and how often

The library sends one request for each call. It never sends it again, and never follows a redirect.
What happens below that, such as a connection that is opened again, is up to `fetch`.

Any response outside 2xx is an error, except a duplicate and the HTTP 428 that comes with the credentials when
you [renew](https://docs.fatoority.com/javascript/reference/credentials/#renewal).

## Calls

Import the types from `fatoority`.

| Method on `client` | Promise resolves to |
| --- | --- |
| `requestComplianceCsid(csr, otp, options = {})` | `ComplianceCsid` |
| `requestProductionCsid(credentials, options = {})` | `ProductionCsid` |
| `renewCsid(credentials, csr, otp, acceptLanguage = null, options = {})` | `RenewalOutcome` |
| `checkInvoiceCompliance(invoice, credentials, options = {})` | `ValidationResponse` |
| `reportSimplifiedInvoice(invoice, credentials, acceptLanguage = null, options = {})` | `ValidationResponse` |
| `clearStandardInvoice(invoice, credentials, acceptLanguage = null, options = {})` | `ValidationResponse` |
| `reportStandardInvoice(invoice, credentials, acceptLanguage = null, options = {})`: only [while clearance is disabled](https://docs.fatoority.com/javascript/reference/clearance-disabled/) | `ValidationResponse` |

Every `options` takes `{ signal: AbortSignal }`, which you can use to
cancel a call or limit its time. For browsers, CORS and your own `fetch`, see
[API requests](https://docs.fatoority.com/javascript/reference/package/#api-requests).

### Responses

| Member | Value |
| --- | --- |
| `response.httpStatus` | Number or `null` |
| `response.outcome` | `InvoiceOutcome.Accepted`, `.Rejected`, `.Unknown`, or `.Duplicate` |
| `response.shouldResendToConfirm` | `boolean`. Whether [sending the invoice again](https://docs.fatoority.com/javascript/reference/send-again/) tells you what happened |
| `response.ensureAccepted()` | `undefined`; throws unless accepted. |
| `response.validationResults()` | `ValidationResults` |
| `response.reportingStatus` | `ReportingStatus` (`Reported`, `NotReported`, `Unknown`) or `null` |
| `response.clearanceStatus` | `ClearanceStatus` (`Cleared`, `NotCleared`, `Unknown`) or `null` |
| `response.reportingStatusRaw` / `clearanceStatusRaw` / `qrSellerStatus` / `qrBuyerStatus` | String or `null` |
| `response.matchClearedInvoice(submitted)` | `ClearedInvoice` or `null`: see [the cleared invoice](https://docs.fatoority.com/javascript/reference/cleared-invoices/) |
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

To send with your own HTTP code, prepare the request first: [prepared requests](https://docs.fatoority.com/javascript/reference/stored-responses/#prepared-requests).
