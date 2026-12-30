[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraInvoiceNote

Source: https://docs.fatoority.com/c/reference/api/FatooraInvoiceNote/

A note and its language.

```c
typedef struct FatooraInvoiceNote FatooraInvoiceNote
```

## Methods

### `fatoora_invoice_note_language_id`

```c
FatooraStatus fatoora_invoice_note_language_id(const FatooraInvoiceNote *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_note_language`

```c
FatooraStatus fatoora_invoice_note_language(const FatooraInvoiceNote *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_note_text`

```c
FatooraStatus fatoora_invoice_note_text(const FatooraInvoiceNote *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_note_free`

```c
void fatoora_invoice_note_free(FatooraInvoiceNote *self);
```

Free the handle. Accepts `NULL`.
