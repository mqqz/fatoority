# API client

Source: https://docs.fatoority.com/c/reference/api-client/

The client gets credentials from ZATCA and sends it signed invoices. For a walkthrough, see
[Report and clear invoices](https://docs.fatoority.com/c/guides/api/).

## Create a client

```c
FatooraConfig *config = NULL;
FatooraZatcaClient *client = NULL;
if (fatoora_config_new(FATOORA_NON_PRODUCTION, &config, &error) == FATOORA_OK)
    fatoora_zatca_client_new(config, &client, &error);
fatoora_config_free(config);
```

`fatoora_zatca_client_with_timeout` also takes a timeout in milliseconds: zero is `FATOORA_INVALID_INPUT`, and a
slower request returns `FATOORA_NETWORK`. A `FatooraZatcaClientBuilder` sets [everything else](https://docs.fatoority.com/c/reference/api-client/#client-settings).
Calls block until they finish.

Choose the [environment](https://docs.fatoority.com/c/reference/configuration/) that your credentials belong to. **Keep one client and use it for every
request.** It keeps its connections open, which saves time.

## Operations

| Operation | Needs | Returns |
| --- | --- | --- |
| Get compliance credentials | A [CSR](https://docs.fatoority.com/c/reference/csr/) and the OTP from the Fatoora portal | Compliance credentials (CCSID), with a request ID |
| Get production credentials | Compliance credentials with their request ID | Production credentials (PCSID) |
| Renew production credentials | Production credentials, a new CSR and an OTP | [Compliance or production credentials](https://docs.fatoority.com/c/reference/credentials/#renewal) |
| Check an invoice | A signed invoice and compliance credentials | A response. The invoice is not reported or cleared. |
| Report an invoice | A signed simplified invoice and production credentials | A response |
| Clear an invoice | A signed standard invoice and production credentials | A response, with the [cleared invoice](https://docs.fatoority.com/c/reference/cleared-invoices/) |
| Report a standard invoice | The same, and only [while ZATCA has disabled clearance](https://docs.fatoority.com/c/reference/clearance-disabled/) | A response, without a cleared invoice |

"Production credentials" is ZATCA's name for them in every environment, the sandbox included. The wrong kind of
invoice, or credentials from another environment, is an error before anything is sent.

Reporting, clearing and renewing also take a language for ZATCA's messages: `en`, which is the default, or `ar`.
Capitals and a region make no difference, so `ar-SA` works too. Another language is an error before anything is
sent. Do not ask for Arabic when you clear: the library only recognises in English that
[clearance is disabled](https://docs.fatoority.com/c/reference/clearance-disabled/).

[Calls](https://docs.fatoority.com/c/reference/api-client/#calls) has the signatures.

## The response

**Check the outcome before you treat an invoice as reported or cleared.**
`fatoora_validation_response_ensure_accepted` passes for accepted
and duplicate invoices, and fails for the others.

| Outcome | When you report or clear | When you check |
| --- | --- | --- |
| **Accepted** | `REPORTED` or `CLEARED` | `PASS` or `WARNING` |
| **Duplicate** | ZATCA already has an invoice with this hash | |
| **Rejected** | `NOT_REPORTED` or `NOT_CLEARED` | `ERROR` |
| **Unknown** | The status is missing or not known, or it is good but there are errors | The same |

**A rejection arrives as a response (HTTP 200) or as an error (HTTP 400). Check the outcome, not the status.**
`fatoora_error_outcome(error, &outcome)` gives the outcome of an error. Not every HTTP 400 is a rejection: the outcome is unknown unless
ZATCA clearly says that it refused the invoice. The function returns false if
no readable response came, or one with another error status than 400, whatever its body says. Then see
[Send again safely](https://docs.fatoority.com/c/reference/send-again/).

**A duplicate** is HTTP 409 when you report a simplified invoice and HTTP 208 when you clear. Treat it as accepted,
whatever the other statuses say. A 208 normally contains the cleared invoice. If it does not, see
[no usable invoice](https://docs.fatoority.com/c/reference/cleared-invoices/#no-cleared-invoice).

| Value | Content |
| --- | --- |
| HTTP status | The status of ZATCA's response |
| Validation results | Information, warnings and errors, and the status of the check |
| Reporting and clearance status | ZATCA's status for the invoice |
| Seller and buyer QR status | ZATCA's text |
| Cleared invoice | The invoice that ZATCA returned, in Base64 or as XML, without any check. [Match it](https://docs.fatoority.com/c/reference/cleared-invoices/) with yours instead. |

Every field of a message (type, code, category, text and status) can be missing.

## More about the client

| You want to | Read |
| --- | --- |
| Send an invoice again after an error, correct one, or store it until you send it | [Send again safely](https://docs.fatoority.com/c/reference/send-again/) |
| Check the invoice that ZATCA returned, before you give it to the buyer | [Cleared invoices](https://docs.fatoority.com/c/reference/cleared-invoices/) |
| Report a standard invoice while ZATCA has disabled clearance | [When clearance is disabled](https://docs.fatoority.com/c/reference/clearance-disabled/) |
| Keep ZATCA's response as it came, read it later, or send with your own HTTP code | [Store and decode responses](https://docs.fatoority.com/c/reference/stored-responses/) |
| Load, renew or replace credentials | [Credentials and renewal](https://docs.fatoority.com/c/reference/credentials/) |

## Client settings

The defaults are made for real use, so set only what you need:

| Setting | Default | What it does |
| --- | --- | --- |
| Timeout | 60 seconds | Limits the whole request, until the last byte of the response |
| Connect timeout | 10 seconds | Limits the DNS lookup, the connection and the TLS handshake. It is part of the timeout. |
| Largest response | 16 MiB | Stops reading a response that is larger |
| Endpoint | The address of the [environment](https://docs.fatoority.com/c/reference/configuration/) | Sends the requests to another address |
| Proxy | The one of the system | Sends the requests through a proxy, or never through one |
| Disabled clearance | Off | Only for the sandbox: it responds as if [ZATCA had disabled clearance](https://docs.fatoority.com/c/reference/clearance-disabled/#sandbox) |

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

An endpoint or another setting that the library cannot use
is an error before anything is sent, with the details type
[`client_config`](https://docs.fatoority.com/c/reference/errors/#details).

### Time and size

Keep the timeout long. A short one tells you sooner that something is wrong, but more often you do not know whether
ZATCA has the invoice, and have to [send the same XML again](https://docs.fatoority.com/c/reference/send-again/). We know of no published limit for how long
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
- A production client needs `https`. Only `localhost` and the other addresses of the same machine can use `http`, and not together with a [proxy that you set](https://docs.fatoority.com/c/reference/api-client/#proxies).

The address only ever comes from your code. Until 0.8 the environment variable
`FATOORA_ZATCA_BASE_URL` could change it. Now a client does not start while that variable is set,
unless you set the endpoint: [how to change this](https://docs.fatoority.com/c/upgrading/0.9/#base-url).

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
you [renew](https://docs.fatoority.com/c/reference/credentials/#renewal).

## Calls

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

Use `NULL` for the default language. For the credentials, see [Credentials and renewal](https://docs.fatoority.com/c/reference/credentials/#create).

### Responses

Each getter takes `const FatooraValidationResponse *self`, the output argument
below, then `FatooraError **error`. `ensure_accepted` takes only `self` and `error`.

| Function | Output |
| --- | --- |
| `fatoora_validation_response_http_status` | `uint16_t *out`, `bool *has_value` |
| `fatoora_validation_response_outcome` | `FatooraInvoiceOutcome *out` |
| `fatoora_validation_response_should_resend_to_confirm` | `bool *out`. Whether [sending the invoice again](https://docs.fatoority.com/c/reference/send-again/) tells you what happened |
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

`fatoora_validation_response_match_cleared_invoice` checks and returns the [cleared invoice](https://docs.fatoority.com/c/reference/cleared-invoices/).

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

To send with your own HTTP code, prepare the request first: [prepared requests](https://docs.fatoority.com/c/reference/stored-responses/#prepared-requests).
