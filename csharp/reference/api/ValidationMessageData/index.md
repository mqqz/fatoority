[All types](https://docs.fatoority.com/csharp/reference/api/)

# ValidationMessageData

Source: https://docs.fatoority.com/csharp/reference/api/ValidationMessageData/

One message from ZATCA's checks.

Plain data copied from `ValidationMessage`, with nothing to dispose.

```csharp
public sealed record ValidationMessageData
```

## Properties

| Property | Description |
| --- | --- |
| `MessageType? MessageType { get; }` | The parsed message `type`, or `null` when the message has none. |
| `string? MessageTypeRaw { get; }` | The message `type` exactly as ZATCA sent it, or `null` when absent. |
| `string? Code { get; }` | The rule or error code, such as `BR-KSA-98`. |
| `string? Category { get; }` | The check that produced the message. |
| `string? Message { get; }` | The text. |
| `ValidationStatus? Status { get; }` | The parsed message `status`, or `null` when the message has none. |
| `string? StatusRaw { get; }` | The message `status` exactly as ZATCA sent it, or `null` when absent. |
