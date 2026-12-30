[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ValidationMessage

Source: https://docs.fatoority.com/kotlin/reference/api/ValidationMessage/

One message in a ZATCA response.

```kotlin
class ValidationMessage : AutoCloseable
```

## Properties

| Property | Description |
| --- | --- |
| `messageType: MessageType?` | The parsed message `type`, or null when the message has none. |
| `messageTypeRaw: String?` | The message `type` exactly as ZATCA sent it, or null when absent. |
| `code: String?` |  |
| `category: String?` |  |
| `message: String?` |  |
| `status: ValidationStatus?` | The parsed message `status`, or null when the message has none. |
| `statusRaw: String?` | The message `status` exactly as ZATCA sent it, or null when absent. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
