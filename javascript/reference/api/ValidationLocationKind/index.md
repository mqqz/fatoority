[All types](https://docs.fatoority.com/javascript/reference/api/)

# ValidationLocationKind

Source: https://docs.fatoority.com/javascript/reference/api/ValidationLocationKind/

Which kind of location a finding carries.

`Unknown` marks a location kind this binding version does not recognize.

## Values

| Value | Meaning |
| --- | --- |
| `ValidationLocationKind.Unknown` |  |
| `ValidationLocationKind.Field` | A model field path such as `line_items[0].quantity`; see `location_path`. |
| `ValidationLocationKind.XPath` | A namespace-independent XPath; see `location_path`. |
| `ValidationLocationKind.Xml` | One-based XML source coordinates; see `location_line`/`location_column`. |

## Properties

| Property |
| --- |
| `value: ValidationLocationKindValue` |

## Types

### `ValidationLocationKindValue`

```ts
type ValidationLocationKindValue = 'Unknown' | 'Field' | 'XPath' | 'Xml'
```

Variant names of `ValidationLocationKind`, as returned by its `value`.
