[All types](https://docs.fatoority.com/kotlin/reference/api/)

# LineItemBuilder

Source: https://docs.fatoority.com/kotlin/reference/api/LineItemBuilder/

Builds one line with price bases, gross prices, allowances or charges.

```kotlin
class LineItemBuilder : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(): LineItemBuilder
```

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `setTaxTotalPresent`

```kotlin
fun setTaxTotalPresent(present: Boolean)
```

### `setGrossAmountPresent`

```kotlin
fun setGrossAmountPresent(present: Boolean)
```

### `build`

```kotlin
fun build(): InvoiceLineItem
```

### `setItemName`

```kotlin
fun setItemName(value: String)
```

### `setInvoicedQuantityUnitCode`

```kotlin
fun setInvoicedQuantityUnitCode(value: String)
```

### `setItemPriceBaseQuantityUnitCode`

```kotlin
fun setItemPriceBaseQuantityUnitCode(value: String)
```

### `setId`

```kotlin
fun setId(value: String)
```

### `setInvoicedQuantity`

```kotlin
fun setInvoicedQuantity(value: BigDecimal)
```

### `setItemNetPrice`

```kotlin
fun setItemNetPrice(value: BigDecimal)
```

### `setItemGrossPrice`

```kotlin
fun setItemGrossPrice(value: BigDecimal)
```

### `setItemPriceDiscount`

```kotlin
fun setItemPriceDiscount(value: BigDecimal)
```

### `setItemPriceBaseQuantity`

```kotlin
fun setItemPriceBaseQuantity(value: BigDecimal)
```

### `setLineNetAmount`

```kotlin
fun setLineNetAmount(value: BigDecimal)
```

### `setLineVatAmount`

```kotlin
fun setLineVatAmount(value: BigDecimal)
```

### `setLineAmountWithVat`

```kotlin
fun setLineAmountWithVat(value: BigDecimal)
```

### `setVatRate`

```kotlin
fun setVatRate(value: BigDecimal)
```

### `setVatCategory`

```kotlin
fun setVatCategory(value: VatCategory)
```

### `setExemption`

```kotlin
fun setExemption(value: TaxExemption)
```

### `setExemption`

```kotlin
fun setExemption(value: TaxExemptionData)
```

Like the other `setExemption`, for a copy of `TaxExemption`, such as an item of a list.

### `addAllowance`

```kotlin
fun addAllowance(value: Adjustment)
```

### `addAllowance`

```kotlin
fun addAllowance(value: AdjustmentData)
```

Like the other `addAllowance`, for a copy of `Adjustment`, such as an item of a list.

### `addCharge`

```kotlin
fun addCharge(value: Adjustment)
```

### `addCharge`

```kotlin
fun addCharge(value: AdjustmentData)
```

Like the other `addCharge`, for a copy of `Adjustment`, such as an item of a list.

### `addDocumentReference`

```kotlin
fun addDocumentReference(value: OriginalInvoiceRef)
```

### `addDocumentReference`

```kotlin
fun addDocumentReference(value: OriginalInvoiceRefData)
```

Like the other `addDocumentReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `addTaxSubtotal`

```kotlin
fun addTaxSubtotal(value: VatBreakdown)
```

### `addTaxSubtotal`

```kotlin
fun addTaxSubtotal(value: VatBreakdownData)
```

Like the other `addTaxSubtotal`, for a copy of `VatBreakdown`, such as an item of a list.

### `setItemSellerIdentifier`

```kotlin
fun setItemSellerIdentifier(value: String, scheme: String? = null)
```

### `setItemBuyerIdentifier`

```kotlin
fun setItemBuyerIdentifier(value: String, scheme: String? = null)
```

### `setItemStandardIdentifier`

```kotlin
fun setItemStandardIdentifier(value: String, scheme: String? = null)
```
