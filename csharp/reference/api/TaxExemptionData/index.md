[All types](https://docs.fatoority.com/csharp/reference/api/)

# TaxExemptionData

Source: https://docs.fatoority.com/csharp/reference/api/TaxExemptionData/

Why VAT does not apply to an amount.

Plain data copied from `TaxExemption`, with nothing to dispose.

```csharp
public sealed record TaxExemptionData
```

## Properties

| Property | Description |
| --- | --- |
| `string? ReasonCode { get; }` | The reason code, such as `VATEX-SA-29`. |
| `string? Reason { get; }` | The reason as text. |
