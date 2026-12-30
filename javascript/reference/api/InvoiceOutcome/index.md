[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceOutcome

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceOutcome/

Classification of a submission response. `Duplicate` means ZATCA had already accepted an invoice with the same hash (HTTP 208 from clearance, HTTP 409 from reporting a simplified invoice); treat it as accepted and stop resending.

## Values

| Value |
| --- |
| `InvoiceOutcome.Unknown` |
| `InvoiceOutcome.Accepted` |
| `InvoiceOutcome.Rejected` |
| `InvoiceOutcome.Duplicate` |

## Properties

| Property |
| --- |
| `value: InvoiceOutcomeValue` |

## Types

### `InvoiceOutcomeValue`

```ts
type InvoiceOutcomeValue = 'Unknown' | 'Accepted' | 'Rejected' | 'Duplicate'
```

Variant names of `InvoiceOutcome`, as returned by its `value`.
