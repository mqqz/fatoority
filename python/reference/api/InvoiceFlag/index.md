[All types](https://docs.fatoority.com/python/reference/api/)

# InvoiceFlag

Source: https://docs.fatoority.com/python/reference/api/InvoiceFlag/

Optional invoice flags, such as export or self-billed.

```python
class InvoiceFlag(IntFlag)
```

## Values

| Value |
| --- |
| `THIRD_PARTY = 1` |
| `NOMINAL = 2` |
| `EXPORT = 4` |
| `SUMMARY = 8` |
| `SELF_BILLED = 16` |
