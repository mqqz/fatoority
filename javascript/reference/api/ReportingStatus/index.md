[All types](https://docs.fatoority.com/javascript/reference/api/)

# ReportingStatus

Source: https://docs.fatoority.com/javascript/reference/api/ReportingStatus/

`reportingStatus` of a reporting response.

`Unknown` marks a value this binding version does not recognize; read the verbatim wire value with the matching `...Raw` property.

## Values

| Value | Meaning |
| --- | --- |
| `ReportingStatus.Unknown` |  |
| `ReportingStatus.Reported` | Wire value `REPORTED`. |
| `ReportingStatus.NotReported` | Wire value `NOT_REPORTED`. |

## Properties

| Property |
| --- |
| `value: ReportingStatusValue` |

## Types

### `ReportingStatusValue`

```ts
type ReportingStatusValue = 'Unknown' | 'Reported' | 'NotReported'
```

Variant names of `ReportingStatus`, as returned by its `value`.
