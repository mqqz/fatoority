[All types](https://docs.fatoority.com/javascript/reference/api/)

# VatCategory

Source: https://docs.fatoority.com/javascript/reference/api/VatCategory/

VAT category of a line, breakdown, or document-level adjustment.

## Values

| Value | Meaning |
| --- | --- |
| `VatCategory.Exempt` | UNCL5305 `E`. |
| `VatCategory.Standard` | UNCL5305 `S`. |
| `VatCategory.Zero` | UNCL5305 `Z`. |
| `VatCategory.OutOfScope` | UNCL5305 `O`. |

## Properties

| Property |
| --- |
| `value: VatCategoryValue` |

## Types

### `VatCategoryValue`

```ts
type VatCategoryValue = 'Exempt' | 'Standard' | 'Zero' | 'OutOfScope'
```

Variant names of `VatCategory`, as returned by its `value`.
