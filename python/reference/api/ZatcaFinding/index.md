[All types](https://docs.fatoority.com/python/reference/api/)

# ZatcaFinding

Source: https://docs.fatoority.com/python/reference/api/ZatcaFinding/

One rule finding.

## Constructor

### `ZatcaFinding`

```python
ZatcaFinding(
    severity: Severity,
    layer: ValidationLayer,
    code: str,
    message: str,
    location: Optional[ValidationLocation] = None,
    assertion_site: Optional[str] = None
)
```

## Properties

| Property | Description |
| --- | --- |
| `severity: Severity` |  |
| `layer: ValidationLayer` |  |
| `code: str` | Library-owned rule identifier, independent of message wording. |
| `message: str` | Human-readable text; the wording is not a stable API. |
| `location: Optional[ValidationLocation]` | `null` when the source cannot locate the finding. |
| `assertion_site: Optional[str]` | Rule assertion that produced the finding, for business-rule findings. |
