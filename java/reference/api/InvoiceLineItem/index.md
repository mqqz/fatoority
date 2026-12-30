[All types](https://docs.fatoority.com/java/reference/api/)

# InvoiceLineItem

Source: https://docs.fatoority.com/java/reference/api/InvoiceLineItem/

One invoice line with its calculated amounts.

```java
class InvoiceLineItem implements AutoCloseable
```

## Create

### `prepayment`

```java
static InvoiceLineItem prepayment(
    String description,
    OriginalInvoiceRef reference,
    VatBreakdown paid
)
```

Creates the line that deducts an invoice for an advance payment. ZATCA requires the ID, issue date and issue time of that invoice; its document type code is set to `386`. `paid` is the amount before VAT and the VAT that it states; a rate that it omits is stated as zero. The line itself is zero, and has the VAT category and rate of `paid`. If the advance invoice has more VAT categories or rates, start with one that this invoice also sells, and add the others as further tax subtotals of the line. Building the invoice adds up the prepaid amount.

### `prepayment`

```java
static InvoiceLineItem prepayment(
    String description,
    OriginalInvoiceRefData reference,
    VatBreakdownData paid
)
```

Like the other `prepayment`, for copies of `OriginalInvoiceRef` and `VatBreakdown`, such as an item of a list.

### `create`

```java
static InvoiceLineItem create(
    String description,
    BigDecimal quantity,
    String unitCode,
    BigDecimal unitPrice,
    BigDecimal rate,
    VatCategory category
)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getItemGrossPrice`

```java
BigDecimal getItemGrossPrice()
```

### `getItemPriceDiscount`

```java
BigDecimal getItemPriceDiscount()
```

### `getItemPriceBaseQuantity`

```java
BigDecimal getItemPriceBaseQuantity()
```

### `getItemPriceBaseQuantityUnitCode`

```java
String getItemPriceBaseQuantityUnitCode()
```

### `getAllowances`

```java
List<AdjustmentData> getAllowances()
```

The discounts on this line.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getCharges`

```java
List<AdjustmentData> getCharges()
```

The charges on this line.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getAdjustmentsLen`

```java
BigInteger getAdjustmentsLen()
```

Deprecated: use `getAllowances()` or `getCharges()`.

### `getDocumentReferences`

```java
List<OriginalInvoiceRefData> getDocumentReferences()
```

The documents this line refers to, such as a prepayment invoice.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getDocumentReferencesLen`

```java
BigInteger getDocumentReferencesLen()
```

Deprecated: use `getDocumentReferences()`.

### `getTaxSubtotals`

```java
List<VatBreakdownData> getTaxSubtotals()
```

VAT subtotals of the line, used for prepayments.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getTaxSubtotalsLen`

```java
BigInteger getTaxSubtotalsLen()
```

Deprecated: use `getTaxSubtotals()`.

### `getId`

```java
String getId()
```

### `getDescription`

```java
String getDescription()
```

### `getUnitCode`

```java
String getUnitCode()
```

### `getQuantity`

```java
BigDecimal getQuantity()
```

### `getUnitPrice`

```java
BigDecimal getUnitPrice()
```

### `getTotalAmount`

```java
BigDecimal getTotalAmount()
```

### `getVatRate`

```java
BigDecimal getVatRate()
```

### `getVatAmount`

```java
BigDecimal getVatAmount()
```

### `hasVatRate`

```java
boolean hasVatRate()
```

### `hasTaxTotal`

```java
boolean hasTaxTotal()
```

### `hasGrossAmount`

```java
boolean hasGrossAmount()
```

### `getGrossAmount`

```java
BigDecimal getGrossAmount()
```

The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML.

### `getVatCategory`

```java
VatCategory getVatCategory()
```

### `adjustment`

```java
Adjustment adjustment(BigInteger index)
```

Deprecated: use `getAllowances()` or `getCharges()`.

### `adjustmentKind`

```java
AdjustmentKind adjustmentKind(BigInteger index)
```

Deprecated: use `getAllowances()` or `getCharges()`.

### `itemSellerIdentifier`

```java
OtherId itemSellerIdentifier()
```

### `itemBuyerIdentifier`

```java
OtherId itemBuyerIdentifier()
```

### `itemStandardIdentifier`

```java
OtherId itemStandardIdentifier()
```

### `withDocumentReference`

```java
InvoiceLineItem withDocumentReference(OriginalInvoiceRef reference)
```

### `withDocumentReference`

```java
InvoiceLineItem withDocumentReference(OriginalInvoiceRefData reference)
```

Like the other `withDocumentReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `withTaxSubtotal`

```java
InvoiceLineItem withTaxSubtotal(VatBreakdown subtotal)
```

### `withTaxSubtotal`

```java
InvoiceLineItem withTaxSubtotal(VatBreakdownData subtotal)
```

Like the other `withTaxSubtotal`, for a copy of `VatBreakdown`, such as an item of a list.

### `documentReference`

```java
OriginalInvoiceRef documentReference(BigInteger index)
```

Deprecated: use `getDocumentReferences()`.

### `taxSubtotal`

```java
VatBreakdown taxSubtotal(BigInteger index)
```

Deprecated: use `getTaxSubtotals()`.

### `withMetadata`

```java
InvoiceLineItem withMetadata(String id, TaxExemption exemption)
```

### `withMetadata`

```java
InvoiceLineItem withMetadata(String id, TaxExemptionData exemption)
```

Like the other `withMetadata`, for a copy of `TaxExemption`, such as an item of a list.

### `exemption`

```java
TaxExemption exemption()
```
