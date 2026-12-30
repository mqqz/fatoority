[All types](https://docs.fatoority.com/python/reference/api/)

# IssuanceReport

Source: https://docs.fatoority.com/python/reference/api/IssuanceReport/

Everything one run of `SignedInvoice.validate_for_issuance` established.

This is the record to store, whether the invoice passed or not. `outcome` is the verdict on the whole run. `profile_report` is the report of the ZATCA profile alone, as from `validate_zatca`: it can be valid in a rejected run, when only the counter or the certificate is wrong. Those checks are not part of the profile, and their findings are in `additional_findings`.

## Constructor

### `IssuanceReport`

```python
IssuanceReport(
    outcome: IssuanceOutcome,
    profile_report: ZatcaReport,
    additional_findings: tuple[ZatcaFinding, ...] = ()
)
```

## Properties

| Property | Description |
| --- | --- |
| `outcome: IssuanceOutcome` | The verdict on the whole run. |
| `profile_report: ZatcaReport` | The report of the ZATCA profile alone, as from `Xml.validateZatca`. It is not the verdict: it can be valid in a rejected run, when only the counter or the certificate is wrong. |
| `additional_findings: tuple[ZatcaFinding, ...]` | Findings of the checks that the profile does not have, about the counter and the certificate. |
| `findings: tuple[ZatcaFinding, ...]` | Every finding: those of the profile report, then the additional ones. |
| `errors: tuple[ZatcaFinding, ...]` |  |
| `warnings: tuple[ZatcaFinding, ...]` |  |

## Methods

### `to_json`

```python
to_json() -> str
```

The report as JSON (the cross-language report schema).

### `to_dict`

```python
to_dict() -> dict[str, Any]
```

The report as plain JSON-compatible data.
