[All types](https://docs.fatoority.com/csharp/reference/api/)

# ValidationResults

Source: https://docs.fatoority.com/csharp/reference/api/ValidationResults/

The messages in a ZATCA response.

```csharp
public class ValidationResults : IDisposable
```

## Properties

| Property | Description |
| --- | --- |
| `ValidationStatus? Status { get; }` | The parsed overall status, or null when the response has none. |
| `string? StatusRaw { get; }` | The overall status exactly as ZATCA sent it, or null when absent. |
| `IReadOnlyList<ValidationMessageData> Infos { get; }` | Information that needs no action. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint InfoLen { get; }` | Deprecated: use `Infos`. |
| `IReadOnlyList<ValidationMessageData> Warnings { get; }` | Problems that did not make ZATCA reject the invoice. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint WarningLen { get; }` | Deprecated: use `Warnings`. |
| `IReadOnlyList<ValidationMessageData> Errors { get; }` | Problems that made ZATCA reject the invoice. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint ErrorLen { get; }` | Deprecated: use `Errors`. |

## Methods

### `InfoMessage`

```csharp
ValidationMessage InfoMessage(nuint index)
```

Deprecated: use `Infos`.

### `WarningMessage`

```csharp
ValidationMessage WarningMessage(nuint index)
```

Deprecated: use `Warnings`.

### `ErrorMessage`

```csharp
ValidationMessage ErrorMessage(nuint index)
```

Deprecated: use `Errors`.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
