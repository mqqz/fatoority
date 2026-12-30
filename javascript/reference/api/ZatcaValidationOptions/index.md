[All types](https://docs.fatoority.com/javascript/reference/api/)

# ZatcaValidationOptions

Source: https://docs.fatoority.com/javascript/reference/api/ZatcaValidationOptions/

Context for the local ZATCA checks.

## Properties

| Property | Description |
| --- | --- |
| `previousInvoiceHash?: string \| null` | Hash of the preceding invoice; without it the chain stage is incomplete. |
| `evaluatedAt?: string \| Date \| null` | Instant for time-dependent rules; defaults to the host clock. |
