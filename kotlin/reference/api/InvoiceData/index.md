[All types](https://docs.fatoority.com/kotlin/reference/api/)

# InvoiceData

Source: https://docs.fatoority.com/kotlin/reference/api/InvoiceData/

The fields of an invoice.

```kotlin
class InvoiceData : AutoCloseable
```

## Properties

| Property |
| --- |
| `issueTime: String` |
| `issueDate: String` |
| `paymentMeans: List<PaymentMeansData>` The means of payment, in order. The items are copies: they stay valid after `close`, and have nothing to close. |
| `paymentMeansLen: BigInteger` Deprecated: use `paymentMeans`. |
| `purchaseOrderId: String?` |
| `contractId: String?` |
| `paymentInstruction: String?` |
| `actualDeliveryDate: String?` |
| `latestDeliveryDate: String?` |
| `taxCurrency: String?` |
| `taxCurrencyAmount: BigDecimal?` |
| `adjustments: List<AllowanceChargeData>` Document-level discounts and charges. The items are copies: they stay valid after `close`, and have nothing to close. |
| `adjustmentsLen: BigInteger` Deprecated: use `adjustments`. |
| `id: String` |
| `uuid: String` |
| `previousInvoiceHash: String` |
| `paymentMeansCode: String` |
| `currency: String` |
| `issueDatetime: String` The issue time on the clock that the invoice states, as RFC 3339 text: `2026-03-01T00:30:00+03:00` for Riyadh time, or with a final `Z` for UTC. The builder takes this text, so a new invoice can state the same date and time. An imported time of 24:00:00 reads as 00:00:00 on the next day. |
| `invoiceLevelCharge: BigDecimal` |
| `invoiceLevelDiscount: BigDecimal` |
| `allowanceReason: String?` |
| `invoiceCounter: BigInteger` |
| `vatCategory: VatCategory` Deprecated: Read the VAT breakdown of the totals. This is only the category of the first line. |
| `flags: Int` |
| `invoiceTypeKind: InvoiceTypeKind` |
| `invoiceSubType: InvoiceSubType` |
| `lineItems: List<InvoiceLineItemData>` The invoice lines, in order. The items are copies: they stay valid after `close`, and have nothing to close. |
| `lineItemsLen: BigInteger` Deprecated: use `lineItems`. |
| `originalInvoiceReason: String?` |
| `notes: List<InvoiceNoteData>` The invoice notes, in order. The items are copies: they stay valid after `close`, and have nothing to close. |
| `notesLen: BigInteger` Deprecated: use `notes`. |
| `billingReferences: List<OriginalInvoiceRefData>` The earlier invoices this one refers to. A note starts with the invoice it corrects. The items are copies: they stay valid after `close`, and have nothing to close. |
| `billingReferencesLen: BigInteger` Deprecated: use `billingReferences`. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `paymentMeans`

```kotlin
fun paymentMeans(index: BigInteger): PaymentMeans
```

Deprecated: use `paymentMeans`.

### `adjustment`

```kotlin
fun adjustment(index: BigInteger): AllowanceCharge
```

Deprecated: use `adjustments`.

### `seller`

```kotlin
fun seller(): Party
```

### `buyer`

```kotlin
fun buyer(): Party?
```

### `note`

```kotlin
fun note(): InvoiceNote?
```

### `lineItem`

```kotlin
fun lineItem(index: BigInteger): InvoiceLineItem
```

Deprecated: use `lineItems`.

### `originalInvoiceRef`

```kotlin
fun originalInvoiceRef(): OriginalInvoiceRef?
```

### `noteAt`

```kotlin
fun noteAt(index: BigInteger): InvoiceNote
```

Deprecated: use `notes`.

### `billingReference`

```kotlin
fun billingReference(index: BigInteger): OriginalInvoiceRef
```

Deprecated: use `billingReferences`.
