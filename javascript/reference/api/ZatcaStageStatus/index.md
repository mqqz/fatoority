[All types](https://docs.fatoority.com/javascript/reference/api/)

# ZatcaStageStatus

Source: https://docs.fatoority.com/javascript/reference/api/ZatcaStageStatus/

Whether a stage ran and produced a complete result.

`Unknown` marks a status this binding version does not recognize.

## Values

| Value | Meaning |
| --- | --- |
| `ZatcaStageStatus.Unknown` |  |
| `ZatcaStageStatus.NotRun` | The stage did not start, typically because an earlier stage failed. |
| `ZatcaStageStatus.Completed` | All checks finished; findings can still contain validation errors. |
| `ZatcaStageStatus.NotApplicable` | The profile does not require this stage for the document. |
| `ZatcaStageStatus.ContextRequired` | Required caller context was unavailable. |
| `ZatcaStageStatus.EvaluationFailed` | Execution stopped before the stage completed; findings may be partial. |

## Properties

| Property |
| --- |
| `value: ZatcaStageStatusValue` |

## Types

### `ZatcaStageStatusValue`

```ts
type ZatcaStageStatusValue = 'Unknown' | 'NotRun' | 'Completed' | 'NotApplicable' | 'ContextRequired' | 'EvaluationFailed'
```

Variant names of `ZatcaStageStatus`, as returned by its `value`.
