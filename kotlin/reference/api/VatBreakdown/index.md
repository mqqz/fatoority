[All types](https://docs.fatoority.com/kotlin/reference/api/)

# VatBreakdown

Source: https://docs.fatoority.com/kotlin/reference/api/VatBreakdown/

Taxable amount and VAT for one category and rate.

```kotlin
class VatBreakdown : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(
    category: VatCategory,
    rate: BigDecimal,
    taxableAmount: BigDecimal,
    taxAmount: BigDecimal,
    exemption: TaxExemption
): VatBreakdown
```

### `create`

```kotlin
fun create(
    category: VatCategory,
    rate: BigDecimal,
    taxableAmount: BigDecimal,
    taxAmount: BigDecimal,
    exemption: TaxExemptionData
): VatBreakdown
```

Like the other `create`, for a copy of `TaxExemption`, such as an item of a list.

## Properties

| Property |
| --- |
| `hasVatRate: Boolean` |
| `category: VatCategory` |
| `rate: BigDecimal` |
| `taxableAmount: BigDecimal` |
| `taxAmount: BigDecimal` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `omitVatRate`

```kotlin
fun omitVatRate(): VatBreakdown
```

### `exemption`

```kotlin
fun exemption(): TaxExemption
```
