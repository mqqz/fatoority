[All types](https://docs.fatoority.com/kotlin/reference/api/)

# Adjustment

Source: https://docs.fatoority.com/kotlin/reference/api/Adjustment/

A discount or surcharge, as an amount or a percentage of a base.

```kotlin
class Adjustment : AutoCloseable
```

## Create

### `amount`

```kotlin
fun amount(value: BigDecimal): Adjustment
```

### `percentOf`

```kotlin
fun percentOf(base: BigDecimal, percent: BigDecimal): Adjustment
```

Create an adjustment of `percent` percent of `base`.

## Properties

| Property |
| --- |
| `value: BigDecimal` |
| `baseAmount: BigDecimal?` |
| `percentage: BigDecimal?` |
| `reason: String?` |
| `reasonCode: String?` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `suppliedAmount`

```kotlin
fun suppliedAmount(value: BigDecimal): Adjustment
```

Return a copy with an explicit amount, checked against the percentage calculation.

### `withReason`

```kotlin
fun withReason(reason: String? = null, code: String? = null): Adjustment
```
