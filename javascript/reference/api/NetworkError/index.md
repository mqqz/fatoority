[All types](https://docs.fatoority.com/javascript/reference/api/)

# NetworkError

Source: https://docs.fatoority.com/javascript/reference/api/NetworkError/

Code 7: the HTTP request or response transport failed. When `fetch` or the response-body read fails, `cause` is the host error and `details` follows the library schema (`network`, or `api_response_read` with `http_status`).

```ts
class NetworkError extends FatooraError
```

## Properties

| Property |
| --- |
| `code: 7` |
| `kind: 'Network'` |
