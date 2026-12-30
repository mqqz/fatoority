[All types](https://docs.fatoority.com/kotlin/reference/api/)

# InvoiceBuilder

Source: https://docs.fatoority.com/kotlin/reference/api/InvoiceBuilder/

Collects invoice fields and lines, then calculates totals and VAT when you build.

```kotlin
class InvoiceBuilder : AutoCloseable
```

## Create

### `newWithReference`

```kotlin
fun newWithReference(
    kind: InvoiceTypeKind,
    subtype: InvoiceSubType,
    reference: OriginalInvoiceRef,
    reason: String
): InvoiceBuilder
```

Construct a credit or debit note with a complete billing reference.

### `newWithReference`

```kotlin
fun newWithReference(
    kind: InvoiceTypeKind,
    subtype: InvoiceSubType,
    reference: OriginalInvoiceRefData,
    reason: String
): InvoiceBuilder
```

Like the other `newWithReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `create`

```kotlin
fun create(
    kind: InvoiceTypeKind,
    subtype: InvoiceSubType,
    originalId: String? = null,
    originalUuid: String? = null,
    originalDate: String? = null,
    reason: String? = null
): InvoiceBuilder
```

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `addSellerIdentifier`

```kotlin
fun addSellerIdentifier(value: String, scheme: String? = null)
```

Add another identifier to the seller that is set.

It belongs to that seller: setting the seller again replaces it too. Fails if no seller is set yet.

### `addBuyerIdentifier`

```kotlin
fun addBuyerIdentifier(value: String, scheme: String? = null)
```

Add another identifier to the buyer that is set.

It belongs to that buyer: setting the buyer again replaces it too. Fails if no buyer is set yet.

### `addVatBreakdown`

```kotlin
fun addVatBreakdown(value: VatBreakdown)
```

### `addVatBreakdown`

```kotlin
fun addVatBreakdown(value: VatBreakdownData)
```

Like the other `addVatBreakdown`, for a copy of `VatBreakdown`, such as an item of a list.

### `addPaymentMeans`

```kotlin
fun addPaymentMeans(value: PaymentMeans)
```

### `addPaymentMeans`

```kotlin
fun addPaymentMeans(value: PaymentMeansData)
```

Like the other `addPaymentMeans`, for a copy of `PaymentMeans`, such as an item of a list.

### `addNote`

```kotlin
fun addNote(language: String?, value: String)
```

### `addAllowance`

```kotlin
fun addAllowance(
    value: Adjustment,
    category: VatCategory,
    rate: BigDecimal,
    exemption: TaxExemption
)
```

Append a document-level allowance (discount).

### `addAllowance`

```kotlin
fun addAllowance(
    value: AdjustmentData,
    category: VatCategory,
    rate: BigDecimal,
    exemption: TaxExemptionData
)
```

Like the other `addAllowance`, for copies of `Adjustment` and `TaxExemption`, such as an item of a list.

### `addCharge`

```kotlin
fun addCharge(
    value: Adjustment,
    category: VatCategory,
    rate: BigDecimal,
    exemption: TaxExemption
)
```

Append a document-level charge.

### `addCharge`

```kotlin
fun addCharge(
    value: AdjustmentData,
    category: VatCategory,
    rate: BigDecimal,
    exemption: TaxExemptionData
)
```

Like the other `addCharge`, for copies of `Adjustment` and `TaxExemption`, such as an item of a list.

### `setBuyerWithoutAddress`

```kotlin
fun setBuyerWithoutAddress(
    name: String,
    vatId: String? = null,
    otherId: String? = null,
    scheme: String? = null
)
```

### `setPaymentInstruction`

```kotlin
fun setPaymentInstruction(instruction: String)
```

Sets the reason for a credit or debit note: the first note of every payment means, as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the first payment means. The payment means can be added before or after this call, and their own notes follow. If a payment means already starts with the same text, it is not repeated there. Replaces the note of an earlier call and the reason given to the constructor, but no note of a payment means.

### `setPrepaidAmount`

```kotlin
fun setPrepaidAmount(amount: BigDecimal)
```

Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment lines: building adds up what they state. An amount that is set, also zero, must be equal to that sum.

### `setPayableRoundingAmount`

```kotlin
fun setPayableRoundingAmount(amount: BigDecimal)
```

### `setDelivery`

```kotlin
fun setDelivery(actual: String? = null, latest: String? = null)
```

### `setTaxCurrency`

```kotlin
fun setTaxCurrency(currency: String, amount: BigDecimal)
```

### `addTaxExemption`

```kotlin
fun addTaxExemption(
    category: VatCategory,
    rate: BigDecimal,
    exemption: TaxExemption
)
```

### `addTaxExemption`

```kotlin
fun addTaxExemption(
    category: VatCategory,
    rate: BigDecimal,
    exemption: TaxExemptionData
)
```

Like the other `addTaxExemption`, for a copy of `TaxExemption`, such as an item of a list.

### `addAdjustment`

```kotlin
fun addAdjustment(adjustment: AllowanceCharge)
```

### `addAdjustment`

```kotlin
fun addAdjustment(adjustment: AllowanceChargeData)
```

Like the other `addAdjustment`, for a copy of `AllowanceCharge`, such as an item of a list.

### `addItem`

```kotlin
fun addItem(item: InvoiceLineItem)
```

### `addItem`

```kotlin
fun addItem(item: InvoiceLineItemData)
```

Like the other `addItem`, for a copy of `InvoiceLineItem`, such as an item of a list.

### `addBillingReference`

```kotlin
fun addBillingReference(value: OriginalInvoiceRef)
```

### `addBillingReference`

```kotlin
fun addBillingReference(value: OriginalInvoiceRefData)
```

Like the other `addBillingReference`, for a copy of `OriginalInvoiceRef`, such as an item of a list.

### `setPurchaseOrderId`

```kotlin
fun setPurchaseOrderId(value: String)
```

### `setContractId`

```kotlin
fun setContractId(value: String)
```

### `setId`

```kotlin
fun setId(value: String)
```

### `setUuid`

```kotlin
fun setUuid(value: String)
```

### `setIssueDatetime`

```kotlin
fun setIssueDatetime(value: String)
```

Sets the issue time: `YYYY-MM-DDTHH:MM:SS` in Riyadh time, or with a final `Z` in UTC. The invoice states the same clock. Between 00:00 and 03:00 in Riyadh, the UTC date is the day before, which can be in another tax period. Riyadh time can also end with `+03:00`; another offset is an error.

### `setIssueDatetime`

```kotlin
fun setIssueDatetime(value: OffsetDateTime)
```

Set the time of issue. The invoice states `value` in Riyadh time and whole seconds, whatever its offset. A fraction of a second is dropped, not rounded.

### `setCurrency`

```kotlin
fun setCurrency(value: String)
```

### `setPreviousInvoiceHash`

```kotlin
fun setPreviousInvoiceHash(value: String)
```

Sets the hash of the invoice issued before this one, in Base64. It is not a checksum of the previous XML file, and the builder does not check it.

### `setInvoiceCounter`

```kotlin
fun setInvoiceCounter(value: BigInteger)
```

### `setChainPosition`

```kotlin
fun setChainPosition(value: ChainPosition)
```

Set the invoice counter and the previous invoice hash together.

Building fails if either was also set on its own to another value.

### `setVatCategory`

```kotlin
fun setVatCategory(value: VatCategory)
```

Deprecated: Remove the call. It has no effect: every line has its own VAT category.

### `setFlags`

```kotlin
fun setFlags(value: Int)
```

### `setSeller`

```kotlin
fun setSeller(
    name: String,
    address: Address,
    vatId: String,
    otherId: String? = null,
    scheme: String? = null
)
```

### `setBuyer`

```kotlin
fun setBuyer(
    name: String,
    address: Address,
    vatId: String? = null,
    otherId: String? = null,
    scheme: String? = null
)
```

### `addLineItem`

```kotlin
fun addLineItem(
    description: String,
    quantity: BigDecimal,
    unitCode: String,
    unitPrice: BigDecimal,
    vatRate: BigDecimal,
    category: VatCategory
)
```

### `build`

```kotlin
fun build(): FinalizedInvoice
```
