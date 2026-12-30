[All types](https://docs.fatoority.com/javascript/reference/api/)

# OriginalInvoiceRef

Source: https://docs.fatoority.com/javascript/reference/api/OriginalInvoiceRef/

A reference to an earlier invoice, for credit notes, debit notes and prepayments.

## Create

### `create`

```ts
static create(
    id: string,
    uuid?: string | null,
    date?: string | null,
    time?: string | null,
    typeCode?: string | null
): OriginalInvoiceRef
```

## Properties

| Property |
| --- |
| `issueTime: string \| null` |
| `documentTypeCode: string \| null` |
| `id: string` |
| `uuid: string \| null` |
| `issueDate: string \| null` |
