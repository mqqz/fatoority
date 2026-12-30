[All types](https://docs.fatoority.com/javascript/reference/api/)

# ZatcaStage

Source: https://docs.fatoority.com/javascript/reference/api/ZatcaStage/

A stage of the local ZATCA validation profile.

`Unknown` marks a stage this binding version does not recognize.

## Values

| Value | Meaning |
| --- | --- |
| `ZatcaStage.Unknown` |  |
| `ZatcaStage.Xsd` | UBL XML schema (XSD) validation. |
| `ZatcaStage.Cen` | CEN EN 16931 business rules. |
| `ZatcaStage.Ksa` | ZATCA KSA-specific business rules. |
| `ZatcaStage.Signature` | Cryptographic signature, digest and certificate checks. |
| `ZatcaStage.Qr` | QR payload consistency checks. |
| `ZatcaStage.PreviousInvoiceHash` | Comparison of the embedded previous invoice hash with the supplied one. |

## Properties

| Property |
| --- |
| `value: ZatcaStageValue` |

## Types

### `ZatcaStageValue`

```ts
type ZatcaStageValue = 'Unknown' | 'Xsd' | 'Cen' | 'Ksa' | 'Signature' | 'Qr' | 'PreviousInvoiceHash'
```

Variant names of `ZatcaStage`, as returned by its `value`.
