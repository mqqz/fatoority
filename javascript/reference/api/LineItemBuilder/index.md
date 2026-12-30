[All types](https://docs.fatoority.com/javascript/reference/api/)

# LineItemBuilder

Source: https://docs.fatoority.com/javascript/reference/api/LineItemBuilder/

Builds one line with price bases, gross prices, allowances or charges.

## Create

### `create`

```ts
static create(): LineItemBuilder
```

## Methods

### `setTaxTotalPresent`

```ts
setTaxTotalPresent(present: boolean): void
```

### `setGrossAmountPresent`

```ts
setGrossAmountPresent(present: boolean): void
```

### `build`

```ts
build(): InvoiceLineItem
```

### `setItemName`

```ts
setItemName(value: string): void
```

### `setInvoicedQuantityUnitCode`

```ts
setInvoicedQuantityUnitCode(value: string): void
```

### `setItemPriceBaseQuantityUnitCode`

```ts
setItemPriceBaseQuantityUnitCode(value: string): void
```

### `setId`

```ts
setId(value: string): void
```

### `setInvoicedQuantity`

```ts
setInvoicedQuantity(value: string): void
```

### `setItemNetPrice`

```ts
setItemNetPrice(value: string): void
```

### `setItemGrossPrice`

```ts
setItemGrossPrice(value: string): void
```

### `setItemPriceDiscount`

```ts
setItemPriceDiscount(value: string): void
```

### `setItemPriceBaseQuantity`

```ts
setItemPriceBaseQuantity(value: string): void
```

### `setLineNetAmount`

```ts
setLineNetAmount(value: string): void
```

### `setLineVatAmount`

```ts
setLineVatAmount(value: string): void
```

### `setLineAmountWithVat`

```ts
setLineAmountWithVat(value: string): void
```

### `setVatRate`

```ts
setVatRate(value: string): void
```

### `setVatCategory`

```ts
setVatCategory(value: VatCategory): void
```

### `setExemption`

```ts
setExemption(value: TaxExemption): void
```

### `addAllowance`

```ts
addAllowance(value: Adjustment): void
```

### `addCharge`

```ts
addCharge(value: Adjustment): void
```

### `addDocumentReference`

```ts
addDocumentReference(value: OriginalInvoiceRef): void
```

### `addTaxSubtotal`

```ts
addTaxSubtotal(value: VatBreakdown): void
```

### `setItemSellerIdentifier`

```ts
setItemSellerIdentifier(value: string, scheme?: string | null): void
```

### `setItemBuyerIdentifier`

```ts
setItemBuyerIdentifier(value: string, scheme?: string | null): void
```

### `setItemStandardIdentifier`

```ts
setItemStandardIdentifier(value: string, scheme?: string | null): void
```
