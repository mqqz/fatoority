[All types](https://docs.fatoority.com/python/reference/api/)

# RenewalRequest

Source: https://docs.fatoority.com/python/reference/api/RenewalRequest/

A prepared renewal. It contains credentials and the OTP.

## Properties

| Property |
| --- |
| `method: str` |
| `url: str` |
| `headers: list[tuple[str, str]]` The headers to send, as names and values. They contain credentials, so do not log them. |
| `body: bytes` |
| `env: Environment` The environment of this request. Store it with the response to decode that later. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `decode_response`

```python
decode_response(response: HttpResponse) -> RenewalOutcome
```

Decode a response from `ZatcaClient.send`, or your own. A body that is not complete raises `NetworkError` if it matters.
