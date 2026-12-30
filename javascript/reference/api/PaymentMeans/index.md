[All types](https://docs.fatoority.com/javascript/reference/api/)

# PaymentMeans

Source: https://docs.fatoority.com/javascript/reference/api/PaymentMeans/

A payment method code with optional instructions and account.

## Create

### `create`

```ts
static create(code: string, instruction?: string | null): PaymentMeans
```

## Properties

| Property |
| --- |
| `instructionNotesLen: number` Deprecated: use `instructionNotes()`. |
| `code: string` |
| `instructionNote: string \| null` |
| `hasAccount: boolean` |
| `accountIdentifier: string \| null` |
| `paymentTerms: string \| null` |

## Methods

### `withInstructionNote`

```ts
withInstructionNote(value: string): PaymentMeans
```

### `instructionNotes`

```ts
instructionNotes(): string[]
```

Notes, such as the reason for a credit note.

### `instructionNoteAt`

```ts
instructionNoteAt(index: number): string
```

Deprecated: use `instructionNotes()`.

### `withAccount`

```ts
withAccount(id?: string | null, terms?: string | null): PaymentMeans
```
