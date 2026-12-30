[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceLineItem

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceLineItem/

One invoice line with its calculated amounts.

## Create

### `prepayment`

```ts
static prepayment(
    description: string,
    reference: OriginalInvoiceRef,
    paid: VatBreakdown
): InvoiceLineItem
```

Creates the line that deducts an invoice for an advance payment. ZATCA requires the ID, issue date and issue time of that invoice; its document type code is set to `386`. `paid` is the amount before VAT and the VAT that it states; a rate that it omits is stated as zero. The line itself is zero, and has the VAT category and rate of `paid`. If the advance invoice has more VAT categories or rates, start with one that this invoice also sells, and add the others as further tax subtotals of the line. Building the invoice adds up the prepaid amount.

### `create`

```ts
static create(
    description: string,
    quantity: string,
    unitCode: string,
    unitPrice: string,
    rate: string,
    category: VatCategory
): InvoiceLineItem
```

## Properties

| Property |
| --- |
| `itemGrossPrice: string \| null` |
| `itemPriceDiscount: string \| null` |
| `itemPriceBaseQuantity: string \| null` |
| `itemPriceBaseQuantityUnitCode: string \| null` |
| `adjustmentsLen: number` Deprecated: use `allowances()` or `charges()`. |
| `documentReferencesLen: number` Deprecated: use `documentReferences()`. |
| `taxSubtotalsLen: number` Deprecated: use `taxSubtotals()`. |
| `id: string \| null` |
| `description: string` |
| `unitCode: string` |
| `quantity: string` |
| `unitPrice: string` |
| `totalAmount: string` |
| `vatRate: string` |
| `vatAmount: string` |
| `hasVatRate: boolean` |
| `hasTaxTotal: boolean` |
| `hasGrossAmount: boolean` |
| `grossAmount: string \| null` The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML. |
| `vatCategory: VatCategory` |

## Methods

### `allowances`

```ts
allowances(): Adjustment[]
```

The discounts on this line.

### `charges`

```ts
charges(): Adjustment[]
```

The charges on this line.

### `adjustment`

```ts
adjustment(index: number): Adjustment
```

Deprecated: use `allowances()` or `charges()`.

### `adjustmentKind`

```ts
adjustmentKind(index: number): AdjustmentKind
```

Deprecated: use `allowances()` or `charges()`.

### `itemSellerIdentifier`

```ts
itemSellerIdentifier(): OtherId | null
```

### `itemBuyerIdentifier`

```ts
itemBuyerIdentifier(): OtherId | null
```

### `itemStandardIdentifier`

```ts
itemStandardIdentifier(): OtherId | null
```

### `withDocumentReference`

```ts
withDocumentReference(reference: OriginalInvoiceRef): InvoiceLineItem
```

### `withTaxSubtotal`

```ts
withTaxSubtotal(subtotal: VatBreakdown): InvoiceLineItem
```

### `documentReferences`

```ts
documentReferences(): OriginalInvoiceRef[]
```

The documents this line refers to, such as a prepayment invoice.

### `documentReference`

```ts
documentReference(index: number): OriginalInvoiceRef
```

Deprecated: use `documentReferences()`.

### `taxSubtotals`

```ts
taxSubtotals(): VatBreakdown[]
```

VAT subtotals of the line, used for prepayments.

### `taxSubtotal`

```ts
taxSubtotal(index: number): VatBreakdown
```

Deprecated: use `taxSubtotals()`.

### `withMetadata`

```ts
withMetadata(id: string | null, exemption: TaxExemption): InvoiceLineItem
```

### `exemption`

```ts
exemption(): TaxExemption
```
