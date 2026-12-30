[All types](https://docs.fatoority.com/javascript/reference/api/)

# ClearanceStatus

Source: https://docs.fatoority.com/javascript/reference/api/ClearanceStatus/

`clearanceStatus` of a clearance response.

`Unknown` marks a value this binding version does not recognize; read the verbatim wire value with the matching `...Raw` property.

## Values

| Value | Meaning |
| --- | --- |
| `ClearanceStatus.Unknown` |  |
| `ClearanceStatus.Cleared` | Wire value `CLEARED`. |
| `ClearanceStatus.NotCleared` | Wire value `NOT_CLEARED`. |

## Properties

| Property |
| --- |
| `value: ClearanceStatusValue` |

## Types

### `ClearanceStatusValue`

```ts
type ClearanceStatusValue = 'Unknown' | 'Cleared' | 'NotCleared'
```

Variant names of `ClearanceStatus`, as returned by its `value`.
