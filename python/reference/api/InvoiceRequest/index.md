[All types](https://docs.fatoority.com/python/reference/api/)

# InvoiceRequest

Source: https://docs.fatoority.com/python/reference/api/InvoiceRequest/

A prepared reporting, clearance or compliance request. It contains credentials.

## Properties

| Property |
| --- |
| `method: str` |
| `url: str` |
| `headers: list[tuple[str, str]]` The headers to send, as names and values. They contain credentials, so do not log them. |
| `body: bytes` |
| `operation: InvoiceOperation` The operation of this request. Store it with the response to decode that later with `ValidationResponse.decode_response`. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `decode_response`

```python
decode_response(response: HttpResponse) -> ValidationResponse
```

Decode a response from `ZatcaClient.send`, or your own. A body that is not complete raises `NetworkError` if it matters.
