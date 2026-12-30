[All types](https://docs.fatoority.com/python/reference/api/)

# IssuanceValidationError

Source: https://docs.fatoority.com/python/reference/api/IssuanceValidationError/

A signed invoice did not pass `SignedInvoice.validate_for_issuance` (code 2).

`findings` has every finding, errors and warnings: those of the profile report, then those of the checks that it does not cover. `report` is the report of the whole run, with the outcome `IssuanceOutcome.REJECTED`. Store that one: its `profile_report` alone can be valid, if only the counter or the certificate is wrong.

```python
class IssuanceValidationError(ValidationError)
```

## Constructor

### `IssuanceValidationError`

```python
IssuanceValidationError(
    message: str,
    *,
    findings: tuple[ZatcaFinding, ...],
    report: IssuanceReport,
    code: int | None=None,
    details: dict[str, Any] | None=None
)
```
