[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceLineItemData

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceLineItemData/

One line of an invoice.

Plain data copied from `InvoiceLineItem`, with nothing to dispose.

```csharp
public sealed record InvoiceLineItemData
```

## Properties

| Property | Description |
| --- | --- |
| `decimal? ItemGrossPrice { get; }` | The unit price before `ItemPriceDiscount`. |
| `decimal? ItemPriceDiscount { get; }` | The discount per unit, included in `UnitPrice`. |
| `decimal? ItemPriceBaseQuantity { get; }` | The quantity that `UnitPrice` is for, or `null` for 1. |
| `string? ItemPriceBaseQuantityUnitCode { get; }` | The unit of `ItemPriceBaseQuantity`. |
| `OtherIdData? ItemSellerIdentifier { get; }` | The seller's identifier for the item. |
| `OtherIdData? ItemBuyerIdentifier { get; }` | The buyer's identifier for the item. |
| `OtherIdData? ItemStandardIdentifier { get; }` | A standard identifier for the item, such as a GTIN. |
| `string? Id { get; }` | The line number given to it, or `null` when lines are numbered automatically. |
| `TaxExemptionData Exemption { get; }` | Why VAT does not apply. Empty for a standard-rated line. |
| `string Description { get; }` | The item name. |
| `string UnitCode { get; }` | The unit of `Quantity`, such as `PCE`. |
| `decimal Quantity { get; }` | The invoiced quantity. |
| `decimal UnitPrice { get; }` | The net price, excluding VAT. |
| `decimal TotalAmount { get; }` | The net amount, excluding VAT. |
| `decimal VatRate { get; }` | The VAT rate in percent. Zero when the XML does not state one. |
| `decimal VatAmount { get; }` | The VAT amount. |
| `bool HasVatRate { get; }` | Whether the XML states the VAT rate. |
| `bool HasTaxTotal { get; }` | Whether the XML states the line's VAT amount. |
| `bool HasGrossAmount { get; }` | Whether the XML states the line amount including VAT. |
| `decimal? GrossAmount { get; }` | The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML. |
| `VatCategory VatCategory { get; }` | The VAT category. |
| `IReadOnlyList<AdjustmentData> Allowances { get; }` | The discounts on this line. |
| `IReadOnlyList<AdjustmentData> Charges { get; }` | The charges on this line. |
| `IReadOnlyList<OriginalInvoiceRefData> DocumentReferences { get; }` | The documents this line refers to, such as a prepayment invoice. |
| `IReadOnlyList<VatBreakdownData> TaxSubtotals { get; }` | VAT subtotals of the line, used for prepayments. |
