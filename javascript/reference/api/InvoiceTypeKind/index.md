[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceTypeKind

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceTypeKind/

Kind of invoice document (UNCL1001 type code).

## Values

| Value | Meaning |
| --- | --- |
| `InvoiceTypeKind.Tax` | Tax invoice (`388`). |
| `InvoiceTypeKind.Prepayment` | Prepayment invoice (`386`). |
| `InvoiceTypeKind.CreditNote` | Credit note (`381`). |
| `InvoiceTypeKind.DebitNote` | Debit note (`383`). |

## Properties

| Property |
| --- |
| `value: InvoiceTypeKindValue` |

## Types

### `InvoiceTypeKindValue`

```ts
type InvoiceTypeKindValue = 'Tax' | 'Prepayment' | 'CreditNote' | 'DebitNote'
```

Variant names of `InvoiceTypeKind`, as returned by its `value`.
