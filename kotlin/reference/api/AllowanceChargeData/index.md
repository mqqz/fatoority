[All types](https://docs.fatoority.com/kotlin/reference/api/)

# AllowanceChargeData

Source: https://docs.fatoority.com/kotlin/reference/api/AllowanceChargeData/

A document-level discount or charge with its own VAT treatment.

Plain data copied from `AllowanceCharge`, with nothing to close.

## Properties

| Property | Description |
| --- | --- |
| `hasVatRate: Boolean` | Whether the XML states the VAT rate. |
| `baseAmount: BigDecimal?` | The amount the percentage applies to, or null for a fixed amount. |
| `percentage: BigDecimal?` | The percentage, or null for a fixed amount. |
| `kind: AdjustmentKind` | Whether this is a discount or a charge. |
| `amount: BigDecimal` | The amount, excluding VAT. |
| `rate: BigDecimal` | The VAT rate in percent. |
| `category: VatCategory` | The VAT category. |
| `taxCategoryCount: Int = native.taxCategoryCount.intValueExact()` | How many identical tax categories the XML repeats, normally 1. |
| `reason: String?` | The reason as text. |
| `reasonCode: String?` | The reason code, such as `95` for a discount. |
| `exemption: TaxExemptionData = native.exemption()` | Why VAT does not apply. Empty for a standard-rated entry. |
