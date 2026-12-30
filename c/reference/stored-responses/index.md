# Store and decode responses

Source: https://docs.fatoority.com/c/reference/stored-responses/

If your program stops after ZATCA responded, it does not have to send the invoice again to know the
result. Store the response, and read it again whenever you need it.

## Store and read a response

| Store | Why |
| --- | --- |
| The operation: reporting, clearance, compliance check or standard reporting | The body does not say which request it belongs to, and the same response can mean different things. HTTP 409 is a duplicate for reporting, which is for simplified invoices, and an error for the others. |
| The HTTP status | A duplicate, for example, only shows in the status. Its body can be empty. |
| The body, byte for byte | It has everything else |
| Whether the body is complete | The connection can break in the middle. What arrived is not ZATCA's whole response, but it shows that ZATCA responded. |
| The limit that the body exceeded, if it did | The same request gets a response that is too large again, until you raise the limit |
| How long the server asks you to wait, if it says | An error such as HTTP 429 has it from the headers, not from the body |

Reading needs no client, no credentials and no invoice, and sends nothing. You get the same
response as the first time, or the same kind of error. If the body claims to have another status or operation, that is
ignored: only the values you stored count.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/c/recovery.c):

```c title="recovery.c"
#include "fatoora.h"
#include <stdio.h>
#include <string.h>

/* Keeps an answer, also one that broke off or is too large. A database row with six columns works as well. */
static bool store(FatooraInvoiceOperation operation, const FatooraHttpResponse *response) {
    bool complete = false, written = false, too_large = false, has_wait = false;
    uint16_t status = 0;
    uint32_t limit = 0, wait = 0;
    FatooraBytes *body = NULL;
    FatooraBytesView view;
    if (fatoora_http_response_is_complete(response, &complete, NULL) != FATOORA_OK) return false;
    if (fatoora_http_response_status(response, &status, NULL) != FATOORA_OK) return false;
    if (fatoora_http_response_exceeded_limit(response, &limit, &too_large, NULL) != FATOORA_OK) return false;
    if (fatoora_http_response_retry_after_seconds(response, &wait, &has_wait, NULL) != FATOORA_OK) return false;
    if (fatoora_http_response_body(response, &body, NULL) != FATOORA_OK) return false;
    FILE *file = fopen("response.body", "wb");
    if (file) {
        written = fatoora_bytes_as_slice(body, &view, NULL) == FATOORA_OK &&
                  fwrite(view.data, 1, view.len, file) == view.len;
        written = !fclose(file) && written;
    }
    fatoora_bytes_free(body);
    file = written ? fopen("response.txt", "w") : NULL;
    if (!file) return false;
    /* The numbers of the operations never change. -1 is a value that the response does not have. */
    written = fprintf(file, "%d %d %d %lld %lld", (int)operation, (int)status, complete,
                      too_large ? (long long)limit : -1, has_wait ? (long long)wait : -1) > 0;
    return !fclose(file) && written;
}

/* Reads the answer again. This needs no client, invoice or credentials. An incomplete answer
   gives the same kind of error as before, and never the outcome of the part that arrived. */
static FatooraStatus load(FILE *details, FatooraValidationResponse **out, FatooraError **error) {
    int operation = -1, status = 0, complete = 0;
    long long limit = -1, wait = -1;
    char seconds[24];
    static uint8_t body[1024 * 1024];
    size_t body_len = 0;
    bool whole_file = false;
    FatooraHttpResponse *response = NULL;
    FILE *file = fopen("response.body", "rb");
    if (file) {
        body_len = fread(body, 1, sizeof body, file);
        /* A cut body can still decode, without the cleared invoice at its end. */
        whole_file = fgetc(file) == EOF && !ferror(file);
        fclose(file);
    }
    if (!whole_file ||
        fscanf(details, "%d %d %d %lld %lld", &operation, &status, &complete, &limit, &wait) != 5) return FATOORA_IO;
    if (status < 0 || status > UINT16_MAX || limit > UINT32_MAX || wait > UINT32_MAX) return FATOORA_IO;
    FatooraStatus result = fatoora_http_response_new((uint16_t)status, body, body_len, &response, error);
    /* An error keeps how long the server asked you to wait. */
    if (result == FATOORA_OK && wait >= 0) {
        snprintf(seconds, sizeof seconds, "%lld", wait);
        result = fatoora_http_response_add_header(response, "Retry-After", seconds, error);
    }
    if (result == FATOORA_OK && limit >= 0) result = fatoora_http_response_mark_too_large(response, (uint32_t)limit, error);
    else if (result == FATOORA_OK && !complete) result = fatoora_http_response_mark_incomplete(response, error);
    if (result == FATOORA_OK) {
        result = fatoora_validation_response_decode_response(
            (FatooraInvoiceOperation)operation, response, out, error);
    }
    fatoora_http_response_free(response);
    return result;
}

static const char *outcome_name(FatooraInvoiceOutcome outcome) {
    switch (outcome) {
        case FATOORA_OUTCOME_ACCEPTED: return "accepted";
        case FATOORA_OUTCOME_DUPLICATE: return "duplicate"; /* ZATCA already has it: treat it as accepted. */
        case FATOORA_OUTCOME_REJECTED: return "rejected";
        default: return "unknown";
    }
}

int main(void) {
    FILE *details = fopen("response.txt", "r");
    if (!details) {
        /* fatoora_zatca_client_send_invoice_request gives you ZATCA's answer. We made this one up. */
        const char *body = "{\"validationResults\": {\"status\": \"WARNING\", \"warningMessages\": [{\"code\": \"BR-KSA-98\"}]}, "
                           "\"reportingStatus\": \"REPORTED\"}";
        FatooraHttpResponse *answer = NULL;
        bool stored = fatoora_http_response_new(200, (const uint8_t *)body, strlen(body), &answer, NULL) == FATOORA_OK &&
                      store(FATOORA_OPERATION_REPORTING, answer);
        fatoora_http_response_free(answer);
        if (!stored) return 1;
        puts("Stored the answer. Run this again to read it.");
        return 0;
    }
    FatooraError *error = NULL;
    FatooraValidationResponse *response = NULL;
    FatooraInvoiceOutcome outcome = FATOORA_OUTCOME_UNKNOWN;
    FatooraStatus status = load(details, &response, &error);
    fclose(details);
    if (status == FATOORA_OK) status = fatoora_validation_response_outcome(response, &outcome, &error);
    if (status == FATOORA_OK) printf("Outcome: %s\n", outcome_name(outcome));
    else fprintf(stderr, "Error %d: %s\n", (int)status, error ? fatoora_error_message(error) : "cannot read the files");
    fatoora_validation_response_free(response);
    fatoora_error_free(error);
    return status == FATOORA_OK ? 0 : 1;
}

```

Run it:

```sh
cc -std=c11 -Iinclude recovery.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o recovery
./recovery
```

You should see:

```text
Stored the answer. Run this again to read it.
```

Run it a second time to see the outcome.

Reading a stored response does not prove that it came from ZATCA. Protect your storage from changes.

## Keep the response before you decode it

`fatoora_zatca_client_report_simplified_invoice`
and the other calls only give you the decoded result. To get the response itself, prepare the request, send it and
decode the response in three steps. `store` is the function of the example above:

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

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

| Function | Content |
| --- | --- |
| `fatoora_http_response_status` | The HTTP status |
| `fatoora_http_response_body` | The bytes of the body, unchanged. If the body is not complete, the part that arrived. |
| `fatoora_http_response_is_complete` | Whether the whole body arrived. If you store a response that broke off, [store this too](https://docs.fatoority.com/c/reference/stored-responses/#incomplete-responses). |
| `fatoora_http_response_exceeded_limit` | The limit in bytes, if the body was not read to the end because it is larger. Nothing for a complete body and for one that broke off. [Store this too](https://docs.fatoority.com/c/reference/stored-responses/#incomplete-responses). |
| `fatoora_http_response_headers_json` and `fatoora_http_response_header` | All headers. If the gateway sends a request ID, it is here, and it helps when you ask ZATCA for support. |
| `fatoora_http_response_retry_after_seconds` | How long the server asks you to wait, from the `Retry-After` header, if it is there |

A request only goes to the address it was prepared for. A client with another endpoint refuses it.

## A response that broke off

A response without its whole body still has a status, and that can tell you what to do next. Store it too, with
the fact that it is not complete and the limit that it exceeded, and give both back when you decode it:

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

An incomplete response is never accepted and never a duplicate. If the body matters, you get `FATOORA_NETWORK`, of the type `api_response_read` or `api_response_too_large`. The same request
can get the whole body after the first, and gets the second again until you
[raise the limit](https://docs.fatoority.com/c/reference/api-client/#client-settings). If the body does not matter, such as for HTTP 503, you get the error
of the status. The error [says whether to send the same signed XML again](https://docs.fatoority.com/c/reference/send-again/).

## Responses with credentials

You can store the response to a request for credentials too. Instead of the operation, store two things that it does
not say:

| Store | Why |
| --- | --- |
| What you asked for: compliance credentials, production credentials or a renewal | Each has [its own function](https://docs.fatoority.com/c/reference/stored-responses/#stored-response-functions) to read the response, and **more than one can read the same successful body**. The wrong one can give you compliance credentials as production ones, without an error. |
| The [environment](https://docs.fatoority.com/c/reference/configuration/) | The credentials only work there. The prepared request has it. |

The other values are the same. Make the response from them [as above](https://docs.fatoority.com/c/reference/stored-responses/#incomplete-responses), then use the function of
the request. Here for production credentials:

```c
FatooraProductionCsid *credentials = NULL;
fatoora_production_csid_decode_response(environment, response, &credentials, &error);
```

You get the same credentials or the same kind of error as from the prepared request. If part of a body with
credentials is missing, you get an error. For a request with an OTP the credentials are lost:
[ask again with a new OTP](https://docs.fatoority.com/c/reference/credentials/#unclear-renewal). The exchange for production credentials has no OTP, so send the same
request again. If the body was above the limit, raise the limit first.

The body has the token and the secret, so **store it as carefully as a password**, also if it broke off.

## Your own HTTP code

To send requests with your own HTTP code,
prepare a request, send its method, address, headers and body unchanged, and decode the response:

- Decode failures too, and do not follow redirects.
- Do not log the headers: they contain your credentials.
- The endpoint is part of the address. The other [settings](https://docs.fatoority.com/c/reference/api-client/#client-settings) do not apply: time limits, the
  size of the response and repeated requests are up to your code.
- Give the library the headers of the response too. Only they say how long to wait before you
  [send the invoice again](https://docs.fatoority.com/c/reference/send-again/).
- If the response broke off, [say so](https://docs.fatoority.com/c/reference/stored-responses/#incomplete-responses) when you make it.

```c
FatooraHttpResponse *response = NULL;
FatooraValidationResponse *result = NULL;
if (fatoora_http_response_new(http_status, body, body_len, &response, &error) == FATOORA_OK) {
    if (retry_after) /* NULL if the response does not have it, like most */
        fatoora_http_response_add_header(response, "Retry-After", retry_after, NULL);
    fatoora_invoice_request_decode_response(request, response, &result, &error);
}
fatoora_validation_response_free(result);
fatoora_http_response_free(response);
```

Call `fatoora_http_response_add_header` once for each header that the response has. `Retry-After` and `Date` are the
ones that matter here. Decode the response even if a header cannot be added.

## Prepared requests

Add `prepare_` after `fatoora_zatca_client_` in the seven HTTP function names above.
Inputs are identical; the output changes to `FatooraComplianceRequest **` for CSR
issuance, `FatooraProductionRequest **` for production issuance,
`FatooraRenewalRequest **` for renewal, or `FatooraInvoiceRequest **` for invoice operations.

Request accessors use `fatoora_compliance_request_`, `fatoora_production_request_`,
`fatoora_renewal_request_`, or `fatoora_invoice_request_`. `method`, `url`, and `headers_json` take `self`,
`char **out`, and `error`; `body` uses `FatooraBytes **out`.
`fatoora_invoice_request_operation` writes a `FatooraInvoiceOperation`, and `env` of the other
three a `FatooraEnvironment`.

`fatoora_zatca_client_send_invoice_request`, and the same with `compliance`, `production` and
`renewal`, take `self`, the request, `FatooraHttpResponse **out` and `error`. They give you
[the response as it came](https://docs.fatoority.com/c/reference/stored-responses/#send). `decode_response` of the request takes `self`,
`const FatooraHttpResponse *response`, the output pointer of the HTTP function, and `error`.
`decode` of the request, which 0.8 has, takes only a status and a body and is deprecated.
`fatoora_http_response_new` and `fatoora_http_response_add_header` make a response from
[your own HTTP code](https://docs.fatoority.com/c/reference/stored-responses/#http-failures-and-custom-transport), and `fatoora_http_response_mark_incomplete` says that
[its body broke off](https://docs.fatoority.com/c/reference/stored-responses/#incomplete-responses), or `fatoora_http_response_mark_too_large` that it is above a limit. The [functions for stored responses](https://docs.fatoority.com/c/reference/stored-responses/#stored-response-functions) decode it without the request.
`fatoora_http_response_retry_after_seconds` writes `uint32_t *out` and `bool *has_value`.
The request owns its data, so you can free the client and inputs first.

## Functions for stored responses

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
[from what you stored](https://docs.fatoority.com/c/reference/stored-responses/#incomplete-responses). It stays yours: you can free it before the result. The functions return the
same status codes as the client. See [Reading a stored response](https://docs.fatoority.com/c/reference/stored-responses/#stored-responses).
