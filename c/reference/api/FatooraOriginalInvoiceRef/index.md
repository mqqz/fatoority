[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraOriginalInvoiceRef

Source: https://docs.fatoority.com/c/reference/api/FatooraOriginalInvoiceRef/

A reference to an earlier invoice, for credit notes, debit notes and prepayments.

```c
typedef struct FatooraOriginalInvoiceRef FatooraOriginalInvoiceRef
```

## Create

### `fatoora_original_invoice_ref_new`

```c
FatooraStatus fatoora_original_invoice_ref_new(const char *id,
    const char *uuid,
    const char *date,
    const char *time,
    const char *type_code,
    FatooraOriginalInvoiceRef **out,
    FatooraError **error);
```

## Methods

### `fatoora_original_invoice_ref_issue_time`

```c
FatooraStatus fatoora_original_invoice_ref_issue_time(const FatooraOriginalInvoiceRef *self,
    char **out,
    FatooraError **error);
```

### `fatoora_original_invoice_ref_document_type_code`

```c
FatooraStatus fatoora_original_invoice_ref_document_type_code(const FatooraOriginalInvoiceRef *self,
    char **out,
    FatooraError **error);
```

### `fatoora_original_invoice_ref_id`

```c
FatooraStatus fatoora_original_invoice_ref_id(const FatooraOriginalInvoiceRef *self,
    char **out,
    FatooraError **error);
```

### `fatoora_original_invoice_ref_uuid`

```c
FatooraStatus fatoora_original_invoice_ref_uuid(const FatooraOriginalInvoiceRef *self,
    char **out,
    FatooraError **error);
```

### `fatoora_original_invoice_ref_issue_date`

```c
FatooraStatus fatoora_original_invoice_ref_issue_date(const FatooraOriginalInvoiceRef *self,
    char **out,
    FatooraError **error);
```

### `fatoora_original_invoice_ref_free`

```c
void fatoora_original_invoice_ref_free(FatooraOriginalInvoiceRef *self);
```

Free the handle. Accepts `NULL`.
