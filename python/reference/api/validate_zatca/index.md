[All types](https://docs.fatoority.com/python/reference/api/)

# validate_zatca

Source: https://docs.fatoority.com/python/reference/api/validate_zatca/

Run the full local ZATCA validation profile and return a `ZatcaReport`.

The report covers rejection and incomplete coverage too: check `is_valid`. Missing predecessor context (`previous_invoice_hash`) makes `is_complete` false. `evaluated_at` takes an aware `datetime` or RFC 3339 text, in any time zone; the default is now. Execution failures raise `FatooraError` with the partial report (as a `dict`) in `error.details['report']`. Local integrity does not establish certificate issuer trust or remote acceptance.

```python
validate_zatca(xml: str, *, previous_invoice_hash: Optional[str]=None, evaluated_at: Optional[datetime | str]=None) -> ZatcaReport
```
