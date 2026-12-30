[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceBuilder

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceBuilder/

Collects invoice fields and lines, then calculates totals and VAT when you build.

## Create

### `newWithReference`

```ts
static newWithReference(
    kind: InvoiceTypeKind,
    subtype: InvoiceSubType,
    reference: OriginalInvoiceRef,
    reason: string
): InvoiceBuilder
```

Construct a credit or debit note with a complete billing reference.

### `create`

```ts
static create(
    kind: InvoiceTypeKind,
    subtype: InvoiceSubType,
    originalId?: string | null,
    originalUuid?: string | null,
    originalDate?: string | null,
    reason?: string | null
): InvoiceBuilder
```

## Methods

### `addSellerIdentifier`

```ts
addSellerIdentifier(value: string, scheme?: string | null): void
```

Add another identifier to the seller that is set.

It belongs to that seller: setting the seller again replaces it too. Fails if no seller is set yet.

### `addBuyerIdentifier`

```ts
addBuyerIdentifier(value: string, scheme?: string | null): void
```

Add another identifier to the buyer that is set.

It belongs to that buyer: setting the buyer again replaces it too. Fails if no buyer is set yet.

### `addVatBreakdown`

```ts
addVatBreakdown(value: VatBreakdown): void
```

### `addPaymentMeans`

```ts
addPaymentMeans(value: PaymentMeans): void
```

### `addNote`

```ts
addNote(language: string | null, value: string): void
```

### `addAllowance`

```ts
addAllowance(
    value: Adjustment,
    category: VatCategory,
    rate: string,
    exemption: TaxExemption
): void
```

Append a document-level allowance (discount).

### `addCharge`

```ts
addCharge(
    value: Adjustment,
    category: VatCategory,
    rate: string,
    exemption: TaxExemption
): void
```

Append a document-level charge.

### `setBuyerWithoutAddress`

```ts
setBuyerWithoutAddress(
    name: string,
    vatId?: string | null,
    otherId?: string | null,
    scheme?: string | null
): void
```

### `setPaymentInstruction`

```ts
setPaymentInstruction(instruction: string): void
```

Sets the reason for a credit or debit note: the first note of every payment means, as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the first payment means. The payment means can be added before or after this call, and their own notes follow. If a payment means already starts with the same text, it is not repeated there. Replaces the note of an earlier call and the reason given to the constructor, but no note of a payment means.

### `setPrepaidAmount`

```ts
setPrepaidAmount(amount: string): void
```

Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment lines: building adds up what they state. An amount that is set, also zero, must be equal to that sum.

### `setPayableRoundingAmount`

```ts
setPayableRoundingAmount(amount: string): void
```

### `setDelivery`

```ts
setDelivery(actual?: string | null, latest?: string | null): void
```

### `setTaxCurrency`

```ts
setTaxCurrency(currency: string, amount: string): void
```

### `addTaxExemption`

```ts
addTaxExemption(category: VatCategory, rate: string, exemption: TaxExemption): void
```

### `addAdjustment`

```ts
addAdjustment(adjustment: AllowanceCharge): void
```

### `addItem`

```ts
addItem(item: InvoiceLineItem): void
```

### `addBillingReference`

```ts
addBillingReference(value: OriginalInvoiceRef): void
```

### `setPurchaseOrderId`

```ts
setPurchaseOrderId(value: string): void
```

### `setContractId`

```ts
setContractId(value: string): void
```

### `setId`

```ts
setId(value: string): void
```

### `setUuid`

```ts
setUuid(value: string): void
```

### `setIssueDatetime`

```ts
setIssueDatetime(value: Date | string): void
```

Set the time of issue. The invoice states a `Date` in Riyadh time, and its milliseconds are dropped, not rounded. A string is Riyadh time, such as `2026-03-01T00:30:00`, which can also end with `+03:00`, or UTC, such as `2026-02-28T21:30:00Z`.

### `setCurrency`

```ts
setCurrency(value: string): void
```

### `setPreviousInvoiceHash`

```ts
setPreviousInvoiceHash(value: string): void
```

Sets the hash of the invoice issued before this one, in Base64. It is not a checksum of the previous XML file, and the builder does not check it.

### `setInvoiceCounter`

```ts
setInvoiceCounter(value: bigint): void
```

### `setChainPosition`

```ts
setChainPosition(value: ChainPosition): void
```

Set the invoice counter and the previous invoice hash together.

Building fails if either was also set on its own to another value.

### `setVatCategory`

```ts
setVatCategory(value: VatCategory): void
```

Deprecated: Remove the call. It has no effect: every line has its own VAT category.

### `setFlags`

```ts
setFlags(value: number): void
```

### `setSeller`

```ts
setSeller(
    name: string,
    address: Address,
    vatId: string,
    otherId?: string | null,
    scheme?: string | null
): void
```

### `setBuyer`

```ts
setBuyer(
    name: string,
    address: Address,
    vatId?: string | null,
    otherId?: string | null,
    scheme?: string | null
): void
```

### `addLineItem`

```ts
addLineItem(
    description: string,
    quantity: string,
    unitCode: string,
    unitPrice: string,
    vatRate: string,
    category: VatCategory
): void
```

### `build`

```ts
build(): FinalizedInvoice
```
