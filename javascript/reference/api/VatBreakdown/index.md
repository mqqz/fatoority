[All types](https://docs.fatoority.com/javascript/reference/api/)

# VatBreakdown

Source: https://docs.fatoority.com/javascript/reference/api/VatBreakdown/

Taxable amount and VAT for one category and rate.

## Create

### `create`

```ts
static create(
    category: VatCategory,
    rate: string,
    taxableAmount: string,
    taxAmount: string,
    exemption: TaxExemption
): VatBreakdown
```

## Properties

| Property |
| --- |
| `hasVatRate: boolean` |
| `category: VatCategory` |
| `rate: string` |
| `taxableAmount: string` |
| `taxAmount: string` |

## Methods

### `omitVatRate`

```ts
omitVatRate(): VatBreakdown
```

### `exemption`

```ts
exemption(): TaxExemption
```
