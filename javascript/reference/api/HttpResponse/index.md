[All types](https://docs.fatoority.com/javascript/reference/api/)

# HttpResponse

Source: https://docs.fatoority.com/javascript/reference/api/HttpResponse/

An HTTP response before it is decoded: as it arrived from `ZatcaClient.send`, or your own.

Store its `status` and `body`, with the operation or environment of the request, to decode it again later. The body can have an invoice, or the token and secret of new credentials, so protect it and keep it out of your logs.

## Constructor

### `HttpResponse`

```ts
new HttpResponse(
    status: number,
    headers: Headers | Iterable<readonly [string, string]> | Readonly<Record<string, string | readonly string[] | undefined>>,
    body: Uint8Array,
    options?: { readonly isComplete?: boolean; readonly exceededLimit?: number | null }
)
```

A response that you received with your own HTTP client or stored, or for a test. Pass it to any `decodeResponse`, or to `decodeRenewalResponse`. Set `isComplete` to `false` if part of the body is missing, because the connection broke, for example. Set `exceededLimit`, in bytes, if the body was not read to the end because it is larger: the `exceededLimit` of a response that you stored. The response is not complete then. With its headers, an error has `retryAfterMs`. `headers` can be those of `fetch`, or `response.headers` of `node:http`, `node:https` and `node:http2`.

Throws a `RangeError` if `status` is not a whole number from 0 to 65535. `decodeResponse` refuses a number that is no HTTP status.

## Properties

| Property | Description |
| --- | --- |
| `status: number` | The HTTP status. |
| `headers: Headers` | Every response header. If the gateway sends a request ID, it is here: `headers.get(name)`, in any case. |
| `body: Uint8Array` | The exact bytes of the body, or those that arrived if it is not complete. |
| `isComplete: boolean` | Whether the whole body was read. It is not if the connection broke, the request timed out or the body is larger than the limit. If you store an incomplete response, store this and `exceededLimit` too. |
| `exceededLimit: number \| null` | The limit in bytes, if the body was not read to the end because it is larger, or `null`: for a complete body and for one that broke off. The two give different errors. A body that broke off can be asked for again, and one above the limit comes again until you raise the limit. So store this with an incomplete response. |
| `retryAfterMs: number \| null` | How long the server asks you to wait, from the `Retry-After` header, in milliseconds, or `null` when it does not say. |
