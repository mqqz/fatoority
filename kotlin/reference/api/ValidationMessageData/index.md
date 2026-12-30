[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ValidationMessageData

Source: https://docs.fatoority.com/kotlin/reference/api/ValidationMessageData/

One message from ZATCA's checks.

Plain data copied from `ValidationMessage`, with nothing to close.

## Properties

| Property | Description |
| --- | --- |
| `messageType: MessageType?` | The parsed message `type`, or null when the message has none. |
| `messageTypeRaw: String?` | The message `type` exactly as ZATCA sent it, or null when absent. |
| `code: String?` | The rule or error code, such as `BR-KSA-98`. |
| `category: String?` | The check that produced the message. |
| `message: String?` | The text. |
| `status: ValidationStatus?` | The parsed message `status`, or null when the message has none. |
| `statusRaw: String?` | The message `status` exactly as ZATCA sent it, or null when absent. |
