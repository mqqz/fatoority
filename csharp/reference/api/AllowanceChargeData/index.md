[All types](https://docs.fatoority.com/csharp/reference/api/)

# AllowanceChargeData

Source: https://docs.fatoority.com/csharp/reference/api/AllowanceChargeData/

A document-level discount or charge with its own VAT treatment.

Plain data copied from `AllowanceCharge`, with nothing to dispose.

```csharp
public sealed record AllowanceChargeData
```

## Properties

| Property | Description |
| --- | --- |
| `bool HasVatRate { get; }` | Whether the XML states the VAT rate. |
| `decimal? BaseAmount { get; }` | The amount the percentage applies to, or `null` for a fixed amount. |
| `decimal? Percentage { get; }` | The percentage, or `null` for a fixed amount. |
| `AdjustmentKind Kind { get; }` | Whether this is a discount or a charge. |
| `decimal Amount { get; }` | The amount, excluding VAT. |
| `decimal Rate { get; }` | The VAT rate in percent. |
| `VatCategory Category { get; }` | The VAT category. |
| `int TaxCategoryCount { get; }` | How many identical tax categories the XML repeats, normally 1. |
| `string? Reason { get; }` | The reason as text. |
| `string? ReasonCode { get; }` | The reason code, such as `95` for a discount. |
| `TaxExemptionData Exemption { get; }` | Why VAT does not apply. Empty for a standard-rated entry. |
