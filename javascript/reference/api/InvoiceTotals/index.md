[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceTotals

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceTotals/

The document totals.

## Properties

| Property |
| --- |
| `vatBreakdownLen: number` Deprecated: use `vatBreakdown()`. |
| `taxInclusive: string` |
| `taxAmount: string` |
| `lineExtension: string` |
| `allowanceTotal: string` |
| `chargeTotal: string` |
| `taxableAmount: string` |
| `prepaidAmount: string` |
| `payableRoundingAmount: string` |
| `payableAmount: string` |

## Methods

### `vatBreakdown`

```ts
vatBreakdown(): VatBreakdown[]
vatBreakdown(index: number): VatBreakdown
```

The VAT for each category and rate.
