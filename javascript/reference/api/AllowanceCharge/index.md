[All types](https://docs.fatoority.com/javascript/reference/api/)

# AllowanceCharge

Source: https://docs.fatoority.com/javascript/reference/api/AllowanceCharge/

A document-level discount or surcharge with its VAT category and rate.

## Create

### `create`

```ts
static create(
    kind: AdjustmentKind,
    amount: string,
    reason: string | null,
    reasonCode: string | null,
    category: VatCategory,
    rate: string,
    exemption: TaxExemption
): AllowanceCharge
```

## Properties

| Property |
| --- |
| `hasVatRate: boolean` |
| `baseAmount: string \| null` |
| `percentage: string \| null` |
| `kind: AdjustmentKind` |
| `amount: string` |
| `rate: string` |
| `category: VatCategory` |
| `taxCategoryCount: number` |
| `reason: string \| null` |
| `reasonCode: string \| null` |

## Methods

### `omitVatRate`

```ts
omitVatRate(): AllowanceCharge
```

### `withPercentage`

```ts
withPercentage(base: string, percent: string): AllowanceCharge
```

Retain this adjustment's metadata and check its percentage calculation.

### `withTaxCategoryCount`

```ts
withTaxCategoryCount(count: number): AllowanceCharge
```

Return an independent adjustment with the given number of identical tax classifications.

### `exemption`

```ts
exemption(): TaxExemption
```
