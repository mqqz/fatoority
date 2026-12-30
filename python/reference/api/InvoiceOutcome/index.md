[All types](https://docs.fatoority.com/python/reference/api/)

# InvoiceOutcome

Source: https://docs.fatoority.com/python/reference/api/InvoiceOutcome/

Outcome of the invoked operation; compliance acceptance only means the check passed.

`DUPLICATE` means ZATCA already accepted an invoice with the same hash (HTTP 208 from clearance, HTTP 409 from reporting a simplified invoice). Treat it as accepted and stop resending.

```python
class InvoiceOutcome(IntEnum)
```

## Values

| Value |
| --- |
| `UNKNOWN = 0` |
| `ACCEPTED = 1` |
| `REJECTED = 2` |
| `DUPLICATE = 3` |
