[All types](https://docs.fatoority.com/javascript/reference/api/)

# ZatcaStageReport

Source: https://docs.fatoority.com/javascript/reference/api/ZatcaStageReport/

Coverage and findings from one validation stage.

## Properties

| Property |
| --- |
| `stage: ZatcaStageValue` |
| `status: ZatcaStageStatusValue` |
| `provenance: ZatcaRuleSource \| null` Pinned rule source, for the CEN and KSA business-rule stages. |
| `evaluatedAssertions: readonly string[]` Assertion sites whose selected contexts were all evaluated. |
| `findings: readonly ZatcaFinding[]` |
