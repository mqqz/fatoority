[All types](https://docs.fatoority.com/javascript/reference/api/)

# Adjustment

Source: https://docs.fatoority.com/javascript/reference/api/Adjustment/

A discount or surcharge, as an amount or a percentage of a base.

## Create

### `amount`

```ts
static amount(value: string): Adjustment
```

### `percentOf`

```ts
static percentOf(base: string, percent: string): Adjustment
```

Create an adjustment of `percent` percent of `base`.

## Properties

| Property |
| --- |
| `value: string` |
| `baseAmount: string \| null` |
| `percentage: string \| null` |
| `reason: string \| null` |
| `reasonCode: string \| null` |

## Methods

### `suppliedAmount`

```ts
suppliedAmount(value: string): Adjustment
```

Return a copy with an explicit amount, checked against the percentage calculation.

### `withReason`

```ts
withReason(reason?: string | null, code?: string | null): Adjustment
```
