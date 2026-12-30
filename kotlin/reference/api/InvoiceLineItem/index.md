[All types](https://docs.fatoority.com/kotlin/reference/api/)

# InvoiceLineItem

Source: https://docs.fatoority.com/kotlin/reference/api/InvoiceLineItem/

One invoice line with its calculated amounts.

```kotlin
class InvoiceLineItem : AutoCloseable
```

## Create

### `prepayment`

```kotlin
fun prepayment(
    description: String,
    reference: OriginalInvoiceRef,
    paid: VatBreakdown
): InvoiceLineItem
```

Creates the line that deducts an invoice for an advance payment. ZATCA requires the ID, issue date and issue time of that invoice; its document type code is set to `386`. `paid` is the amount before VAT and the VAT that it states; a rate that it omits is stated as zero. The line itself is zero, and has the VAT category and rate of `paid`. If the advance invoice has more VAT categories or rates, start with one that this invoice also sells, and add the others as further tax subtotals of the line. Building the invoice adds up the prepaid amount.

### `prepayment`

```kotlin
fun prepayment(
    description: String,
    reference: OriginalInvoiceRefData,
    paid: VatBreakdownData
): InvoiceLineItem
```

Like the other `prepayment`, for copies of `OriginalInvoiceRef` and `VatBreakdown`, such as an item of a list.

### `create`

```kotlin
fun create(
    description: String,
    quantity: BigDecimal,
    unitCode: String,
    unitPrice: BigDecimal,
    rate: BigDecimal,
    category: VatCategory
): InvoiceLineItem
```

## Properties

| Property |
| --- |
| `itemGrossPrice: BigDecimal?` |
| `itemPriceDiscount: BigDecimal?` |
| `itemPriceBaseQuantity: BigDecimal?` |
| `itemPriceBaseQuantityUnitCode: String?` |
| `allowances: List<AdjustmentData>` The discounts on this line. The items are copies: they stay valid after `close`, and have nothing to close. |
| `charges: List<AdjustmentData>` The charges on this line. The items are copies: they stay valid after `close`, and have nothing to close. |
| `adjustmentsLen: BigInteger` Deprecated: use `allowances` or `charges`. |
| `documentReferences: List<OriginalInvoiceRefData>` The documents this line refers to, such as a prepayment invoice. The items are copies: they stay valid after `close`, and have nothing to close. |
| `documentReferencesLen: BigInteger` Deprecated: use `documentReferences`. |
| `taxSubtotals: List<VatBreakdownData>` VAT subtotals of the line, used for prepayments. The items are copies: they stay valid after `close`, and have nothing to close. |
| `taxSubtotalsLen: BigInteger` Deprecated: use `taxSubtotals`. |
| `id: String?` |
| `description: String` |
| `unitCode: String` |
| `quantity: BigDecimal` |
| `unitPrice: BigDecimal` |
| `totalAmount: BigDecimal` |
| `vatRate: BigDecimal` |
| `vatAmount: BigDecimal` |
| `hasVatRate: Boolean` |
| `hasTaxTotal: Boolean` |
| `hasGrossAmount: Boolean` |
| `grossAmount: BigDecimal?` The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML. |
| `vatCategory: VatCategory` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `adjustment`

```kotlin
fun adjustment(index: BigInteger): Adjustment
```

Deprecated: use `allowances` or `charges`.

### `adjustmentKind`

```kotlin
fun adjustmentKind(index: BigInteger): AdjustmentKind
```

Deprecated: use `allowances` or `charges`.

### `itemSellerIdentifier`

```kotlin
fun itemSellerIdentifier(): OtherId?
```

### `itemBuyerIdentifier`

```kotlin
fun itemBuyerIdentifier(): OtherId?
```

### `itemStandardIdentifier`

```kotlin
fun itemStandardIdentifier(): OtherId?
```

### `withDocumentReference`

```kotlin
fun withDocumentReference(reference: OriginalInvoiceRef): InvoiceLineItem
```

### `withDocumentReference`

```kotlin
fun withDocumentReference(reference: OriginalInvoiceRefData): InvoiceLineItem
```

Like the other `withDocumentReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `withTaxSubtotal`

```kotlin
fun withTaxSubtotal(subtotal: VatBreakdown): InvoiceLineItem
```

### `withTaxSubtotal`

```kotlin
fun withTaxSubtotal(subtotal: VatBreakdownData): InvoiceLineItem
```

Like the other `withTaxSubtotal`, for a copy of `VatBreakdown`, such as an item of a list.

### `documentReference`

```kotlin
fun documentReference(index: BigInteger): OriginalInvoiceRef
```

Deprecated: use `documentReferences`.

### `taxSubtotal`

```kotlin
fun taxSubtotal(index: BigInteger): VatBreakdown
```

Deprecated: use `taxSubtotals`.

### `withMetadata`

```kotlin
fun withMetadata(id: String?, exemption: TaxExemption): InvoiceLineItem
```

### `withMetadata`

```kotlin
fun withMetadata(id: String?, exemption: TaxExemptionData): InvoiceLineItem
```

Like the other `withMetadata`, for a copy of `TaxExemption`, such as an item of a list.

### `exemption`

```kotlin
fun exemption(): TaxExemption
```
