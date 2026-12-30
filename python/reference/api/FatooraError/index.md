[All types](https://docs.fatoority.com/python/reference/api/)

# FatooraError

Source: https://docs.fatoority.com/python/reference/api/FatooraError/

Base class of every error the fatoora bindings raise for a library failure.

`code` is the numeric error code, `kind` its `ErrorKind` (or `None` for a code this version does not recognize) and `details` the structured details as a `dict`. A subclass constructed directly takes its own code.

```python
class FatooraError(RuntimeError)
```

## Constructor

### `FatooraError`

```python
FatooraError(
    message: str,
    *,
    code: int | None=None,
    details: dict[str, Any] | None=None
)
```

## Create

### `from_code`

```python
from_code(
    code: int | None,
    message: str,
    details: dict[str, Any] | None=None
) -> FatooraError
```

Create the subclass that matches `code`; `FatooraError` for an unknown code.

## Properties

| Property | Description |
| --- | --- |
| `message: str` | The human-readable message; do not parse it. |
| `http_status: int \| None` | The HTTP status of the response, or `None` when none arrived. |
| `is_transient: bool` | Whether the same request may succeed later without a change: a failed or broken connection, a timeout, HTTP 429 or HTTP 5xx. It does not say what happened to this request. Unless `is_unsent` is true, ZATCA may already have accepted the invoice, so send the same signed XML again. A copy that you sign again has the same hash, but it is not the document that ZATCA may have. It is false for a request with an OTP that left, for first credentials or a renewal, also after HTTP 429 or 5xx. ZATCA takes an OTP once, so get a new one before you ask again. |
| `is_unsent: bool` | Whether the request certainly never left: it could not be prepared, or no connection was made. An error that is not from a request, such as one from loading an invoice, is `False`. `False` does not mean that ZATCA received it. If `http_status` is `None` too, nobody knows. |
| `should_resend_to_confirm: bool` | Whether ZATCA may have the invoice of this request, and sending the same signed XML again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was successful but broke off, is too large, cannot be read, or does not clearly say what ZATCA decided. If it is too large, raise `max_response_bytes` first. `False` does not mean that the outcome is known, or that there is nothing to send. A request that is `is_unsent` has nothing to confirm: send it later if it `is_transient`. A standard invoice that was reported with HTTP 409 may be reported already, but sending it again does not settle that. Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate for 24 hours. The library never sends anything again on its own. |
| `outcome: InvoiceOutcome \| None` | What ZATCA decided about the invoice, if this error is an answer of ZATCA that could be read: the same value as `ValidationResponse.outcome`. A rejection with HTTP 400 is an error with the outcome `REJECTED`, and one with HTTP 200 is a response with that outcome, so ask both in the same way. `UNKNOWN` means that ZATCA answered and did not clearly say what it decided. `None` means that there is no answer to read: nothing arrived, it broke off, or it had another error status than 400, whatever its body says. See `should_resend_to_confirm` and `is_transient` then. |
| `retry_after: timedelta \| None` | How long the server asked to wait, from the `Retry-After` header, or `None`. |
