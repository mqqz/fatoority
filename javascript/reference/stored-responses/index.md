# Store and decode responses

Source: https://docs.fatoority.com/javascript/reference/stored-responses/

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

Save this file, or [download it](https://docs.fatoority.com/assets/examples/javascript/recovery.mjs):

```js title="recovery.mjs"
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { HttpResponse, InvoiceOperation, ValidationResponse } from 'fatoority';

/** Keep an answer, also one that broke off or is too large. A database row with six columns works as well. */
function store(operation, response) {
  writeFileSync('response.body', response.body);
  writeFileSync('response.txt', JSON.stringify([
    operation.value, response.status, response.isComplete, response.exceededLimit, response.retryAfterMs]));
}

/**
 * Read the answer again. This needs no client, invoice or credentials. An incomplete answer
 * throws the same kind of error as before, and never gives the outcome of the part that arrived.
 */
function load() {
  const [operation, status, isComplete, exceededLimit, retryAfterMs] = JSON.parse(readFileSync('response.txt', 'utf8'));
  // An error keeps how long the server asked you to wait.
  const headers = retryAfterMs === null ? {} : { 'retry-after': String(retryAfterMs / 1000) };
  const response = new HttpResponse(status, headers, readFileSync('response.body'), { isComplete, exceededLimit });
  return ValidationResponse.decodeResponse(InvoiceOperation[operation], response);
}

if (existsSync('response.txt')) {
  const response = load();
  console.log('Outcome:', response.outcome.value);
  const results = response.validationResults();
  for (const message of results.warnings()) console.log('Warning:', message.code);
} else {
  // `client.send(request)` gives you ZATCA's answer. We made this one up.
  const body = `{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                "reportingStatus": "REPORTED"}`;
  store(InvoiceOperation.Reporting, new HttpResponse(200, {}, new TextEncoder().encode(body)));
  console.log('Stored the answer. Run this again to read it.');
}

```

Run it:

```sh
node recovery.mjs
```

You should see:

```text
Stored the answer. Run this again to read it.
```

Run it a second time to see the outcome.

Reading a stored response does not prove that it came from ZATCA. Protect your storage from changes.

## Keep the response before you decode it

`client.reportSimplifiedInvoice`
and the other calls only give you the decoded result. To get the response itself, prepare the request, send it and
decode the response in three steps. `store` is the function of the example above:

```js
const request = client.prepareReportSimplifiedInvoice(invoice, credentials);
const response = await client.send(request);
store(request.operation, response);
const result = request.decodeResponse(response);
```

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

Sending gives you a response for **every** HTTP status, so you can also store a refusal. The error comes when
you decode it.

| On the response | Content |
| --- | --- |
| `status` | The HTTP status |
| `body` | The bytes of the body, unchanged. If the body is not complete, the part that arrived. |
| `isComplete` | Whether the whole body arrived. If you store a response that broke off, [store this too](https://docs.fatoority.com/javascript/reference/stored-responses/#incomplete-responses). |
| `exceededLimit` | The limit in bytes, if the body was not read to the end because it is larger. Nothing for a complete body and for one that broke off. [Store this too](https://docs.fatoority.com/javascript/reference/stored-responses/#incomplete-responses). |
| `headers` | All headers. If the gateway sends a request ID, it is here, and it helps when you ask ZATCA for support. |
| `retryAfterMs` | How long the server asks you to wait, from the `Retry-After` header, if it is there |

A request only goes to the address it was prepared for. A client with another endpoint refuses it.

## A response that broke off

A response without its whole body still has a status, and that can tell you what to do next. Store it too, with
the fact that it is not complete and the limit that it exceeded, and give both back when you decode it:

```javascript
const headers = retryAfterMs === null ? {} : { 'retry-after': String(retryAfterMs / 1000) };
const response = new HttpResponse(status, headers, body, { isComplete, exceededLimit });
const result = ValidationResponse.decodeResponse(operation, response);
```

An incomplete response is never accepted and never a duplicate. If the body matters, you get a `NetworkError`, of the type `api_response_read` or `api_response_too_large`. The same request
can get the whole body after the first, and gets the second again until you
[raise the limit](https://docs.fatoority.com/javascript/reference/api-client/#client-settings). If the body does not matter, such as for HTTP 503, you get the error
of the status. The error [says whether to send the same signed XML again](https://docs.fatoority.com/javascript/reference/send-again/).

## Responses with credentials

You can store the response to a request for credentials too. Instead of the operation, store two things that it does
not say:

| Store | Why |
| --- | --- |
| What you asked for: compliance credentials, production credentials or a renewal | Each has [its own function](https://docs.fatoority.com/javascript/reference/stored-responses/#stored-response-functions) to read the response, and **more than one can read the same successful body**. The wrong one can give you compliance credentials as production ones, without an error. |
| The [environment](https://docs.fatoority.com/javascript/reference/configuration/) | The credentials only work there. The prepared request has it. |

The other values are the same. Make the response from them [as above](https://docs.fatoority.com/javascript/reference/stored-responses/#incomplete-responses), then use the function of
the request. Here for production credentials:

```javascript
const credentials = ProductionCsid.decodeResponse(environment, response);
```

You get the same credentials or the same kind of error as from the prepared request. If part of a body with
credentials is missing, you get an error. For a request with an OTP the credentials are lost:
[ask again with a new OTP](https://docs.fatoority.com/javascript/reference/credentials/#unclear-renewal). The exchange for production credentials has no OTP, so send the same
request again. If the body was above the limit, raise the limit first.

The body has the token and the secret, so **store it as carefully as a password**, also if it broke off.

## Your own HTTP code

To send requests with your own HTTP code,
prepare a request, send its method, address, headers and body unchanged, and decode the response:

- Decode failures too, and do not follow redirects.
- Do not log the headers: they contain your credentials.
- The endpoint is part of the address. The other [settings](https://docs.fatoority.com/javascript/reference/api-client/#client-settings) do not apply: time limits, the
  size of the response and repeated requests are up to your code.
- Give the library the headers of the response too. Only they say how long to wait before you
  [send the invoice again](https://docs.fatoority.com/javascript/reference/send-again/).
- If the response broke off, [say so](https://docs.fatoority.com/javascript/reference/stored-responses/#incomplete-responses) when you make it.

```js
// `reply` is a Response of `fetch`. With `node:https`, pass `reply.statusCode`, `reply.headers` and the body.
const response = new HttpResponse(reply.status, reply.headers, new Uint8Array(await reply.arrayBuffer()));
const result = request.decodeResponse(response);
```

## Prepared requests

Each method above has a `prepare` counterpart with the same arguments, without `options`:
`prepareRequestComplianceCsid`, `prepareRequestProductionCsid`, `prepareRenewCsid`,
`prepareCheckInvoiceCompliance`, `prepareReportSimplifiedInvoice`,
`prepareClearStandardInvoice` and `prepareReportStandardInvoice`. They send nothing, and are not promises. They return
`ComplianceRequest`, `ProductionRequest`, `RenewalRequest`, or `InvoiceRequest`
according to the operation.

`await client.send(request, options = {})` gives you [the response as it came](https://docs.fatoority.com/javascript/reference/stored-responses/#send), an `HttpResponse`.
`request.decodeResponse(response)` returns what the method above returns.
`new HttpResponse(status, headers, body, { isComplete: true, exceededLimit: null })` makes one from [your own HTTP code](https://docs.fatoority.com/javascript/reference/stored-responses/#http-failures-and-custom-transport). You can leave out the options.

`request.method`, `url`, and `headersJson` are strings; `body()` returns
`Bytes`; `toUint8Array()` copies it. `request.operation` is the `InvoiceOperation` of an
`InvoiceRequest`, and `request.env` the `Environment` of the others. `request.decode(status, body)` of 0.8 is deprecated.
`await sendPrepared(request, { fetch, signal, timeoutMs, maxResponseBytes })` sends and decodes in one
step, with a `fetch` for this request. For a renewal, all of them give you the same
[`RenewalOutcome`](https://docs.fatoority.com/javascript/reference/credentials/#renewal).

## Functions for stored responses

| Function | Returns |
| --- | --- |
| `ValidationResponse.decodeResponse(operation, response)` | `ValidationResponse` |
| `ComplianceCsid.decodeResponse(environment, response)` | `ComplianceCsid` |
| `ProductionCsid.decodeResponse(environment, response)` | `ProductionCsid` |
| `decodeRenewalResponse(environment, response)` | `RenewalOutcome` |

`operation` is `InvoiceOperation.Reporting`, `.Clearance`, `.Compliance` or `.StandardReporting`, and `response` is
an `HttpResponse` that you make [from what you stored](https://docs.fatoority.com/javascript/reference/stored-responses/#incomplete-responses). The functions throw the same errors as
the client, and a `TypeError` for another type of response. See
[Reading a stored response](https://docs.fatoority.com/javascript/reference/stored-responses/#stored-responses).
