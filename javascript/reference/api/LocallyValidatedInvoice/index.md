[All types](https://docs.fatoority.com/javascript/reference/api/)

# LocallyValidatedInvoice

Source: https://docs.fatoority.com/javascript/reference/api/LocallyValidatedInvoice/

A signed invoice that passed the local checks before issuance, with its evidence.

Only that validation creates one; it cannot be built from a report. It does not mean that ZATCA accepted or cleared the invoice, that the certificate is trusted or not revoked, or that no other invoice took the same chain position.

## Methods

### `invoice`

```ts
invoice(): SignedInvoice
```

The invoice that was checked, with exactly the same XML.

### `report`

```ts
report(): IssuanceReportData
```

The whole evidence, to store. Its outcome is always `Passed`.

### `warnings`

```ts
warnings(): readonly ZatcaFindingData[]
```

Every warning: those of the profile report, then those about the certificate.
