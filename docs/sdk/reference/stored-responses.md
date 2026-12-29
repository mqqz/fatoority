---
title: Store and Decode ZATCA Responses
description: Keep every ZATCA response as it came, read it again after a restart in {{ language }}, and send requests with your own HTTP client.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Store and decode responses

If your program stops after ZATCA responded, it does not have to send the invoice again to know the
result. Store the response, and read it again whenever you need it.

## Store and read a response { #stored-responses }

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

{% if slug == "rust" %}
The example keeps the operation and the status as JSON, so add `serde_json`:

```sh
cargo add serde_json
```

{% endif %}
{{ example("recovery", output="Stored the answer. Run this again to read it.") }}

Run it a second time to see the outcome.

Reading a stored response does not prove that it came from ZATCA. Protect your storage from changes.

## Keep the response before you decode it { #send }

`{{ {"python": "client.report_simplified_invoice", "rust": "client.report_simplified_invoice", "csharp": "client.ReportSimplifiedInvoice", "c": "fatoora_zatca_client_report_simplified_invoice"}.get(slug, "client.reportSimplifiedInvoice") }}`
and the other calls only give you the decoded result. To get the response itself, prepare the request, send it and
decode the response in three steps. `{{ {"csharp": "Store"}.get(slug, "store") }}` is the function of the example above:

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
| `{{ names[2] }}` | Whether the whole body arrived. If you store a response that broke off, [store this too](#incomplete-responses). |
| `{{ names[5] }}` | The limit in bytes, if the body was not read to the end because it is larger. Nothing for a complete body and for one that broke off. [Store this too](#incomplete-responses). |
| `{{ names[3] }}` | All headers. If the gateway sends a request ID, it is here, and it helps when you ask ZATCA for support. |
| `{{ names[4] }}` | How long the server asks you to wait, from the `Retry-After` header, if it is there |

A request only goes to the address it was prepared for. A client with another endpoint refuses it.

## A response that broke off { #incomplete-responses }

A response without its whole body still has a status, and that can tell you what to do next. Store it too, with
the fact that it is not complete and the limit that it exceeded, and give both back when you decode it:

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

An incomplete response is never accepted and never a duplicate. If the body matters, you get {% if slug == "rust" %}`ZatcaError::ResponseRead`, or `ResponseTooLarge` with the limit{% elif slug == "c" %}`FATOORA_NETWORK`{% else %}a `Network{{ "Error" if slug in ("python", "javascript") else "Exception" }}`{% endif %}{% if slug != "rust" %}, of the type `api_response_read` or `api_response_too_large`{% endif %}. The same request
can get the whole body after the first, and gets the second again until you
[raise the limit](api-client.md#client-settings). If the body does not matter, such as for HTTP 503, you get the error
of the status. The error [says whether to send the same signed XML again](send-again.md).

## Responses with credentials { #credentials }

You can store the response to a request for credentials too. Instead of the operation, store two things that it does
not say:

| Store | Why |
| --- | --- |
| What you asked for: compliance credentials, production credentials or a renewal | Each has [its own function](#stored-response-functions) to read the response, and **more than one can read the same successful body**. The wrong one can give you compliance credentials as production ones, without an error. |
| The [environment](configuration.md) | The credentials only work there. The prepared request has it. |

The other values are the same. Make the response from them [as above](#incomplete-responses), then use the function of
the request. Here for production credentials:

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
[ask again with a new OTP](credentials.md#unclear-renewal). The exchange for production credentials has no OTP, so send the same
request again. If the body was above the limit, raise the limit first.

The body has the token and the secret, so **store it as carefully as a password**, also if it broke off.

## Your own HTTP code { #http-failures-and-custom-transport }

{% if slug == "python" %}
To use your own HTTP client, pass one to the
[asynchronous client](package.md#asynchronous-client), or
{% else %}
To send requests with your own HTTP code,
{% endif %}
prepare a request, send its method, address, headers and body unchanged, and decode the response:

- Decode failures too, and do not follow redirects.
- Do not log the headers: they contain your credentials.
- The endpoint is part of the address. The other [settings](api-client.md#client-settings) do not apply: time limits, the
  size of the response and repeated requests are up to your code.
- Give the library the headers of the response too. Only they say how long to wait before you
  [send the invoice again](send-again.md).
- If the response broke off, [say so](#incomplete-responses) when you make it.

=== "Rust"

    ```rust
    let response = HttpResponse::new(status, headers, body); // headers: pairs of a name and a value
    let result = request.decode_response(&response)?;
    ```

=== "Python"

    ```python
    # `reply` is a response of httpx.
    response = HttpResponse(reply.status_code, reply.headers, reply.content)
    result = request.decode_response(response)
    ```

=== "JavaScript"

    ```js
    // `reply` is a Response of `fetch`. With `node:https`, pass `reply.statusCode`, `reply.headers` and the body.
    const response = new HttpResponse(reply.status, reply.headers, new Uint8Array(await reply.arrayBuffer()));
    const result = request.decodeResponse(response);
    ```

=== "C#"

    ```csharp
    // `reply` is an HttpResponseMessage.
    using var response = ZatcaHttpResponse.Create(
        (ushort)reply.StatusCode, reply.Headers, await reply.Content.ReadAsByteArrayAsync());
    using var result = request.DecodeResponse(response);
    ```

=== "Kotlin"

    ```kotlin
    // `reply` is a Response of OkHttp.
    ZatcaHttpResponse.create(reply.code, reply.headers.toMultimap(), reply.body!!.bytes()).use { response ->
        request.decodeResponse(response).use { result -> println(result.outcome) }
    }
    ```

=== "Java"

    ```java
    // `reply` is a java.net.http.HttpResponse<byte[]>.
    try (ZatcaHttpResponse response = ZatcaHttpResponse.create(
             reply.statusCode(), reply.headers().map(), reply.body());
         ValidationResponse result = request.decodeResponse(response)) {
        System.out.println(result.getOutcome());
    }
    ```

=== "Dart"

    ```dart
    // `reply` is a Response of package:http.
    final response = ZatcaHttpResponse(
      status: reply.statusCode,
      headers: reply.headers,
      body: reply.bodyBytes,
    );
    final result = request.decodeResponse(response);
    ```

=== "C"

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

## Prepared requests { #prepared-requests }

=== "Rust"

    Prefix each HTTP method above with `prepare_` and use the same arguments. These
    synchronous methods return `Result<ComplianceRequest, ZatcaError>` for CSR issuance,
    `Result<ProductionRequest, ZatcaError>` for production issuance,
    `Result<RenewalRequest, ZatcaError>` for renewal, and
    `Result<InvoiceRequest, ZatcaError>` for invoice operations.

    `prepared.request()` borrows an `HttpRequest`. Its `method()` and `url()` return
    `&str`, `headers()` returns `&[(String, String)]`, and `body()` returns `&[u8]`.
    `operation()` on an `InvoiceRequest` returns its `InvoiceOperation`, and `env()` on the other
    requests returns their `Environment`.
    `client.send(&prepared)` returns `Result<HttpResponse, ZatcaError>` after `.await`. It takes any
    `&impl AsRef<HttpRequest>`, so a prepared request or its `HttpRequest`.
    `prepared.decode_response(&response)` decodes [what it returns](#send) to the corresponding response,
    credentials or `RenewalOutcome` in `Result<_, ZatcaError>`. `decode(status, body)` of 0.8 is deprecated.
    `HttpResponse::new(status, headers, body)` makes one yourself, from
    [your own HTTP client](#http-failures-and-custom-transport) or for a test. The request owns its data, so it can outlive the client, invoice and credentials.

=== "Python"

    Prefix each HTTP method above with `prepare_` and use the same arguments. These methods send
    nothing. They return an `InvoiceRequest` for invoices, and a `ComplianceRequest`,
    `ProductionRequest` or `RenewalRequest` for credentials.

    | Member | Value |
    | --- | --- |
    | `client.send(request)` | `HttpResponse`: [the response as it came](#send) |
    | `request.decode_response(response)` | What the HTTP method returns, from an `HttpResponse` |
    | `HttpResponse(status: int, headers, body: bytes, *, is_complete: bool = True, exceeded_limit: int | None = None)` | A response to [your own HTTP client](#http-failures-and-custom-transport). `headers` has `items()`, like those of most HTTP libraries, or is pairs of a name and a value. |
    | `request.method` / `url` / `body` | `str` / `str` / `bytes` |
    | `request.headers` | `list[tuple[str, str]]`. They contain your credentials, so do not log them. |
    | `request.operation` | The `InvoiceOperation` of an `InvoiceRequest` |
    | `request.env` | The `Environment` of the others |

=== "JavaScript"

    Each method above has a `prepare` counterpart with the same arguments, without `options`:
    `prepareRequestComplianceCsid`, `prepareRequestProductionCsid`, `prepareRenewCsid`,
    `prepareCheckInvoiceCompliance`, `prepareReportSimplifiedInvoice`,
    `prepareClearStandardInvoice` and `prepareReportStandardInvoice`. They send nothing, and are not promises. They return
    `ComplianceRequest`, `ProductionRequest`, `RenewalRequest`, or `InvoiceRequest`
    according to the operation.

    `await client.send(request, options = {})` gives you [the response as it came](#send), an `HttpResponse`.
    `request.decodeResponse(response)` returns what the method above returns.
    `new HttpResponse(status, headers, body, { isComplete: true, exceededLimit: null })` makes one from [your own HTTP code](#http-failures-and-custom-transport). You can leave out the options.

    `request.method`, `url`, and `headersJson` are strings; `body()` returns
    `Bytes`; `toUint8Array()` copies it. `request.operation` is the `InvoiceOperation` of an
    `InvoiceRequest`, and `request.env` the `Environment` of the others. `request.decode(status, body)` of 0.8 is deprecated.
    `await sendPrepared(request, { fetch, signal, timeoutMs, maxResponseBytes })` sends and decodes in one
    step, with a `fetch` for this request. For a renewal, all of them give you the same
    [`RenewalOutcome`](credentials.md#renewal).

=== "C#"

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
    `client.Send(request)` returns a `ZatcaHttpResponse`, [the response as it came](#send), and
    `request.DecodeResponse(response)` returns what the HTTP counterpart returns. Dispose both.
    `request.Decode(status, body)` of 0.8 is obsolete.
    `ZatcaHttpResponse.Create(status, headers, body, isComplete = true, exceededLimit = null)` makes one from
    [your own HTTP client](#http-failures-and-custom-transport), with
    `IEnumerable<KeyValuePair<string, IEnumerable<string>>>` for the headers.
    A prepared request owns its data, so you can dispose the inputs first.

=== "Kotlin"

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
    `client.send(request)`, or `client.sendAsync(request)` in a coroutine, returns a `ZatcaHttpResponse`,
    [the response as it came](#send), and `request.decodeResponse(response)` returns what the HTTP counterpart
    returns. Close both. `request.decode(status, body)` of 0.8 is deprecated.
    `ZatcaHttpResponse.create(status, headers, body)` makes one, complete unless you add `false` or the limit that it exceeded, from
    [your own HTTP client](#http-failures-and-custom-transport), with a `Map<String, List<String>>` for the headers.
    A prepared request owns its data, so you can close the client and inputs first.

=== "Java"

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
    `client.send(request)` returns a `ZatcaHttpResponse`, [the response as it came](#send), and
    `request.decodeResponse(response)` returns what the HTTP counterpart returns. Close both.
    `request.decode(status, body)` of 0.8 is deprecated.
    `ZatcaHttpResponse.create(status, headers, body)` makes one, complete unless you add `false` or the limit that it exceeded, from
    [your own HTTP client](#http-failures-and-custom-transport), with a `Map<String, List<String>>` for the headers.
    A prepared request owns its data, so you can close the client and inputs first.

=== "Dart"

    Each HTTP method has a `prepare` counterpart with the same inputs, such as
    `prepareReportSimplifiedInvoice`. It returns a `PreparedRequest<T>` without sending
    anything. `client.send(request)` gives you [the response as it came](#send), a `ZatcaHttpResponse`, and
    `request.decodeResponse(response)` decodes it. To use your own HTTP code, send its `method`, `url` (`Uri`), `headers` (`Map<String, String>`) and `body`
    (`Uint8List`) unchanged, then decode a
    [`ZatcaHttpResponse` of your own](#http-failures-and-custom-transport).
    You get what the HTTP method returns. `decode(status, body)` of 0.8 is deprecated. `environment` is the environment of the request, and
    `operation` the `InvoiceOperation`, or `null` for a request for credentials.
    Pass non-2xx responses through decoding too, and disable redirects. Do not log the
    headers: they contain credentials. Call `dispose()` afterwards.

=== "C"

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
    [the response as it came](#send). `decode_response` of the request takes `self`,
    `const FatooraHttpResponse *response`, the output pointer of the HTTP function, and `error`.
    `decode` of the request, which 0.8 has, takes only a status and a body and is deprecated.
    `fatoora_http_response_new` and `fatoora_http_response_add_header` make a response from
    [your own HTTP code](#http-failures-and-custom-transport), and `fatoora_http_response_mark_incomplete` says that
    [its body broke off](#incomplete-responses), or `fatoora_http_response_mark_too_large` that it is above a limit. The [functions for stored responses](#stored-response-functions) decode it without the request.
    `fatoora_http_response_retry_after_seconds` writes `uint32_t *out` and `bool *has_value`.
    The request owns its data, so you can free the client and inputs first.

## Functions for stored responses { #stored-response-functions }

=== "Rust"

    | Function | Returns |
    | --- | --- |
    | `ValidationResponse::decode_response(operation: InvoiceOperation, response: &HttpResponse)` | `Result<ValidationResponse, ZatcaError>` |
    | `ComplianceCsid::decode_response(env: Environment, response: &HttpResponse)` | `Result<ComplianceCsid, ZatcaError>` |
    | `ProductionCsid::decode_response(env: Environment, response: &HttpResponse)` | `Result<ProductionCsid, ZatcaError>` |
    | `RenewalOutcome::decode_response(env: Environment, response: &HttpResponse)` | `Result<RenewalOutcome, ZatcaError>` |

    `InvoiceOperation` is `Reporting`, `Clearance`, `Compliance` or `StandardReporting`. It implements `Serialize` and
    `Deserialize`, and more operations can be added. Make the `HttpResponse` [from what you stored](#incomplete-responses). These functions also work on `wasm32` targets. See [Reading a stored response](#stored-responses).

=== "Python"

    | Function | Returns |
    | --- | --- |
    | `ValidationResponse.decode_response(operation: InvoiceOperation, response: HttpResponse)` | `ValidationResponse` |
    | `ComplianceCsid.decode_response(env: Environment, response: HttpResponse)` | `ComplianceCsid` |
    | `ProductionCsid.decode_response(env: Environment, response: HttpResponse)` | `ProductionCsid` |
    | `decode_renewal_response(env: Environment, response: HttpResponse)` | `RenewalOutcome` |

    `InvoiceOperation` is `REPORTING`, `CLEARANCE`, `COMPLIANCE` or `STANDARD_REPORTING`. The functions raise the same errors
    as the client, a `ValueError` for a number that is not in the enum, and a `TypeError` for a member
    of another enum. Make the `HttpResponse` [from what you stored](#incomplete-responses). See [Reading a stored response](#stored-responses).

=== "JavaScript"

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

=== "C#"

    | Method | Returns |
    | --- | --- |
    | `ValidationResponse.DecodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.DecodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.DecodeResponse(environment, response)` | `ProductionCsid` |
    | `RenewalOutcome.DecodeResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.Reporting`, `Clearance`, `Compliance` or `StandardReporting`, `environment` is a
    `ZatcaEnvironment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](#incomplete-responses). The methods throw the same
    exceptions as the client, and an `ArgumentOutOfRangeException` for a number that is not in the enum. See [Reading a stored response](#stored-responses).

=== "Kotlin"

    | Method | Returns |
    | --- | --- |
    | `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
    | `RenewalOutcome.decodeResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.Reporting`, `Clearance`, `Compliance` or `StandardReporting`, `environment` is an
    `Environment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](#incomplete-responses). The methods throw the same exceptions as
    the client. See [Reading a stored response](#stored-responses).

=== "Java"

    | Method | Returns |
    | --- | --- |
    | `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
    | `RenewalOutcome.decodeResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.Reporting`, `Clearance`, `Compliance` or `StandardReporting`, `environment` is an
    `Environment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](#incomplete-responses). The methods throw the same exceptions as
    the client. See [Reading a stored response](#stored-responses).

=== "Dart"

    | Constructor | Creates |
    | --- | --- |
    | `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
    | `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
    | `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
    | `RenewalOutcome.decodeResponse(environment, response)` | `RenewalOutcome` |

    `operation` is `InvoiceOperation.reporting`, `clearance`, `compliance` or `standardReporting`, `environment` is an
    `Environment`, and `response` is a `ZatcaHttpResponse` that you make [from what you stored](#incomplete-responses). They throw the same exceptions as
    the client. See [Reading a stored response](#stored-responses).

=== "C"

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
