[All types](https://docs.fatoority.com/javascript/reference/api/)

# Severity

Source: https://docs.fatoority.com/javascript/reference/api/Severity/

Severity of a validation finding.

## Values

| Value | Meaning |
| --- | --- |
| `Severity.Warning` | Reported but does not make the document invalid. |
| `Severity.Error` | Makes the document invalid. |

## Properties

| Property |
| --- |
| `value: SeverityValue` |

## Types

### `SeverityValue`

```ts
type SeverityValue = 'Warning' | 'Error'
```

Variant names of `Severity`, as returned by its `value`.
