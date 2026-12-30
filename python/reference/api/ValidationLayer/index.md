[All types](https://docs.fatoority.com/python/reference/api/)

# ValidationLayer

Source: https://docs.fatoority.com/python/reference/api/ValidationLayer/

Which kind of check produced a finding.

```python
class ValidationLayer(str, Enum)
```

## Values

| Value |
| --- |
| `UNKNOWN = 'unknown'` |
| `FIELD_CHECKS = 'field_checks'` |
| `XSD = 'xsd'` |
| `BUSINESS_RULES = 'business_rules'` |
| `SIGNATURE = 'signature'` |
| `QR = 'qr'` |
| `PREVIOUS_INVOICE_HASH = 'previous_invoice_hash'` |
| `INVOICE_COUNTER = 'invoice_counter'` |
| `CERTIFICATE = 'certificate'` |
