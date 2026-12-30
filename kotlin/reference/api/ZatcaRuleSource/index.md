[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ZatcaRuleSource

Source: https://docs.fatoority.com/kotlin/reference/api/ZatcaRuleSource/

Pinned upstream rule source of a business-rule stage.

```kotlin
class ZatcaRuleSource : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `stylesheet: String` | File name of the upstream rule stylesheet. |
| `sha256: String` | Hex SHA-256 digest of the pinned stylesheet. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
