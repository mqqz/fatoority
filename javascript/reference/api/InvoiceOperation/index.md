[All types](https://docs.fatoority.com/javascript/reference/api/)

# InvoiceOperation

Source: https://docs.fatoority.com/javascript/reference/api/InvoiceOperation/

The kind of invoice request a response answers, which decides how to read it.

## Values

| Value | Meaning |
| --- | --- |
| `InvoiceOperation.Reporting` | Reporting of a simplified invoice. |
| `InvoiceOperation.Clearance` | Clearance of a standard invoice. |
| `InvoiceOperation.Compliance` | A compliance check. |
| `InvoiceOperation.StandardReporting` | Reporting of a standard invoice while ZATCA has disabled clearance. Unlike for a simplified invoice, HTTP 409 is an error. |

## Properties

| Property |
| --- |
| `value: InvoiceOperationValue` |

## Types

### `InvoiceOperationValue`

```ts
type InvoiceOperationValue = 'Reporting' | 'Clearance' | 'Compliance' | 'StandardReporting'
```

Variant names of `InvoiceOperation`, as returned by its `value`.
