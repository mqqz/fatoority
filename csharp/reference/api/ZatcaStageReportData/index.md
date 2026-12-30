[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaStageReportData

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaStageReportData/

Coverage and findings from one validation stage.

Plain data copied from `ZatcaStageReport`, with nothing to dispose.

```csharp
public sealed record ZatcaStageReportData
```

## Properties

| Property | Description |
| --- | --- |
| `ZatcaStage Stage { get; }` | Which stage this is. |
| `ZatcaStageStatus Status { get; }` | Whether the stage ran to completion. |
| `ZatcaRuleSourceData? Provenance { get; }` | Pinned rule source, for the CEN and KSA business-rule stages. |
| `IReadOnlyList<string> EvaluatedAssertions { get; }` | Rules whose selected contexts were all evaluated. |
| `IReadOnlyList<ZatcaFindingData> Findings { get; }` | The problems found. |
