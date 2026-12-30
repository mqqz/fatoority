[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraInvoiceTotals

Source: https://docs.fatoority.com/c/reference/api/FatooraInvoiceTotals/

The document totals.

```c
typedef struct FatooraInvoiceTotals FatooraInvoiceTotals
```

## Methods

### `fatoora_invoice_totals_vat_breakdown_len`

```c
FatooraStatus fatoora_invoice_totals_vat_breakdown_len(const FatooraInvoiceTotals *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `vatBreakdown()`.

### `fatoora_invoice_totals_vat_breakdown`

```c
FatooraStatus fatoora_invoice_totals_vat_breakdown(const FatooraInvoiceTotals *self,
    size_t index,
    FatooraVatBreakdown **out,
    FatooraError **error);
```

The VAT for each category and rate.

### `fatoora_invoice_totals_tax_inclusive`

```c
FatooraStatus fatoora_invoice_totals_tax_inclusive(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_tax_amount`

```c
FatooraStatus fatoora_invoice_totals_tax_amount(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_line_extension`

```c
FatooraStatus fatoora_invoice_totals_line_extension(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_allowance_total`

```c
FatooraStatus fatoora_invoice_totals_allowance_total(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_charge_total`

```c
FatooraStatus fatoora_invoice_totals_charge_total(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_taxable_amount`

```c
FatooraStatus fatoora_invoice_totals_taxable_amount(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_prepaid_amount`

```c
FatooraStatus fatoora_invoice_totals_prepaid_amount(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_payable_rounding_amount`

```c
FatooraStatus fatoora_invoice_totals_payable_rounding_amount(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_payable_amount`

```c
FatooraStatus fatoora_invoice_totals_payable_amount(const FatooraInvoiceTotals *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_totals_free`

```c
void fatoora_invoice_totals_free(FatooraInvoiceTotals *self);
```

Free the handle. Accepts `NULL`.
