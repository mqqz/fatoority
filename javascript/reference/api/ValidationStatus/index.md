[All types](https://docs.fatoority.com/javascript/reference/api/)

# ValidationStatus

Source: https://docs.fatoority.com/javascript/reference/api/ValidationStatus/

Overall `validationResults.status`, or the `status` of one validation message.

`Unknown` marks a value this binding version does not recognize; read the verbatim wire value with the matching `...Raw` property.

## Values

| Value | Meaning |
| --- | --- |
| `ValidationStatus.Unknown` |  |
| `ValidationStatus.Pass` | Wire value `PASS`. |
| `ValidationStatus.Warning` | Wire value `WARNING`. |
| `ValidationStatus.Error` | Wire value `ERROR`. |

## Properties

| Property |
| --- |
| `value: ValidationStatusValue` |

## Types

### `ValidationStatusValue`

```ts
type ValidationStatusValue = 'Unknown' | 'Pass' | 'Warning' | 'Error'
```

Variant names of `ValidationStatus`, as returned by its `value`.
