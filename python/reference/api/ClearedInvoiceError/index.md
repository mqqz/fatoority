[All types](https://docs.fatoority.com/python/reference/api/)

# ClearedInvoiceError

Source: https://docs.fatoority.com/python/reference/api/ClearedInvoiceError/

The cleared invoice in a response is unreadable or not the submitted one, or its signature could not be verified (code 3).

It does not mean that ZATCA rejected the invoice, so do not issue the invoice again. `ClearedInvoice.verify_signature` sends nothing, so its error has no `http_status`.

```python
class ClearedInvoiceError(ParseError)
```

## Properties

| Property | Description |
| --- | --- |
| `reason: str` | What is wrong, such as `"invalid_xml"` or `"invoice_hash_mismatch"`. New reasons can appear. |
| `field: str \| None` | The field that differs, such as `"seller"`, if `reason` is `"field_mismatch"`. |
