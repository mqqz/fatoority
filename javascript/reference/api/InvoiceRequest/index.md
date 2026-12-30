[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceRequest

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceRequest/

Owned request and decoding context; contains credentials.

## Properties

| Property |
| --- |
| `method: string` |
| `url: string` |
| `headersJson: string` |
| `operation: InvoiceOperation` The operation of this request. Store it with the response to decode that later with `ValidationResponse`. |

## Methods

### `body`

```ts
body(): Bytes
```

### `decode`

```ts
decode(status: number, body: Uint8Array | readonly number[]): ValidationResponse
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `decodeResponse`

```ts
decodeResponse(response: HttpResponse): ValidationResponse
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.
