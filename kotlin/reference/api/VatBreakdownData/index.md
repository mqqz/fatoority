[All types](https://docs.fatoority.com/kotlin/reference/api/)

# VatBreakdownData

Source: https://docs.fatoority.com/kotlin/reference/api/VatBreakdownData/

The VAT for one category and rate.

Plain data copied from `VatBreakdown`, with nothing to close.

## Properties

| Property | Description |
| --- | --- |
| `hasVatRate: Boolean` | Whether the XML states the VAT rate. |
| `category: VatCategory` | The VAT category. |
| `rate: BigDecimal` | The VAT rate in percent. |
| `taxableAmount: BigDecimal` | The amount that VAT applies to. |
| `taxAmount: BigDecimal` | The VAT amount. |
| `exemption: TaxExemptionData = native.exemption()` | Why VAT does not apply. Empty for a standard-rated amount. |
