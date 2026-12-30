[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ZatcaStageReportData

Source: https://docs.fatoority.com/kotlin/reference/api/ZatcaStageReportData/

Coverage and findings from one validation stage.

Plain data copied from `ZatcaStageReport`, with nothing to close.

## Properties

| Property | Description |
| --- | --- |
| `stage: ZatcaStage` | Which stage this is. |
| `status: ZatcaStageStatus` | Whether the stage ran to completion. |
| `provenance: ZatcaRuleSourceData? = native.provenance()` | Pinned rule source, for the CEN and KSA business-rule stages. |
| `evaluatedAssertions: List<String>` | Rules whose selected contexts were all evaluated. |
| `findings: List<ZatcaFindingData>` | The problems found. |
