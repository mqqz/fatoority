[All types](https://docs.fatoority.com/javascript/reference/api/)

# ZatcaFindingLocation

Source: https://docs.fatoority.com/javascript/reference/api/ZatcaFindingLocation/

Where a finding points, discriminated by `kind`.

```ts
type ZatcaFindingLocation =
  | { readonly kind: 'Field' | 'XPath'; readonly path: string | null }
  | { readonly kind: 'Xml'; readonly line: number | null; readonly column: number | null }
  | { readonly kind: 'Unknown' }
```
