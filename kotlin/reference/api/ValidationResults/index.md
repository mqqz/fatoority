[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ValidationResults

Source: https://docs.fatoority.com/kotlin/reference/api/ValidationResults/

The messages in a ZATCA response.

```kotlin
class ValidationResults : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `status: ValidationStatus?` | The parsed overall status, or null when the response has none. |
| `statusRaw: String?` | The overall status exactly as ZATCA sent it, or null when absent. |
| `infos: List<ValidationMessageData>` | Information that needs no action. The items are copies: they stay valid after `close`, and have nothing to close. |
| `infoLen: BigInteger` | Deprecated: use `infos`. |
| `warnings: List<ValidationMessageData>` | Problems that did not make ZATCA reject the invoice. The items are copies: they stay valid after `close`, and have nothing to close. |
| `warningLen: BigInteger` | Deprecated: use `warnings`. |
| `errors: List<ValidationMessageData>` | Problems that made ZATCA reject the invoice. The items are copies: they stay valid after `close`, and have nothing to close. |
| `errorLen: BigInteger` | Deprecated: use `errors`. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `infoMessage`

```kotlin
fun infoMessage(index: BigInteger): ValidationMessage
```

Deprecated: use `infos`.

### `warningMessage`

```kotlin
fun warningMessage(index: BigInteger): ValidationMessage
```

Deprecated: use `warnings`.

### `errorMessage`

```kotlin
fun errorMessage(index: BigInteger): ValidationMessage
```

Deprecated: use `errors`.
