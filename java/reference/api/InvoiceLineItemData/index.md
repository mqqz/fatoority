[All types](https://docs.fatoority.com/java/reference/api/)

# InvoiceLineItemData

Source: https://docs.fatoority.com/java/reference/api/InvoiceLineItemData/

One line of an invoice.

Plain data copied from `InvoiceLineItem`, with nothing to close.

## Methods

### `getItemGrossPrice`

```java
BigDecimal getItemGrossPrice()
```

The unit price before `itemPriceDiscount`.

### `getItemPriceDiscount`

```java
BigDecimal getItemPriceDiscount()
```

The discount per unit, included in `unitPrice`.

### `getItemPriceBaseQuantity`

```java
BigDecimal getItemPriceBaseQuantity()
```

The quantity that `unitPrice` is for, or null for 1.

### `getItemPriceBaseQuantityUnitCode`

```java
String getItemPriceBaseQuantityUnitCode()
```

The unit of `itemPriceBaseQuantity`.

### `getItemSellerIdentifier`

```java
OtherIdData getItemSellerIdentifier()
```

The seller's identifier for the item.

### `getItemBuyerIdentifier`

```java
OtherIdData getItemBuyerIdentifier()
```

The buyer's identifier for the item.

### `getItemStandardIdentifier`

```java
OtherIdData getItemStandardIdentifier()
```

A standard identifier for the item, such as a GTIN.

### `getId`

```java
String getId()
```

The line number given to it, or null when lines are numbered automatically.

### `getExemption`

```java
TaxExemptionData getExemption()
```

Why VAT does not apply. Empty for a standard-rated line.

### `getDescription`

```java
String getDescription()
```

The item name.

### `getUnitCode`

```java
String getUnitCode()
```

The unit of `quantity`, such as `PCE`.

### `getQuantity`

```java
BigDecimal getQuantity()
```

The invoiced quantity.

### `getUnitPrice`

```java
BigDecimal getUnitPrice()
```

The net price, excluding VAT.

### `getTotalAmount`

```java
BigDecimal getTotalAmount()
```

The net amount, excluding VAT.

### `getVatRate`

```java
BigDecimal getVatRate()
```

The VAT rate in percent. Zero when the XML does not state one.

### `getVatAmount`

```java
BigDecimal getVatAmount()
```

The VAT amount.

### `hasVatRate`

```java
boolean hasVatRate()
```

Whether the XML states the VAT rate.

### `hasTaxTotal`

```java
boolean hasTaxTotal()
```

Whether the XML states the line's VAT amount.

### `hasGrossAmount`

```java
boolean hasGrossAmount()
```

Whether the XML states the line amount including VAT.

### `getGrossAmount`

```java
BigDecimal getGrossAmount()
```

The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML.

### `getVatCategory`

```java
VatCategory getVatCategory()
```

The VAT category.

### `getAllowances`

```java
List<AdjustmentData> getAllowances()
```

The discounts on this line.

### `getCharges`

```java
List<AdjustmentData> getCharges()
```

The charges on this line.

### `getDocumentReferences`

```java
List<OriginalInvoiceRefData> getDocumentReferences()
```

The documents this line refers to, such as a prepayment invoice.

### `getTaxSubtotals`

```java
List<VatBreakdownData> getTaxSubtotals()
```

VAT subtotals of the line, used for prepayments.
