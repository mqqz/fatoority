[All types](https://docs.fatoority.com/kotlin/reference/api/)

# InvoiceLineItemData

Source: https://docs.fatoority.com/kotlin/reference/api/InvoiceLineItemData/

One line of an invoice.

Plain data copied from `InvoiceLineItem`, with nothing to close.

## Properties

| Property | Description |
| --- | --- |
| `itemGrossPrice: BigDecimal?` | The unit price before `itemPriceDiscount`. |
| `itemPriceDiscount: BigDecimal?` | The discount per unit, included in `unitPrice`. |
| `itemPriceBaseQuantity: BigDecimal?` | The quantity that `unitPrice` is for, or null for 1. |
| `itemPriceBaseQuantityUnitCode: String?` | The unit of `itemPriceBaseQuantity`. |
| `itemSellerIdentifier: OtherIdData? = native.itemSellerIdentifier()` | The seller's identifier for the item. |
| `itemBuyerIdentifier: OtherIdData? = native.itemBuyerIdentifier()` | The buyer's identifier for the item. |
| `itemStandardIdentifier: OtherIdData? = native.itemStandardIdentifier()` | A standard identifier for the item, such as a GTIN. |
| `id: String?` | The line number given to it, or null when lines are numbered automatically. |
| `exemption: TaxExemptionData = native.exemption()` | Why VAT does not apply. Empty for a standard-rated line. |
| `description: String` | The item name. |
| `unitCode: String` | The unit of `quantity`, such as `PCE`. |
| `quantity: BigDecimal` | The invoiced quantity. |
| `unitPrice: BigDecimal` | The net price, excluding VAT. |
| `totalAmount: BigDecimal` | The net amount, excluding VAT. |
| `vatRate: BigDecimal` | The VAT rate in percent. Zero when the XML does not state one. |
| `vatAmount: BigDecimal` | The VAT amount. |
| `hasVatRate: Boolean` | Whether the XML states the VAT rate. |
| `hasTaxTotal: Boolean` | Whether the XML states the line's VAT amount. |
| `hasGrossAmount: Boolean` | Whether the XML states the line amount including VAT. |
| `grossAmount: BigDecimal?` | The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML. |
| `vatCategory: VatCategory` | The VAT category. |
| `allowances: List<AdjustmentData>` | The discounts on this line. |
| `charges: List<AdjustmentData>` | The charges on this line. |
| `documentReferences: List<OriginalInvoiceRefData>` | The documents this line refers to, such as a prepayment invoice. |
| `taxSubtotals: List<VatBreakdownData>` | VAT subtotals of the line, used for prepayments. |
