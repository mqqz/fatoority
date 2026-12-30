[All types](https://docs.fatoority.com/javascript/reference/api/)

# IssuanceReport

Source: https://docs.fatoority.com/javascript/reference/api/IssuanceReport/

Everything one run of `SignedInvoice.validateForIssuance` established, whether it passed or not. This is the record to store.

## Properties

| Property | Description |
| --- | --- |
| `outcome: IssuanceOutcomeValue` | The verdict on the whole run. |
| `profileReport: ZatcaValidationReport` | The report of the ZATCA profile alone, as from `Xml.validateZatca`. It is not the verdict: it can be valid in a rejected run, when only the counter or the certificate is wrong. |
| `additionalFindings: readonly ZatcaFinding[]` | Findings of the checks that the profile does not have, about the counter and the certificate. |
