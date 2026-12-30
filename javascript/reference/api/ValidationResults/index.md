[All types](https://docs.fatoority.com/javascript/reference/api/)

# ValidationResults

Source: https://docs.fatoority.com/javascript/reference/api/ValidationResults/

The messages in a ZATCA response.

## Properties

| Property | Description |
| --- | --- |
| `status: ValidationStatus \| null` | The parsed overall status, or null when the response has none. |
| `statusRaw: string \| null` | The overall status exactly as ZATCA sent it, or null when absent. |
| `infoLen: number` | Deprecated: use `infos()`. |
| `warningLen: number` | Deprecated: use `warnings()`. |
| `errorLen: number` | Deprecated: use `errors()`. |

## Methods

### `infos`

```ts
infos(): ValidationMessage[]
```

Information that needs no action.

### `infoMessage`

```ts
infoMessage(index: number): ValidationMessage
```

Deprecated: use `infos()`.

### `warnings`

```ts
warnings(): ValidationMessage[]
```

Problems that did not make ZATCA reject the invoice.

### `warningMessage`

```ts
warningMessage(index: number): ValidationMessage
```

Deprecated: use `warnings()`.

### `errors`

```ts
errors(): ValidationMessage[]
```

Problems that made ZATCA reject the invoice.

### `errorMessage`

```ts
errorMessage(index: number): ValidationMessage
```

Deprecated: use `errors()`.
