[All types](https://docs.fatoority.com/kotlin/reference/api/)

# OtherId

Source: https://docs.fatoority.com/kotlin/reference/api/OtherId/

An identifier and its scheme, such as a commercial registration number.

```kotlin
class OtherId : AutoCloseable
```

## Properties

| Property |
| --- |
| `value: String` |
| `scheme: String?` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
