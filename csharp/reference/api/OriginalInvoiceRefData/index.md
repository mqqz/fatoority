[All types](https://docs.fatoority.com/csharp/reference/api/)

# OriginalInvoiceRefData

Source: https://docs.fatoority.com/csharp/reference/api/OriginalInvoiceRefData/

A reference to an earlier document.

Plain data copied from `OriginalInvoiceRef`, with nothing to dispose.

```csharp
public sealed record OriginalInvoiceRefData
```

## Properties

| Property | Description |
| --- | --- |
| `string? IssueTime { get; }` | The issue time of day. |
| `string? DocumentTypeCode { get; }` | The UNCL1001 type code, such as `386` for a prepayment invoice. |
| `string Id { get; }` | The document number. |
| `string? Uuid { get; }` | The document UUID. |
| `string? IssueDate { get; }` | The issue date, as `YYYY-MM-DD`. |
