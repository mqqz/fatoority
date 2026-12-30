[All types](https://docs.fatoority.com/csharp/reference/api/)

# AdjustmentData

Source: https://docs.fatoority.com/csharp/reference/api/AdjustmentData/

A discount or charge: a fixed amount, or a percentage of a base amount.

Plain data copied from `Adjustment`, with nothing to dispose.

```csharp
public sealed record AdjustmentData
```

## Properties

| Property | Description |
| --- | --- |
| `decimal Value { get; }` | The adjustment amount, rounded to two decimals when it is a percentage. |
| `decimal? BaseAmount { get; }` | The amount the percentage applies to, or `null` for a fixed amount. |
| `decimal? Percentage { get; }` | The percentage, or `null` for a fixed amount. |
| `string? Reason { get; }` | The reason as text, such as `Loyalty discount`. |
| `string? ReasonCode { get; }` | The reason code, such as `95` for a discount. |
