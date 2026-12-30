[All types](https://docs.fatoority.com/javascript/reference/api/)

# RenewalOutcome

Source: https://docs.fatoority.com/javascript/reference/api/RenewalOutcome/

What ZATCA returned for a renewal, discriminated by `kind`. Keep the current production credentials until you have the new ones.

With `ComplianceRequired`, the new certificate must pass the compliance checks first: send sample invoices with `credentials`, then exchange them through `requestProductionCsid`. With `Renewed`, `credentials` are ready to use.

```ts
type RenewalOutcome =
  | { readonly kind: 'ComplianceRequired'; readonly credentials: ComplianceCsid }
  | { readonly kind: 'Renewed'; readonly credentials: ProductionCsid }
```
