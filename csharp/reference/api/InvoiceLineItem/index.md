[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceLineItem

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceLineItem/

One invoice line with its calculated amounts.

```csharp
public class InvoiceLineItem : IDisposable
```

## Create

### `Prepayment`

```csharp
static InvoiceLineItem Prepayment(
    string description,
    OriginalInvoiceRef reference,
    VatBreakdown paid
)
```

Creates the line that deducts an invoice for an advance payment. ZATCA requires the ID, issue date and issue time of that invoice; its document type code is set to `386`. `paid` is the amount before VAT and the VAT that it states; a rate that it omits is stated as zero. The line itself is zero, and has the VAT category and rate of `paid`. If the advance invoice has more VAT categories or rates, start with one that this invoice also sells, and add the others as further tax subtotals of the line. Building the invoice adds up the prepaid amount.

### `Prepayment`

```csharp
static InvoiceLineItem Prepayment(
    string description,
    OriginalInvoiceRefData reference,
    VatBreakdownData paid
)
```

Like the other `Prepayment`, for copies of `OriginalInvoiceRef` and `VatBreakdown`, such as an item of a list.

### `Create`

```csharp
static InvoiceLineItem Create(
    string description,
    decimal quantity,
    string unitCode,
    decimal unitPrice,
    decimal rate,
    VatCategory category
)
```

## Properties

| Property |
| --- |
| `decimal? ItemGrossPrice { get; }` |
| `decimal? ItemPriceDiscount { get; }` |
| `decimal? ItemPriceBaseQuantity { get; }` |
| `string? ItemPriceBaseQuantityUnitCode { get; }` |
| `IReadOnlyList<AdjustmentData> Allowances { get; }` The discounts on this line. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `IReadOnlyList<AdjustmentData> Charges { get; }` The charges on this line. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint AdjustmentsLen { get; }` Deprecated: use `Allowances` or `Charges`. |
| `IReadOnlyList<OriginalInvoiceRefData> DocumentReferences { get; }` The documents this line refers to, such as a prepayment invoice. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint DocumentReferencesLen { get; }` Deprecated: use `DocumentReferences`. |
| `IReadOnlyList<VatBreakdownData> TaxSubtotals { get; }` VAT subtotals of the line, used for prepayments. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint TaxSubtotalsLen { get; }` Deprecated: use `TaxSubtotals`. |
| `string? Id { get; }` |
| `string Description { get; }` |
| `string UnitCode { get; }` |
| `decimal Quantity { get; }` |
| `decimal UnitPrice { get; }` |
| `decimal TotalAmount { get; }` |
| `decimal VatRate { get; }` |
| `decimal VatAmount { get; }` |
| `bool HasVatRate { get; }` |
| `bool HasTaxTotal { get; }` |
| `bool HasGrossAmount { get; }` |
| `decimal? GrossAmount { get; }` The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML. |
| `VatCategory VatCategory { get; }` |

## Methods

### `Adjustment`

```csharp
Adjustment Adjustment(nuint index)
```

Deprecated: use `Allowances` or `Charges`.

### `AdjustmentKind`

```csharp
AdjustmentKind AdjustmentKind(nuint index)
```

Deprecated: use `Allowances` or `Charges`.

### `ItemSellerIdentifier`

```csharp
OtherId? ItemSellerIdentifier()
```

### `ItemBuyerIdentifier`

```csharp
OtherId? ItemBuyerIdentifier()
```

### `ItemStandardIdentifier`

```csharp
OtherId? ItemStandardIdentifier()
```

### `WithDocumentReference`

```csharp
InvoiceLineItem WithDocumentReference(OriginalInvoiceRef reference)
```

### `WithDocumentReference`

```csharp
InvoiceLineItem WithDocumentReference(OriginalInvoiceRefData reference)
```

Like the other `WithDocumentReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `WithTaxSubtotal`

```csharp
InvoiceLineItem WithTaxSubtotal(VatBreakdown subtotal)
```

### `WithTaxSubtotal`

```csharp
InvoiceLineItem WithTaxSubtotal(VatBreakdownData subtotal)
```

Like the other `WithTaxSubtotal`, for a copy of `VatBreakdown`, such as an item of a list.

### `DocumentReference`

```csharp
OriginalInvoiceRef DocumentReference(nuint index)
```

Deprecated: use `DocumentReferences`.

### `TaxSubtotal`

```csharp
VatBreakdown TaxSubtotal(nuint index)
```

Deprecated: use `TaxSubtotals`.

### `WithMetadata`

```csharp
InvoiceLineItem WithMetadata(string? id, TaxExemption exemption)
```

### `WithMetadata`

```csharp
InvoiceLineItem WithMetadata(string? id, TaxExemptionData exemption)
```

Like the other `WithMetadata`, for a copy of `TaxExemption`, such as an item of a list.

### `Exemption`

```csharp
TaxExemption Exemption()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
