[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceData

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceData/

The fields of an invoice.

## Properties

| Property |
| --- |
| `issueTime: string` |
| `issueDate: string` |
| `paymentMeansLen: number` Deprecated: use `paymentMeans()`. |
| `purchaseOrderId: string \| null` |
| `contractId: string \| null` |
| `paymentInstruction: string \| null` |
| `actualDeliveryDate: string \| null` |
| `latestDeliveryDate: string \| null` |
| `taxCurrency: string \| null` |
| `taxCurrencyAmount: string \| null` |
| `adjustmentsLen: number` Deprecated: use `adjustments()`. |
| `id: string` |
| `uuid: string` |
| `previousInvoiceHash: string` |
| `paymentMeansCode: string` |
| `currency: string` |
| `issueDatetime: string` The issue time on the clock that the invoice states, as RFC 3339 text: `2026-03-01T00:30:00+03:00` for Riyadh time, or with a final `Z` for UTC. The builder takes this text, so a new invoice can state the same date and time. An imported time of 24:00:00 reads as 00:00:00 on the next day. |
| `invoiceLevelCharge: string` |
| `invoiceLevelDiscount: string` |
| `allowanceReason: string \| null` |
| `invoiceCounter: bigint` |
| `vatCategory: VatCategory` Deprecated: Read the VAT breakdown of the totals. This is only the category of the first line. |
| `flags: number` |
| `invoiceTypeKind: InvoiceTypeKind` |
| `invoiceSubType: InvoiceSubType` |
| `lineItemsLen: number` Deprecated: use `lineItems()`. |
| `originalInvoiceReason: string \| null` |
| `notesLen: number` Deprecated: use `notes()`. |
| `billingReferencesLen: number` Deprecated: use `billingReferences()`. |

## Methods

### `paymentMeans`

```ts
paymentMeans(): PaymentMeans[]
paymentMeans(index: number): PaymentMeans
```

The means of payment, in order.

### `adjustments`

```ts
adjustments(): AllowanceCharge[]
```

Document-level discounts and charges.

### `adjustment`

```ts
adjustment(index: number): AllowanceCharge
```

Deprecated: use `adjustments()`.

### `seller`

```ts
seller(): Party
```

### `buyer`

```ts
buyer(): Party | null
```

### `note`

```ts
note(): InvoiceNote | null
```

### `lineItems`

```ts
lineItems(): InvoiceLineItem[]
```

The invoice lines, in order.

### `lineItem`

```ts
lineItem(index: number): InvoiceLineItem
```

Deprecated: use `lineItems()`.

### `originalInvoiceRef`

```ts
originalInvoiceRef(): OriginalInvoiceRef | null
```

### `notes`

```ts
notes(): InvoiceNote[]
```

The invoice notes, in order.

### `noteAt`

```ts
noteAt(index: number): InvoiceNote
```

Deprecated: use `notes()`.

### `billingReferences`

```ts
billingReferences(): OriginalInvoiceRef[]
```

The earlier invoices this one refers to. A note starts with the invoice it corrects.

### `billingReference`

```ts
billingReference(index: number): OriginalInvoiceRef
```

Deprecated: use `billingReferences()`.
