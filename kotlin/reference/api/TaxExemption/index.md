[All types](https://docs.fatoority.com/kotlin/reference/api/)

# TaxExemption

Source: https://docs.fatoority.com/kotlin/reference/api/TaxExemption/

Why a line or VAT group is exempt or zero-rated.

```kotlin
class TaxExemption : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(code: String? = null, reason: String? = null): TaxExemption
```

## Properties

| Property |
| --- |
| `reasonCode: String?` |
| `reason: String?` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
