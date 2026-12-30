[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaStageReport

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaStageReport/

Result of one validation stage.

```csharp
public class ZatcaStageReport : IDisposable
```

## Properties

| Property | Description |
| --- | --- |
| `ZatcaStage Stage { get; }` |  |
| `ZatcaStageStatus Status { get; }` |  |
| `IReadOnlyList<string> EvaluatedAssertions { get; }` | Rules whose selected contexts were all evaluated. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint EvaluatedAssertionsLen { get; }` | Deprecated: use `EvaluatedAssertions`. |
| `IReadOnlyList<ZatcaFindingData> Findings { get; }` | The problems found. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint FindingsLen { get; }` | Deprecated: use `Findings`. |

## Methods

### `Provenance`

```csharp
ZatcaRuleSource? Provenance()
```

Pinned rule source, for the CEN and KSA business-rule stages.

### `EvaluatedAssertion`

```csharp
string EvaluatedAssertion(nuint index)
```

Deprecated: use `EvaluatedAssertions`.

### `Finding`

```csharp
ZatcaFinding Finding(nuint index)
```

Deprecated: use `Findings`.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
