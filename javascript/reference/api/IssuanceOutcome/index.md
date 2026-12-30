[All types](https://docs.fatoority.com/javascript/reference/api/)

# IssuanceOutcome

Source: https://docs.fatoority.com/javascript/reference/api/IssuanceOutcome/

How the checks before issuance ended.

## Values

| Value | Meaning |
| --- | --- |
| `IssuanceOutcome.Incomplete` | Validation stopped before every check was complete, so nothing is established: the invoice is neither passed nor rejected. |
| `IssuanceOutcome.Passed` | Every check completed and none found an error. |
| `IssuanceOutcome.Rejected` | The checks ran and at least one found an error. |

## Properties

| Property |
| --- |
| `value: IssuanceOutcomeValue` |

## Types

### `IssuanceOutcomeValue`

```ts
type IssuanceOutcomeValue = 'Incomplete' | 'Passed' | 'Rejected'
```

Variant names of `IssuanceOutcome`, as returned by its `value`.
