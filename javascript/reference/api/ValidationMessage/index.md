[All types](https://docs.fatoority.com/javascript/reference/api/)

# ValidationMessage

Source: https://docs.fatoority.com/javascript/reference/api/ValidationMessage/

One message in a ZATCA response.

## Properties

| Property | Description |
| --- | --- |
| `messageType: MessageType \| null` | The parsed message `type`, or null when the message has none. |
| `messageTypeRaw: string \| null` | The message `type` exactly as ZATCA sent it, or null when absent. |
| `code: string \| null` |  |
| `category: string \| null` |  |
| `message: string \| null` |  |
| `status: ValidationStatus \| null` | The parsed message `status`, or null when the message has none. |
| `statusRaw: string \| null` | The message `status` exactly as ZATCA sent it, or null when absent. |
