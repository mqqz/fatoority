[All types](https://docs.fatoority.com/python/reference/api/)

# ZatcaReport

Source: https://docs.fatoority.com/python/reference/api/ZatcaReport/

Local ZATCA validation report (`validate_zatca`).

`is_valid` is the verdict: no error findings *and* complete coverage.

## Constructor

### `ZatcaReport`

```python
ZatcaReport(
    is_valid: bool,
    is_complete: bool,
    has_errors: bool,
    stages: tuple[ZatcaStageReport, ...],
    evaluated_at: datetime,
    profile: str,
    schema_version: int
)
```

## Properties

| Property |
| --- |
| `is_valid: bool` |
| `is_complete: bool` |
| `has_errors: bool` |
| `stages: tuple[ZatcaStageReport, ...]` |
| `evaluated_at: datetime` |
| `profile: str` |
| `schema_version: int` |
| `findings: tuple[ZatcaFinding, ...]` Every finding, in stage order. |
| `errors: tuple[ZatcaFinding, ...]` |
| `warnings: tuple[ZatcaFinding, ...]` |

## Methods

### `stage`

```python
stage(stage: ZatcaStage) -> Optional[ZatcaStageReport]
```

The report for one stage, or `None` if it is not in the report.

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
