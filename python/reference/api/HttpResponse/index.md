[All types](https://docs.fatoority.com/python/reference/api/)

# HttpResponse

Source: https://docs.fatoority.com/python/reference/api/HttpResponse/

An HTTP response before it is decoded: as it arrived from `ZatcaClient.send`, or your own.

Store its `status` and `body`, with the `operation` or `env` of the request, to decode it again later. If it is not complete, store `is_complete` and `exceeded_limit` too. The body can have an invoice, or the token and secret of new credentials, so protect it and keep it out of your logs.

## Constructor

### `HttpResponse`

```python
HttpResponse(
    status: int,
    headers: Union[_HasItems, Iterable[tuple[str, str]]],
    body: bytes,
    *,
    is_complete: bool=True,
    exceeded_limit: Optional[int]=None
)
```

A response that you received with your own HTTP client or stored, or for a test.

Pass it to any `decode_response`, or to `decode_renewal_response`. With its headers, an error has `retry_after`. `headers` has `items()`, like the `headers` of most HTTP libraries, or is pairs of a name and a value.

Pass `is_complete=False` if part of the body is missing, because the connection broke, for example. Pass `exceeded_limit`, in bytes, if the body was not read to the end because it is larger: the `exceeded_limit` of a response that you stored. The response is not complete then.

## Properties

| Property | Description |
| --- | --- |
| `status: int` | The HTTP status. |
| `headers: list[tuple[str, str]]` | Every header as a name and value, in the order received. Names are in lower case. |
| `body: bytes` | The exact bytes of the body, or those that arrived if it is not complete. |
| `is_complete: bool` | Whether the whole body was read. It is not if the connection broke, the request timed out or the body is larger than the limit. If you store an incomplete response, store this and `exceeded_limit` too. |
| `exceeded_limit: Optional[int]` | The limit in bytes, if the body was not read to the end because it is larger. `None` for a complete body and for one that broke off. The two give different errors: a body that broke off can be asked for again, and one above the limit comes again until you raise the limit. So store this with an incomplete response. |
| `retry_after: Optional[timedelta]` | How long the server asks you to wait, from the `Retry-After` header, or `None` when it does not say. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `header`

```python
header(name: str) -> Optional[str]
```

The first header with this name, in any case, or `None`.
