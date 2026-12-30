[All types](https://docs.fatoority.com/kotlin/reference/api/)

# PaymentMeans

Source: https://docs.fatoority.com/kotlin/reference/api/PaymentMeans/

A payment method code with optional instructions and account.

```kotlin
class PaymentMeans : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(code: String, instruction: String? = null): PaymentMeans
```

## Properties

| Property |
| --- |
| `instructionNotes: List<String>` Notes, such as the reason for a credit note. The items are copies: they stay valid after `close`, and have nothing to close. |
| `instructionNotesLen: BigInteger` Deprecated: use `instructionNotes`. |
| `code: String` |
| `instructionNote: String?` |
| `hasAccount: Boolean` |
| `accountIdentifier: String?` |
| `paymentTerms: String?` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `withInstructionNote`

```kotlin
fun withInstructionNote(value: String): PaymentMeans
```

### `instructionNoteAt`

```kotlin
fun instructionNoteAt(index: BigInteger): String
```

Deprecated: use `instructionNotes`.

### `withAccount`

```kotlin
fun withAccount(id: String? = null, terms: String? = null): PaymentMeans
```
