[All types](https://docs.fatoority.com/csharp/reference/api/)

# OriginalInvoiceRef

Source: https://docs.fatoority.com/csharp/reference/api/OriginalInvoiceRef/

A reference to an earlier invoice, for credit notes, debit notes and prepayments.

```csharp
public class OriginalInvoiceRef : IDisposable
```

## Create

### `Create`

```csharp
static OriginalInvoiceRef Create(
    string id,
    string? uuid = null,
    string? date = null,
    string? time = null,
    string? typeCode = null
)
```

## Properties

| Property |
| --- |
| `string? IssueTime { get; }` |
| `string? DocumentTypeCode { get; }` |
| `string Id { get; }` |
| `string? Uuid { get; }` |
| `string? IssueDate { get; }` |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
