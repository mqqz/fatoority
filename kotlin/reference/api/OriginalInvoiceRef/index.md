[All types](https://docs.fatoority.com/kotlin/reference/api/)

# OriginalInvoiceRef

Source: https://docs.fatoority.com/kotlin/reference/api/OriginalInvoiceRef/

A reference to an earlier invoice, for credit notes, debit notes and prepayments.

```kotlin
class OriginalInvoiceRef : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(
    id: String,
    uuid: String? = null,
    date: String? = null,
    time: String? = null,
    typeCode: String? = null
): OriginalInvoiceRef
```

## Properties

| Property |
| --- |
| `issueTime: String?` |
| `documentTypeCode: String?` |
| `id: String` |
| `uuid: String?` |
| `issueDate: String?` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
