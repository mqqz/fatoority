[All types](https://docs.fatoority.com/java/reference/api/)

# InvoiceBuilder

Source: https://docs.fatoority.com/java/reference/api/InvoiceBuilder/

Collects invoice fields and lines, then calculates totals and VAT when you build.

```java
class InvoiceBuilder implements AutoCloseable
```

## Create

### `newWithReference`

```java
static InvoiceBuilder newWithReference(
    InvoiceTypeKind kind,
    InvoiceSubType subtype,
    OriginalInvoiceRef reference,
    String reason
)
```

Construct a credit or debit note with a complete billing reference.

### `newWithReference`

```java
static InvoiceBuilder newWithReference(
    InvoiceTypeKind kind,
    InvoiceSubType subtype,
    OriginalInvoiceRefData reference,
    String reason
)
```

Like the other `newWithReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `create`

```java
static InvoiceBuilder create(InvoiceTypeKind kind, InvoiceSubType subtype)
static InvoiceBuilder create(
    InvoiceTypeKind kind,
    InvoiceSubType subtype,
    String originalId,
    String originalUuid,
    String originalDate,
    String reason
)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `addSellerIdentifier`

```java
void addSellerIdentifier(String value)
void addSellerIdentifier(String value, String scheme)
```

Add another identifier to the seller that is set.

It belongs to that seller: setting the seller again replaces it too. Fails if no seller is set yet.

### `addBuyerIdentifier`

```java
void addBuyerIdentifier(String value)
void addBuyerIdentifier(String value, String scheme)
```

Add another identifier to the buyer that is set.

It belongs to that buyer: setting the buyer again replaces it too. Fails if no buyer is set yet.

### `addVatBreakdown`

```java
void addVatBreakdown(VatBreakdown value)
```

### `addVatBreakdown`

```java
void addVatBreakdown(VatBreakdownData value)
```

Like the other `addVatBreakdown`, for a copy of `VatBreakdown`, such as an item of a list.

### `addPaymentMeans`

```java
void addPaymentMeans(PaymentMeans value)
```

### `addPaymentMeans`

```java
void addPaymentMeans(PaymentMeansData value)
```

Like the other `addPaymentMeans`, for a copy of `PaymentMeans`, such as an item of a list.

### `addNote`

```java
void addNote(String language, String value)
```

### `addAllowance`

```java
void addAllowance(
    Adjustment value,
    VatCategory category,
    BigDecimal rate,
    TaxExemption exemption
)
```

Append a document-level allowance (discount).

### `addAllowance`

```java
void addAllowance(
    AdjustmentData value,
    VatCategory category,
    BigDecimal rate,
    TaxExemptionData exemption
)
```

Like the other `addAllowance`, for copies of `Adjustment` and `TaxExemption`, such as an item of a list.

### `addCharge`

```java
void addCharge(
    Adjustment value,
    VatCategory category,
    BigDecimal rate,
    TaxExemption exemption
)
```

Append a document-level charge.

### `addCharge`

```java
void addCharge(
    AdjustmentData value,
    VatCategory category,
    BigDecimal rate,
    TaxExemptionData exemption
)
```

Like the other `addCharge`, for copies of `Adjustment` and `TaxExemption`, such as an item of a list.

### `setBuyerWithoutAddress`

```java
void setBuyerWithoutAddress(String name)
void setBuyerWithoutAddress(
    String name,
    String vatId,
    String otherId,
    String scheme
)
```

### `setPaymentInstruction`

```java
void setPaymentInstruction(String instruction)
```

Sets the reason for a credit or debit note: the first note of every payment means, as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the first payment means. The payment means can be added before or after this call, and their own notes follow. If a payment means already starts with the same text, it is not repeated there. Replaces the note of an earlier call and the reason given to the constructor, but no note of a payment means.

### `setPrepaidAmount`

```java
void setPrepaidAmount(BigDecimal amount)
```

Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment lines: building adds up what they state. An amount that is set, also zero, must be equal to that sum.

### `setPayableRoundingAmount`

```java
void setPayableRoundingAmount(BigDecimal amount)
```

### `setDelivery`

```java
void setDelivery()
void setDelivery(String actual, String latest)
```

### `setTaxCurrency`

```java
void setTaxCurrency(String currency, BigDecimal amount)
```

### `addTaxExemption`

```java
void addTaxExemption(VatCategory category, BigDecimal rate, TaxExemption exemption)
```

### `addTaxExemption`

```java
void addTaxExemption(
    VatCategory category,
    BigDecimal rate,
    TaxExemptionData exemption
)
```

Like the other `addTaxExemption`, for a copy of `TaxExemption`, such as an item of a list.

### `addAdjustment`

```java
void addAdjustment(AllowanceCharge adjustment)
```

### `addAdjustment`

```java
void addAdjustment(AllowanceChargeData adjustment)
```

Like the other `addAdjustment`, for a copy of `AllowanceCharge`, such as an item of a list.

### `addItem`

```java
void addItem(InvoiceLineItem item)
```

### `addItem`

```java
void addItem(InvoiceLineItemData item)
```

Like the other `addItem`, for a copy of `InvoiceLineItem`, such as an item of a list.

### `addBillingReference`

```java
void addBillingReference(OriginalInvoiceRef value)
```

### `addBillingReference`

```java
void addBillingReference(OriginalInvoiceRefData value)
```

Like the other `addBillingReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `setPurchaseOrderId`

```java
void setPurchaseOrderId(String value)
```

### `setContractId`

```java
void setContractId(String value)
```

### `setId`

```java
void setId(String value)
```

### `setUuid`

```java
void setUuid(String value)
```

### `setIssueDatetime`

```java
void setIssueDatetime(String value)
```

Sets the issue time: `YYYY-MM-DDTHH:MM:SS` in Riyadh time, or with a final `Z` in UTC. The invoice states the same clock. Between 00:00 and 03:00 in Riyadh, the UTC date is the day before, which can be in another tax period. Riyadh time can also end with `+03:00`; another offset is an error.

### `setIssueDatetime`

```java
void setIssueDatetime(OffsetDateTime value)
```

Set the time of issue. The invoice states `value` in Riyadh time and whole seconds, whatever its offset. A fraction of a second is dropped, not rounded.

### `setCurrency`

```java
void setCurrency(String value)
```

### `setPreviousInvoiceHash`

```java
void setPreviousInvoiceHash(String value)
```

Sets the hash of the invoice issued before this one, in Base64. It is not a checksum of the previous XML file, and the builder does not check it.

### `setInvoiceCounter`

```java
void setInvoiceCounter(BigInteger value)
```

### `setChainPosition`

```java
void setChainPosition(ChainPosition value)
```

Set the invoice counter and the previous invoice hash together.

Building fails if either was also set on its own to another value.

### `setVatCategory`

```java
void setVatCategory(VatCategory value)
```

Deprecated: Remove the call. It has no effect: every line has its own VAT category.

### `setFlags`

```java
void setFlags(int value)
```

### `setSeller`

```java
void setSeller(String name, Address address, String vatId)
void setSeller(
    String name,
    Address address,
    String vatId,
    String otherId,
    String scheme
)
```

### `setBuyer`

```java
void setBuyer(String name, Address address)
void setBuyer(
    String name,
    Address address,
    String vatId,
    String otherId,
    String scheme
)
```

### `addLineItem`

```java
void addLineItem(
    String description,
    BigDecimal quantity,
    String unitCode,
    BigDecimal unitPrice,
    BigDecimal vatRate,
    VatCategory category
)
```

### `build`

```java
FinalizedInvoice build()
```
