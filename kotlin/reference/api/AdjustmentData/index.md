[All types](https://docs.fatoority.com/kotlin/reference/api/)

# AdjustmentData

Source: https://docs.fatoority.com/kotlin/reference/api/AdjustmentData/

A discount or charge: a fixed amount, or a percentage of a base amount.

Plain data copied from `Adjustment`, with nothing to close.

## Properties

| Property | Description |
| --- | --- |
| `value: BigDecimal` | The adjustment amount, rounded to two decimals when it is a percentage. |
| `baseAmount: BigDecimal?` | The amount the percentage applies to, or null for a fixed amount. |
| `percentage: BigDecimal?` | The percentage, or null for a fixed amount. |
| `reason: String?` | The reason as text, such as `Loyalty discount`. |
| `reasonCode: String?` | The reason code, such as `95` for a discount. |
