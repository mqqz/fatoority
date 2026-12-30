[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceData

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceData/

The fields of an invoice.

```csharp
public class InvoiceData : IDisposable
```

## Properties

| Property |
| --- |
| `string IssueTime { get; }` |
| `string IssueDate { get; }` |
| `IReadOnlyList<PaymentMeansData> PaymentMeansList { get; }` The means of payment, in order. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint PaymentMeansLen { get; }` Deprecated: use `PaymentMeansList`. |
| `string? PurchaseOrderId { get; }` |
| `string? ContractId { get; }` |
| `string? PaymentInstruction { get; }` |
| `string? ActualDeliveryDate { get; }` |
| `string? LatestDeliveryDate { get; }` |
| `string? TaxCurrency { get; }` |
| `decimal? TaxCurrencyAmount { get; }` |
| `IReadOnlyList<AllowanceChargeData> Adjustments { get; }` Document-level discounts and charges. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint AdjustmentsLen { get; }` Deprecated: use `Adjustments`. |
| `string Id { get; }` |
| `string Uuid { get; }` |
| `string PreviousInvoiceHash { get; }` |
| `string PaymentMeansCode { get; }` |
| `string Currency { get; }` |
| `string IssueDatetime { get; }` The issue time on the clock that the invoice states, as RFC 3339 text: `2026-03-01T00:30:00+03:00` for Riyadh time, or with a final `Z` for UTC. The builder takes this text, so a new invoice can state the same date and time. An imported time of 24:00:00 reads as 00:00:00 on the next day. |
| `decimal InvoiceLevelCharge { get; }` |
| `decimal InvoiceLevelDiscount { get; }` |
| `string? AllowanceReason { get; }` |
| `ulong InvoiceCounter { get; }` |
| `VatCategory VatCategory { get; }` Deprecated: Read the VAT breakdown of the totals. This is only the category of the first line. |
| `byte Flags { get; }` |
| `InvoiceTypeKind InvoiceTypeKind { get; }` |
| `InvoiceSubType InvoiceSubType { get; }` |
| `IReadOnlyList<InvoiceLineItemData> LineItems { get; }` The invoice lines, in order. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint LineItemsLen { get; }` Deprecated: use `LineItems`. |
| `string? OriginalInvoiceReason { get; }` |
| `IReadOnlyList<InvoiceNoteData> Notes { get; }` The invoice notes, in order. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint NotesLen { get; }` Deprecated: use `Notes`. |
| `IReadOnlyList<OriginalInvoiceRefData> BillingReferences { get; }` The earlier invoices this one refers to. A note starts with the invoice it corrects. The items are copies: they stay valid after `Dispose`, and have nothing to dispose. |
| `nuint BillingReferencesLen { get; }` Deprecated: use `BillingReferences`. |

## Methods

### `PaymentMeans`

```csharp
PaymentMeans PaymentMeans(nuint index)
```

Deprecated: use `PaymentMeansList`.

### `Adjustment`

```csharp
AllowanceCharge Adjustment(nuint index)
```

Deprecated: use `Adjustments`.

### `Seller`

```csharp
Party Seller()
```

### `Buyer`

```csharp
Party? Buyer()
```

### `Note`

```csharp
InvoiceNote? Note()
```

### `LineItem`

```csharp
InvoiceLineItem LineItem(nuint index)
```

Deprecated: use `LineItems`.

### `OriginalInvoiceRef`

```csharp
OriginalInvoiceRef? OriginalInvoiceRef()
```

### `NoteAt`

```csharp
InvoiceNote NoteAt(nuint index)
```

Deprecated: use `Notes`.

### `BillingReference`

```csharp
OriginalInvoiceRef BillingReference(nuint index)
```

Deprecated: use `BillingReferences`.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
