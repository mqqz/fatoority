[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraFinalizedInvoice

Source: https://docs.fatoority.com/c/reference/api/FatooraFinalizedInvoice/

A built, unsigned invoice with calculated totals.

```c
typedef struct FatooraFinalizedInvoice FatooraFinalizedInvoice
```

## Create

### `fatoora_finalized_invoice_from_xml`

```c
FatooraStatus fatoora_finalized_invoice_from_xml(const char *value,
    FatooraFinalizedInvoice **out,
    FatooraError **error);
```

### `fatoora_finalized_invoice_from_file`

```c
FatooraStatus fatoora_finalized_invoice_from_file(const char *value,
    FatooraFinalizedInvoice **out,
    FatooraError **error);
```

## Methods

### `fatoora_finalized_invoice_data`

```c
FatooraStatus fatoora_finalized_invoice_data(const FatooraFinalizedInvoice *self,
    FatooraInvoiceData **out,
    FatooraError **error);
```

### `fatoora_finalized_invoice_totals`

```c
FatooraStatus fatoora_finalized_invoice_totals(const FatooraFinalizedInvoice *self,
    FatooraInvoiceTotals **out,
    FatooraError **error);
```

### `fatoora_finalized_invoice_ensure_chain_position`

```c
FatooraStatus fatoora_finalized_invoice_ensure_chain_position(const FatooraFinalizedInvoice *self,
    const FatooraChainPosition *position,
    FatooraError **error);
```

Fail unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else is checked.

### `fatoora_finalized_invoice_compute_invoice_hash`

```c
FatooraStatus fatoora_finalized_invoice_compute_invoice_hash(const FatooraFinalizedInvoice *self,
    char **out,
    FatooraError **error);
```

The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does not change it. For an invoice read from XML, this is the hash of the XML written again, which can differ from the hash of the source text.

### `fatoora_finalized_invoice_hash`

```c
FatooraStatus fatoora_finalized_invoice_hash(const FatooraFinalizedInvoice *self,
    char **out,
    FatooraError **error);
```

Deprecated: renamed to `fatoora_finalized_invoice_compute_invoice_hash`.

### `fatoora_finalized_invoice_xml`

```c
FatooraStatus fatoora_finalized_invoice_xml(const FatooraFinalizedInvoice *self,
    char **out,
    FatooraError **error);
```

### `fatoora_finalized_invoice_begin_signing`

```c
FatooraStatus fatoora_finalized_invoice_begin_signing(const FatooraFinalizedInvoice *self,
    const FatooraCertificate *certificate,
    FatooraPendingInvoiceSignature **out,
    FatooraError **error);
```

### `fatoora_finalized_invoice_begin_signing_at`

```c
FatooraStatus fatoora_finalized_invoice_begin_signing_at(const FatooraFinalizedInvoice *self,
    const FatooraCertificate *certificate,
    const char *signing_time,
    FatooraPendingInvoiceSignature **out,
    FatooraError **error);
```

### `fatoora_finalized_invoice_free`

```c
void fatoora_finalized_invoice_free(FatooraFinalizedInvoice *self);
```

Free the handle. Accepts `NULL`.
