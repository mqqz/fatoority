[All types](https://docs.fatoority.com/java/reference/api/)

# InvoiceData

Source: https://docs.fatoority.com/java/reference/api/InvoiceData/

The fields of an invoice.

```java
class InvoiceData implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getIssueTime`

```java
String getIssueTime()
```

### `getIssueDate`

```java
String getIssueDate()
```

### `getPaymentMeans`

```java
List<PaymentMeansData> getPaymentMeans()
```

The means of payment, in order.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getPaymentMeansLen`

```java
BigInteger getPaymentMeansLen()
```

Deprecated: use `getPaymentMeans()`.

### `getPurchaseOrderId`

```java
String getPurchaseOrderId()
```

### `getContractId`

```java
String getContractId()
```

### `getPaymentInstruction`

```java
String getPaymentInstruction()
```

### `getActualDeliveryDate`

```java
String getActualDeliveryDate()
```

### `getLatestDeliveryDate`

```java
String getLatestDeliveryDate()
```

### `getTaxCurrency`

```java
String getTaxCurrency()
```

### `getTaxCurrencyAmount`

```java
BigDecimal getTaxCurrencyAmount()
```

### `getAdjustments`

```java
List<AllowanceChargeData> getAdjustments()
```

Document-level discounts and charges.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getAdjustmentsLen`

```java
BigInteger getAdjustmentsLen()
```

Deprecated: use `getAdjustments()`.

### `getId`

```java
String getId()
```

### `getUuid`

```java
String getUuid()
```

### `getPreviousInvoiceHash`

```java
String getPreviousInvoiceHash()
```

### `getPaymentMeansCode`

```java
String getPaymentMeansCode()
```

### `getCurrency`

```java
String getCurrency()
```

### `getIssueDatetime`

```java
String getIssueDatetime()
```

The issue time on the clock that the invoice states, as RFC 3339 text: `2026-03-01T00:30:00+03:00` for Riyadh time, or with a final `Z` for UTC. The builder takes this text, so a new invoice can state the same date and time. An imported time of 24:00:00 reads as 00:00:00 on the next day.

### `getInvoiceLevelCharge`

```java
BigDecimal getInvoiceLevelCharge()
```

### `getInvoiceLevelDiscount`

```java
BigDecimal getInvoiceLevelDiscount()
```

### `getAllowanceReason`

```java
String getAllowanceReason()
```

### `getInvoiceCounter`

```java
BigInteger getInvoiceCounter()
```

### `getVatCategory`

```java
VatCategory getVatCategory()
```

Deprecated: Read the VAT breakdown of the totals. This is only the category of the first line.

### `getFlags`

```java
int getFlags()
```

### `getInvoiceTypeKind`

```java
InvoiceTypeKind getInvoiceTypeKind()
```

### `getInvoiceSubType`

```java
InvoiceSubType getInvoiceSubType()
```

### `getLineItems`

```java
List<InvoiceLineItemData> getLineItems()
```

The invoice lines, in order.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getLineItemsLen`

```java
BigInteger getLineItemsLen()
```

Deprecated: use `getLineItems()`.

### `getOriginalInvoiceReason`

```java
String getOriginalInvoiceReason()
```

### `getNotes`

```java
List<InvoiceNoteData> getNotes()
```

The invoice notes, in order.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getNotesLen`

```java
BigInteger getNotesLen()
```

Deprecated: use `getNotes()`.

### `getBillingReferences`

```java
List<OriginalInvoiceRefData> getBillingReferences()
```

The earlier invoices this one refers to. A note starts with the invoice it corrects.

The items are copies: they stay valid after `close`, and have nothing to close.

### `getBillingReferencesLen`

```java
BigInteger getBillingReferencesLen()
```

Deprecated: use `getBillingReferences()`.

### `paymentMeans`

```java
PaymentMeans paymentMeans(BigInteger index)
```

Deprecated: use `getPaymentMeans()`.

### `adjustment`

```java
AllowanceCharge adjustment(BigInteger index)
```

Deprecated: use `getAdjustments()`.

### `seller`

```java
Party seller()
```

### `buyer`

```java
Party buyer()
```

### `note`

```java
InvoiceNote note()
```

### `lineItem`

```java
InvoiceLineItem lineItem(BigInteger index)
```

Deprecated: use `getLineItems()`.

### `originalInvoiceRef`

```java
OriginalInvoiceRef originalInvoiceRef()
```

### `noteAt`

```java
InvoiceNote noteAt(BigInteger index)
```

Deprecated: use `getNotes()`.

### `billingReference`

```java
OriginalInvoiceRef billingReference(BigInteger index)
```

Deprecated: use `getBillingReferences()`.
