[All types](https://docs.fatoority.com/java/reference/api/)

# LineItemBuilder

Source: https://docs.fatoority.com/java/reference/api/LineItemBuilder/

Builds one line with price bases, gross prices, allowances or charges.

```java
class LineItemBuilder implements AutoCloseable
```

## Create

### `create`

```java
static LineItemBuilder create()
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `setTaxTotalPresent`

```java
void setTaxTotalPresent(boolean present)
```

### `setGrossAmountPresent`

```java
void setGrossAmountPresent(boolean present)
```

### `build`

```java
InvoiceLineItem build()
```

### `setItemName`

```java
void setItemName(String value)
```

### `setInvoicedQuantityUnitCode`

```java
void setInvoicedQuantityUnitCode(String value)
```

### `setItemPriceBaseQuantityUnitCode`

```java
void setItemPriceBaseQuantityUnitCode(String value)
```

### `setId`

```java
void setId(String value)
```

### `setInvoicedQuantity`

```java
void setInvoicedQuantity(BigDecimal value)
```

### `setItemNetPrice`

```java
void setItemNetPrice(BigDecimal value)
```

### `setItemGrossPrice`

```java
void setItemGrossPrice(BigDecimal value)
```

### `setItemPriceDiscount`

```java
void setItemPriceDiscount(BigDecimal value)
```

### `setItemPriceBaseQuantity`

```java
void setItemPriceBaseQuantity(BigDecimal value)
```

### `setLineNetAmount`

```java
void setLineNetAmount(BigDecimal value)
```

### `setLineVatAmount`

```java
void setLineVatAmount(BigDecimal value)
```

### `setLineAmountWithVat`

```java
void setLineAmountWithVat(BigDecimal value)
```

### `setVatRate`

```java
void setVatRate(BigDecimal value)
```

### `setVatCategory`

```java
void setVatCategory(VatCategory value)
```

### `setExemption`

```java
void setExemption(TaxExemption value)
```

### `setExemption`

```java
void setExemption(TaxExemptionData value)
```

Like the other `setExemption`, for a copy of `TaxExemption`, such as an item of a list.

### `addAllowance`

```java
void addAllowance(Adjustment value)
```

### `addAllowance`

```java
void addAllowance(AdjustmentData value)
```

Like the other `addAllowance`, for a copy of `Adjustment`, such as an item of a list.

### `addCharge`

```java
void addCharge(Adjustment value)
```

### `addCharge`

```java
void addCharge(AdjustmentData value)
```

Like the other `addCharge`, for a copy of `Adjustment`, such as an item of a list.

### `addDocumentReference`

```java
void addDocumentReference(OriginalInvoiceRef value)
```

### `addDocumentReference`

```java
void addDocumentReference(OriginalInvoiceRefData value)
```

Like the other `addDocumentReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `addTaxSubtotal`

```java
void addTaxSubtotal(VatBreakdown value)
```

### `addTaxSubtotal`

```java
void addTaxSubtotal(VatBreakdownData value)
```

Like the other `addTaxSubtotal`, for a copy of `VatBreakdown`, such as an item of a list.

### `setItemSellerIdentifier`

```java
void setItemSellerIdentifier(String value)
void setItemSellerIdentifier(String value, String scheme)
```

### `setItemBuyerIdentifier`

```java
void setItemBuyerIdentifier(String value)
void setItemBuyerIdentifier(String value, String scheme)
```

### `setItemStandardIdentifier`

```java
void setItemStandardIdentifier(String value)
void setItemStandardIdentifier(String value, String scheme)
```
