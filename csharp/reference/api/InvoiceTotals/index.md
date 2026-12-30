[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceTotals

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceTotals/

The document totals.

```csharp
public class InvoiceTotals : IDisposable
```

## Properties

| Property |
| --- |
| `IReadOnlyList<VatBreakdownData> VatBreakdowns { get; }` The VAT for each category and rate. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint VatBreakdownLen { get; }` Deprecated: use `VatBreakdowns`. |
| `decimal TaxInclusive { get; }` |
| `decimal TaxAmount { get; }` |
| `decimal LineExtension { get; }` |
| `decimal AllowanceTotal { get; }` |
| `decimal ChargeTotal { get; }` |
| `decimal TaxableAmount { get; }` |
| `decimal PrepaidAmount { get; }` |
| `decimal PayableRoundingAmount { get; }` |
| `decimal PayableAmount { get; }` |

## Methods

### `VatBreakdown`

```csharp
VatBreakdown VatBreakdown(nuint index)
```

Deprecated: use `VatBreakdowns`.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
