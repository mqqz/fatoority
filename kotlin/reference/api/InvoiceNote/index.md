[All types](https://docs.fatoority.com/kotlin/reference/api/)

# InvoiceNote

Source: https://docs.fatoority.com/kotlin/reference/api/InvoiceNote/

A note and its language.

```kotlin
class InvoiceNote : AutoCloseable
```

## Properties

| Property |
| --- |
| `languageId: String?` |
| `language: String` |
| `text: String` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
