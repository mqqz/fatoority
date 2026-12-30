[All types](https://docs.fatoority.com/javascript/reference/api/)

# IssuanceValidationError

Source: https://docs.fatoority.com/javascript/reference/api/IssuanceValidationError/

Thrown by `SignedInvoice.validateForIssuance` when a check found an error.

```ts
class IssuanceValidationError extends ValidationError
```

## Constructor

### `IssuanceValidationError`

```ts
new IssuanceValidationError(
    message: string,
    options: FatooraErrorOptions & Pick<IssuanceValidationError, 'findings' | 'report'>
)
```

## Properties

| Property | Description |
| --- | --- |
| `findings: readonly ZatcaFinding[]` | Every finding, errors and warnings: those of the profile report, then those of the checks that it does not cover. |
| `report: IssuanceReport` | The report of the whole run, with the outcome `Rejected`. Store this one. |
