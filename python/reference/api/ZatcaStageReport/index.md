[All types](https://docs.fatoority.com/python/reference/api/)

# ZatcaStageReport

Source: https://docs.fatoority.com/python/reference/api/ZatcaStageReport/

Result of one validation stage.

## Constructor

### `ZatcaStageReport`

```python
ZatcaStageReport(
    stage: ZatcaStage,
    status: ZatcaStageStatus,
    findings: tuple[ZatcaFinding, ...] = (),
    evaluated_assertions: tuple[str, ...] = (),
    provenance: Optional[ZatcaRuleSource] = None
)
```

## Properties

| Property |
| --- |
| `stage: ZatcaStage` |
| `status: ZatcaStageStatus` |
| `findings: tuple[ZatcaFinding, ...]` |
| `evaluated_assertions: tuple[str, ...]` Assertion sites whose selected contexts were all evaluated. |
| `provenance: Optional[ZatcaRuleSource]` Pinned rule source, for the CEN and KSA business-rule stages. |
