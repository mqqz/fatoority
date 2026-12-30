[All types](https://docs.fatoority.com/csharp/reference/api/)

# VatBreakdownData

Source: https://docs.fatoority.com/csharp/reference/api/VatBreakdownData/

The VAT for one category and rate.

Plain data copied from `VatBreakdown`, with nothing to dispose.

```csharp
public sealed record VatBreakdownData
```

## Properties

| Property | Description |
| --- | --- |
| `bool HasVatRate { get; }` | Whether the XML states the VAT rate. |
| `VatCategory Category { get; }` | The VAT category. |
| `decimal Rate { get; }` | The VAT rate in percent. |
| `decimal TaxableAmount { get; }` | The amount that VAT applies to. |
| `decimal TaxAmount { get; }` | The VAT amount. |
| `TaxExemptionData Exemption { get; }` | Why VAT does not apply. Empty for a standard-rated amount. |
