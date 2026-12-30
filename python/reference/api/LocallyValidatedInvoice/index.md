[All types](https://docs.fatoority.com/python/reference/api/)

# LocallyValidatedInvoice

Source: https://docs.fatoority.com/python/reference/api/LocallyValidatedInvoice/

A signed invoice that passed `SignedInvoice.validate_for_issuance`, with its evidence.

Only that method creates one; it cannot be built from a report. It does not mean that ZATCA accepted or cleared the invoice, that the certificate is trusted or not revoked, or that no other invoice took the same chain position.

## Properties

| Property | Description |
| --- | --- |
| `invoice: SignedInvoice` | The invoice that was checked, with exactly the same XML. |
| `report: IssuanceReport` | The whole evidence, to store. Its outcome is always `IssuanceOutcome.PASSED`. |
| `warnings: 'tuple[ZatcaFinding, ...]'` | Every warning: those of the profile report, then those about the certificate. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.
