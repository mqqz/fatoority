[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceNoteData

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceNoteData/

A note on an invoice.

Plain data copied from `InvoiceNote`, with nothing to dispose.

```csharp
public sealed record InvoiceNoteData
```

## Properties

| Property | Description |
| --- | --- |
| `string? LanguageId { get; }` | The language code as stated, or `null` when there is none. |
| `string Language { get; }` | The language code, `en` when the invoice states none. |
| `string Text { get; }` | The text. |
