[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceNote

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceNote/

A note and its language.

```csharp
public class InvoiceNote : IDisposable
```

## Properties

| Property |
| --- |
| `string? LanguageId { get; }` |
| `string Language { get; }` |
| `string Text { get; }` |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
