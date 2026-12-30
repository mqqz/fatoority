---
title: HTTP client defaults and their evidence
description: Why the native ZATCA client has its timeouts, response limit, proxy, retry and endpoint rules, which sources they rest on, and what is not confirmed.
---

# HTTP client defaults

The settings are in `fatoora-core/src/api/client.rs`, and one request is sent by `ZatcaClient::send` in
`fatoora-core/src/api.rs`. The [reference](/rust/reference/api-client/#client-settings) explains
them to users. This page explains the choices.

## What ZATCA says

| Statement | Source |
| --- | --- |
| An invoice can be "around 10mb". A larger one gets HTTP 413. | [Detailed Guidelines for E-Invoicing](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/e-invoicing_detailed__guideline.pdf), version 2, question 60 |
| HTTP 429, 500, 503 and 504 mean "invoice not received". The action is "Please resend". | The same guidelines, "Overview of responses and required actions" |
| The 10 MB are counted in Base64 | [ZATCA staff in the developer community](https://zatca1.discourse.group/t/what-to-do-if-xml-file-is-over-10-mb/520) |

## The defaults

| Setting | Default | Why, and what it costs |
| --- | --- | --- |
| Response limit | 16 MiB | If the 10 MB were XML, the Base64 in the answer would be 13.3 MB, so both readings fit with room for the messages. One request can use up to about twice the limit while its buffer grows. |
| Timeout | 60 seconds | Our choice. [A developer reports](https://zatca1.discourse.group/t/reporting-api-timeout/8506) reporting calls over 30 seconds that ZATCA had accepted. A longer limit holds a thread for longer. A shorter one gives more unclear results. Without any limit, as until 0.8, a stalled connection holds the caller forever. |
| Connect timeout | 10 seconds | Our choice. It finds an unreachable host long before the timeout. |
| Redirects | Never | The request has credentials. A redirect is an answer with its own status. |
| Repeated requests | Never | The caller decides when to send an invoice again |
| Idle connections | Kept for 90 seconds | The default of reqwest. A client reuses them, so the TLS handshake is not repeated. |

## What reqwest does by itself

Read in the source of the locked versions, reqwest 0.13.5, hyper 1.13.1 and hyper-util 0.1.22:

| Behavior | Default | Here |
| --- | --- | --- |
| Timeouts | None | Both are always set. The timeout runs until the body has been read. |
| Repeats a request that an HTTP/2 server refused (`REFUSED_STREAM`, or `GOAWAY` without an error) | Yes, twice at most | Turned off with `reqwest::retry::never()` |
| Moves a request that was never written to a new connection, when a reused one closes first | Yes | Stays, because reqwest has no setting for it. The server never saw the request. |
| Reads a whole body into memory | Yes, in `bytes()` | The body is read in parts, and each part is checked against the limit before it is kept. `Content-Length` is checked first, but not trusted. |
| Decompresses bodies | Only with features that are not enabled | A small body cannot grow |
| Uses the proxy of the system | Yes | Only for `https`, where the proxy sees an encrypted tunnel. With plain `http` it would see the credentials. |

The tests in `fatoora-core/src/api/client_tests.rs` count the requests that reach a local server. One
of them shows that reqwest with its defaults repeats a refused request, and this client does not.

## The endpoint

Until 0.8 the variable `FATOORA_ZATCA_BASE_URL` replaced the address of every client. Whoever could
set a variable of a production process could receive its credentials and invoices. Now only code can
set an endpoint. The variable is an error instead of being ignored: a test setup that still relies on
it would otherwise send its invoices to ZATCA.

A production endpoint needs `https`, except on the same machine. That exception ends when the caller sets
a proxy: the proxy can be another machine, and it would read the credentials. The rule does not stop code that is
allowed to choose an endpoint from choosing a bad one.

## Where this applies

| Client | Endpoint and response limit | Time limits | One request for each call, below the library too |
| --- | --- | --- | --- |
| Rust, Python, C#, Kotlin, Java, C, C++ | Yes | Yes | Yes |
| `AsyncZatcaClient` in Python | Yes | Yes, connecting through httpx | Up to httpx |
| Dart | Yes | Yes, through `dart:io` | Up to `dart:io` or your client |
| JavaScript | Yes | Only the timeout: `fetch` does not say when it is connected | Up to `fetch` |
| A prepared request that you send | Only the endpoint | No | No |

An error status of a request for credentials is decoded without its body when the body is over the limit or breaks off,
in every client. A 401 to a renewal, for example, stays an authentication error. The same goes for an invoice, except for
HTTP 400 and 409, and HTTP 303 for a clearance: their body has ZATCA's messages, and the same request gives it again. The rule is in `decode_response` in
`fatoora-core/src/api/prepared.rs`, and the clients that send through another library use it too: they turn what they
received into a native `HttpResponse` first.

With `proxy=False`, `AsyncZatcaClient` turns off `trust_env` in httpx. That also turns off
`SSL_CERT_FILE`, so the client loads the certificates itself. The `proxy` argument exists in every version
of httpx that the package allows (0.27 and later).

The native client and `AsyncZatcaClient` do not ask for a compressed answer and do not open one, so
their limit counts the bytes that arrive. `fetch` in JavaScript and `dart:io` open it first, so there the
limit counts the bytes after that.

`AsyncZatcaClient` and Dart use a proxy only for `https`, as the native client does. Dart reads
`HTTPS_PROXY` and `NO_PROXY`, but not `ALL_PROXY` or the settings of the system. A client that the
caller passes in decides for itself.

The clients that send through another library read their limits from the core, so there is one set of
defaults. JavaScript has constants for `sendPrepared`, and a test compares them with the core.

JavaScript uses its own timer and not `AbortSignal.timeout`, because that timer cannot be stopped when the
answer arrives. The error is the same.

## The settings in each language

| Language | Settings are | Why |
| --- | --- | --- |
| Rust, C, C++ | A builder | The usual form in Rust. C and C++ get the native one. |
| Java | A builder | Java has no named arguments. It is a plain object that keeps the settings, so there is nothing to close. |
| Kotlin | Named arguments of `ZatcaClient.create` | Durations are `kotlin.time.Duration`. That mangles the name for Java, so Java does not see this function. |
| C# | `ZatcaClientOptions` | The usual form in .NET. `UseProxy` and its meaning are those of `HttpClientHandler`. |
| Python, Dart, JavaScript | Arguments or options of the constructor | |

Kotlin and Java use the same package. So that Kotlin does not offer two ways, `ZatcaClientBuilder.create`
has `@SinceKotlin("999.9")`: the Kotlin compiler does not resolve it, and Java ignores the annotation.

## What an error says about the request { #outcome }

An error says that a request is unsent only when something proves it:

| Client | A failed connection is unsent | Why |
| --- | --- | --- |
| Rust, Python, C#, Kotlin, Java, C, C++ | Yes | `reqwest::Error::is_connect()` is true only if a `hyper_util` client error has the kind `Connect`. In hyper-util 0.1.22 that comes from opening a connection, before the request is written. |
| `AsyncZatcaClient` | Yes, for `ConnectError` and `ConnectTimeout` of the httpx client it creates | A client that the caller passes in can have a transport that tries again. Its last error says nothing about the first attempt. |
| JavaScript | No | `fetch` gives a `TypeError` for every failure, and can be a function of the caller |
| Dart | No | `dart:io` uses `SocketException` for connecting and for sending |

A mistake in the input of a request, such as a one-time password with a NUL, is unsent too. The bridge marks it in
`request_text` and its neighbors in `fatoora-ffi/src/api.rs`, and the C facade marks a wrong argument of a client
function itself. Other errors with local causes are not marked, although nothing was sent for them. A caller
can load a cleared invoice or a certificate from an answer in the same `try` block, and an error there
must not say that the request never left.

`fetch` runs with `redirect: 'manual'`, so a redirect is a response in Node.js. A browser gives an opaque response with
the status 0 instead, which becomes a network error that is not transient.

A connection that breaks before the request was written, or a timeout of the whole request while it connects,
counts as "not known". Nothing distinguishes it reliably, and the caller does the same next.

HTTP 429 and 5xx are answers, and not proof that ZATCA did not process the invoice, although its guidelines say so.
[A developer reports](https://zatca1.discourse.group/t/reporting-api-timeout/8506) accepted calls without an answer, and
[another](https://zatca1.discourse.group/t/502-and-429-error/11083) got the 429 and 502 as HTML pages of Cloudflare,
which stands before ZATCA. Sending the same XML again is right in both cases, because a repeated invoice is a duplicate.

## What is kept of a response

`HttpResponse` has the status, all headers and the exact bytes. The library picks no headers, because we do not know
which ones ZATCA sends. If the body breaks off, the part that arrived is kept, but `decode_response` refuses it: it can
end so that it reads like a whole answer.

- `Retry-After` is a number of seconds or a date, as in
  [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110#field.retry-after). A date is compared with the `Date` of
  the same response, so the clock of this machine does not matter.
- A successful body must be UTF-8. Until 0.8 a wrong byte became U+FFFD in invoice responses. The body of an HTTP error is
  still shown that way, because it is only for people.
- `Debug`, messages and `details_json()` leave out the values of `binarySecurityToken`, `secret`, `clearedInvoice` and
  `invoice`, also in JSON inside a string. A text that is not JSON is left out whole if it names one of these fields, or
  has an invoice as XML or Base64, or the Base64 of a certificate, as in a token. Messages of serde_json lose the text
  they repeat. `HttpResponse::body`, and `HttpResponseError::body` for invoices, give the text on purpose.
- The errors of requests for credentials are cleaned in the same way, also through a getter. A 2xx or 428 answer should
  have credentials, so its error has nothing of the body: a secret without its field name looks like any other text.
- A wait of more than `u32::MAX` seconds counts as that long. `Duration` in Rust can hold more, but `timedelta` in Python
  and `Duration` in Dart cannot.

A prepared request has the address of the client that made it. `send` refuses it on a client with another endpoint.
Otherwise a request prepared by an ordinary client would leave a test for ZATCA.

## Not confirmed

- **Whether ZATCA sends `Retry-After`.** We found no documentation and no recorded example.
- **Whether every environment sends a request ID.** The sandbox did, on 2026-12-26, in the `x-request-id` header. We
  found no documentation of it.
- **How long ZATCA can take to answer.** We found no published number.
- **The exact size limit**, and whether it counts the XML, the Base64 or the whole request.
- **Whether ZATCA's gateway ever refuses HTTP/2 streams.** The setting does not depend on it.
