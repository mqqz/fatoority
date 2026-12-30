[All types](https://docs.fatoority.com/kotlin/reference/api/)

# AllowanceCharge

Source: https://docs.fatoority.com/kotlin/reference/api/AllowanceCharge/

A document-level discount or surcharge with its VAT category and rate.

```kotlin
class AllowanceCharge : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(
    kind: AdjustmentKind,
    amount: BigDecimal,
    reason: String?,
    reasonCode: String?,
    category: VatCategory,
    rate: BigDecimal,
    exemption: TaxExemption
): AllowanceCharge
```

### `create`

```kotlin
fun create(
    kind: AdjustmentKind,
    amount: BigDecimal,
    reason: String?,
    reasonCode: String?,
    category: VatCategory,
    rate: BigDecimal,
    exemption: TaxExemptionData
): AllowanceCharge
```

Like the other `create`, for a copy of `TaxExemption`, such as an item of a list.

## Properties

| Property |
| --- |
| `hasVatRate: Boolean` |
| `baseAmount: BigDecimal?` |
| `percentage: BigDecimal?` |
| `kind: AdjustmentKind` |
| `amount: BigDecimal` |
| `rate: BigDecimal` |
| `category: VatCategory` |
| `taxCategoryCount: BigInteger` |
| `reason: String?` |
| `reasonCode: String?` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `omitVatRate`

```kotlin
fun omitVatRate(): AllowanceCharge
```

### `withPercentage`

```kotlin
fun withPercentage(base: BigDecimal, percent: BigDecimal): AllowanceCharge
```

Retain this adjustment's metadata and check its percentage calculation.

### `withTaxCategoryCount`

```kotlin
fun withTaxCategoryCount(count: BigInteger): AllowanceCharge
```

Return an independent adjustment with the given number of identical tax classifications.

### `exemption`

```kotlin
fun exemption(): TaxExemption
```
