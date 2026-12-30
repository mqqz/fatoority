[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaValidationReport

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaValidationReport/

Result of the local ZATCA checks.

```csharp
public class ZatcaValidationReport : IDisposable
```

## Properties

| Property | Description |
| --- | --- |
| `uint SchemaVersion { get; }` | Version of the report's serialized format. |
| `string Profile { get; }` | Identifier of the validation profile (the ZATCA SDK release it mirrors). |
| `string EvaluatedAt { get; }` | RFC 3339 instant used for time-dependent rules. |
| `bool IsComplete { get; }` | Whether every required stage finished exactly once. |
| `bool HasErrors { get; }` | Whether any stage, including an incomplete stage, reported an error. |
| `bool IsValid { get; }` | Whether validation is complete and contains no error findings. |
| `IReadOnlyList<ZatcaStageReportData> Stages { get; }` | The report of each stage, in order. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint StagesLen { get; }` | Deprecated: use `Stages`. |

## Methods

### `Stage`

```csharp
ZatcaStageReport Stage(nuint index)
```

Deprecated: use `Stages`.

### `ToJson`

```csharp
string ToJson()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
