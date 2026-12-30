[All types](https://docs.fatoority.com/kotlin/reference/api/)

# InvoiceTotals

Source: https://docs.fatoority.com/kotlin/reference/api/InvoiceTotals/

The document totals.

```kotlin
class InvoiceTotals : AutoCloseable
```

## Properties

| Property |
| --- |
| `vatBreakdown: List<VatBreakdownData>` The VAT for each category and rate. The items are copies: they stay valid after `close`, and have nothing to close. |
| `vatBreakdownLen: BigInteger` Deprecated: use `vatBreakdown`. |
| `taxInclusive: BigDecimal` |
| `taxAmount: BigDecimal` |
| `lineExtension: BigDecimal` |
| `allowanceTotal: BigDecimal` |
| `chargeTotal: BigDecimal` |
| `taxableAmount: BigDecimal` |
| `prepaidAmount: BigDecimal` |
| `payableRoundingAmount: BigDecimal` |
| `payableAmount: BigDecimal` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `vatBreakdown`

```kotlin
fun vatBreakdown(index: BigInteger): VatBreakdown
```

Deprecated: use `vatBreakdown`.
