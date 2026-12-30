# JavaScript package

Source: https://docs.fatoority.com/javascript/reference/package/

The package is `fatoority`. It is WebAssembly with TypeScript declarations, so there is nothing
to compile and no `@types` package.

| Runtime | Needs |
| --- | --- |
| Node.js | Version 22 or later |
| Browsers | A modern browser, with WebAssembly, Web Crypto and top-level await |
| Deno, Bun, serverless | Not tested. They need WebAssembly, Web Crypto, `FinalizationRegistry` and top-level await. |
| TypeScript | `moduleResolution` set to `NodeNext` or `bundler` |

## Values

| Value | JavaScript type |
| --- | --- |
| Amount, quantity or rate | `string`, such as `'15.25'`. A `number` cannot hold most amounts exactly. Use a library such as `decimal.js` to calculate. |
| Invoice counter | `bigint` |
| Bytes, as input | `Uint8Array`, which includes a Node.js `Buffer`, or an array of numbers |
| Bytes, as output | `Bytes`. `toUint8Array()` gives you a copy. |
| Optional value | `null` when it is missing. An empty string is not missing. |
| Invoice flags | A `number`. Combine flags with `|`, such as `InvoiceFlag.Export.bit | InvoiceFlag.Summary.bit`. |

A choice is a static member, such as `Environment.Simulation`, `VatCategory.Standard` or
`InvoiceOutcome.Duplicate`. Its `.value` is the name as a string.

A status in a ZATCA response is `null` when it is missing, and `Unknown` when this version does
not know it. Then the property that ends in `Raw`, such as `reportingStatusRaw`, has ZATCA's
text.

Simple values are properties, such as `invoice.xml`. Anything that takes an argument, returns
another object or changes something is a method, such as `response.validationResults()`.
[Lists](https://docs.fatoority.com/javascript/reference/invoice-model/#lists) are methods that return an array, such as `results.warnings()`.

## Objects and memory

JavaScript frees the objects for you, but not at a certain moment, and a private key is not
wiped from memory.

`builder.build()`, `signer.sign(invoice)` and `signed.intoXml()` use up the object, even when
they fail. Using it again throws an error, so start with a new one.

Every worker loads its own copy of the library. Send XML or PEM text to a worker, not objects.
A validation report is plain data, so you can send that.

## API requests

`new ZatcaClient(config)` uses the global `fetch`. To use another one, for example with a proxy,
pass `new ZatcaClient(config, { fetch: myFetch })`. For your own test server and more, see
[client settings](https://docs.fatoority.com/javascript/reference/api-client/#client-settings).

Each request times out after 60 seconds. Set another limit like this:

```js
const client = new ZatcaClient(config, { timeoutMs: 30_000 });
```

To cancel a request yourself, or to give one less time than the others, pass an `AbortSignal` as
`{ signal }` in the last argument of any method.

### Prepared requests

A prepared request lets you [keep ZATCA's response as it came](https://docs.fatoority.com/javascript/reference/stored-responses/#send), or send the request
with your own HTTP code:

```js
const request = client.prepareReportSimplifiedInvoice(invoice, credentials);
```

| Member | Value |
| --- | --- |
| `method`, `url` | `string` |
| `headersJson` | A JSON list of name and value pairs. They contain your credentials, so do not log them. |
| `body()` | `Bytes`. Copy them with `toUint8Array()` before you `await` anything. |
| `decodeResponse(response)` | The credentials or the response, for a response from `client.send(request)` or [your own](https://docs.fatoority.com/javascript/reference/stored-responses/#http-failures-and-custom-transport) with its headers. It throws for a refused request. |

Pass every response to `decodeResponse`, failures too, and do not follow redirects. Or let
`sendPrepared(request, { fetch, signal, timeoutMs, maxResponseBytes })` from `fatoority` do all of this.

`Xml.validateZatca` from `fatoority/raw` does not read the clock, so there you have to set the
time to check against.

## Browsers

The package loads `fatoora_ffi.wasm` from the folder of its modules. If your bundler moves the
modules, make it copy that file too. Serve the page over HTTPS.

ZATCA's servers may not accept requests from a web page (CORS). Send them from your own server.
That also keeps the credentials and private key out of the browser.
