[All types](https://docs.fatoority.com/javascript/reference/api/)

# Party

Source: https://docs.fatoority.com/javascript/reference/api/Party/

A seller or buyer.

## Properties

| Property |
| --- |
| `identifiersLen: number` Deprecated: use `identifiers()`. |
| `name: string` |

## Methods

### `identifiers`

```ts
identifiers(): OtherId[]
```

Identifiers other than the VAT number.

### `identifier`

```ts
identifier(index: number): OtherId
```

Deprecated: use `identifiers()`.

### `address`

```ts
address(): Address | null
```

### `vatId`

```ts
vatId(): VatId | null
```

### `otherId`

```ts
otherId(): OtherId | null
```
