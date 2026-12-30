[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraLocallyValidatedInvoice

Source: https://docs.fatoority.com/c/reference/api/FatooraLocallyValidatedInvoice/

A signed invoice that passed the strict local check before issuance.

```c
typedef struct FatooraLocallyValidatedInvoice FatooraLocallyValidatedInvoice
```

## Methods

### `fatoora_locally_validated_invoice_invoice`

```c
FatooraStatus fatoora_locally_validated_invoice_invoice(const FatooraLocallyValidatedInvoice *self,
    FatooraSignedInvoice **out,
    FatooraError **error);
```

The invoice that was checked, with exactly the same XML.

### `fatoora_locally_validated_invoice_report`

```c
FatooraStatus fatoora_locally_validated_invoice_report(const FatooraLocallyValidatedInvoice *self,
    FatooraIssuanceReport **out,
    FatooraError **error);
```

The whole evidence, to store. Its outcome is always `Passed`.

### `fatoora_locally_validated_invoice_warnings_len`

```c
FatooraStatus fatoora_locally_validated_invoice_warnings_len(const FatooraLocallyValidatedInvoice *self,
    size_t *out,
    FatooraError **error);
```

### `fatoora_locally_validated_invoice_warning`

```c
FatooraStatus fatoora_locally_validated_invoice_warning(const FatooraLocallyValidatedInvoice *self,
    size_t index,
    FatooraZatcaFinding **out,
    FatooraError **error);
```

### `fatoora_locally_validated_invoice_free`

```c
void fatoora_locally_validated_invoice_free(FatooraLocallyValidatedInvoice *self);
```

Free the handle. Accepts `NULL`.
