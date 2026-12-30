[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceFlag

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceFlag/

Optional invoice flags, such as export or self-billed.

## Values

| Value |
| --- |
| `InvoiceFlag.ThirdParty` |
| `InvoiceFlag.Nominal` |
| `InvoiceFlag.Export` |
| `InvoiceFlag.Summary` |
| `InvoiceFlag.SelfBilled` |

## Properties

| Property |
| --- |
| `value: InvoiceFlagValue` |
| `bit: number` The flag's bit within the invoice flag mask. |

## Types

### `InvoiceFlagValue`

```ts
type InvoiceFlagValue = 'ThirdParty' | 'Nominal' | 'Export' | 'Summary' | 'SelfBilled'
```

Variant names of `InvoiceFlag`, as returned by its `value`.
