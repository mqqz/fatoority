[All types](https://docs.fatoority.com/javascript/reference/api/)

# ValidationLayer

Source: https://docs.fatoority.com/javascript/reference/api/ValidationLayer/

The validation layer that produced a finding.

`Unknown` marks a layer this binding version does not recognize.

## Values

| Value | Meaning |
| --- | --- |
| `ValidationLayer.Unknown` |  |
| `ValidationLayer.FieldChecks` | Builder/model field checks. |
| `ValidationLayer.Xsd` | UBL XML schema (XSD) validation. |
| `ValidationLayer.BusinessRules` | CEN EN 16931 and KSA business rules. |
| `ValidationLayer.Signature` | Cryptographic signature, digest and certificate checks. |
| `ValidationLayer.Qr` | QR payload consistency. |
| `ValidationLayer.PreviousInvoiceHash` | Previous invoice hash comparison. |
| `ValidationLayer.InvoiceCounter` | Invoice counter comparison, only before issuance. |
| `ValidationLayer.Certificate` | The signing certificate against the invoice, only before issuance. |

## Properties

| Property |
| --- |
| `value: ValidationLayerValue` |

## Types

### `ValidationLayerValue`

```ts
type ValidationLayerValue = 'Unknown' | 'FieldChecks' | 'Xsd' | 'BusinessRules' | 'Signature' | 'Qr' | 'PreviousInvoiceHash' | 'InvoiceCounter' | 'Certificate'
```

Variant names of `ValidationLayer`, as returned by its `value`.
