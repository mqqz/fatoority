[All types](https://docs.fatoority.com/javascript/reference/api/)

# TransportOptions

Source: https://docs.fatoority.com/javascript/reference/api/TransportOptions/

Options for sending a request.

```ts
interface TransportOptions extends RequestOptions
```

## Properties

| Property | Description |
| --- | --- |
| `fetch?: typeof fetch` |  |
| `timeoutMs?: number` | Limits the whole call, until the response is read, in milliseconds. After it, the call rejects with a transient `NetworkError`, and ZATCA may still have processed the request. The default is 60 000. A `signal` can only end the call sooner. |
| `maxResponseBytes?: number` | The largest response to read, in bytes. A larger one is a `NetworkError`. The default is 16 MiB. |
