[All types](https://docs.fatoority.com/csharp/reference/api/)

# ValidationMessage

Source: https://docs.fatoority.com/csharp/reference/api/ValidationMessage/

One message in a ZATCA response.

```csharp
public class ValidationMessage : IDisposable
```

## Properties

| Property | Description |
| --- | --- |
| `MessageType? MessageType { get; }` | The parsed message `type`, or null when the message has none. |
| `string? MessageTypeRaw { get; }` | The message `type` exactly as ZATCA sent it, or null when absent. |
| `string? Code { get; }` |  |
| `string? Category { get; }` |  |
| `string? Message { get; }` |  |
| `ValidationStatus? Status { get; }` | The parsed message `status`, or null when the message has none. |
| `string? StatusRaw { get; }` | The message `status` exactly as ZATCA sent it, or null when absent. |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
