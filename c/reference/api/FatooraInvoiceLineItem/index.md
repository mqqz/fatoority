[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraInvoiceLineItem

Source: https://docs.fatoority.com/c/reference/api/FatooraInvoiceLineItem/

One invoice line with its calculated amounts.

```c
typedef struct FatooraInvoiceLineItem FatooraInvoiceLineItem
```

## Create

### `fatoora_invoice_line_item_prepayment`

```c
FatooraStatus fatoora_invoice_line_item_prepayment(const char *description,
    const FatooraOriginalInvoiceRef *reference,
    const FatooraVatBreakdown *paid,
    FatooraInvoiceLineItem **out,
    FatooraError **error);
```

Creates the line that deducts an invoice for an advance payment. ZATCA requires the ID, issue date and issue time of that invoice; its document type code is set to `386`. `paid` is the amount before VAT and the VAT that it states; a rate that it omits is stated as zero. The line itself is zero, and has the VAT category and rate of `paid`. If the advance invoice has more VAT categories or rates, start with one that this invoice also sells, and add the others as further tax subtotals of the line. Building the invoice adds up the prepaid amount.

### `fatoora_invoice_line_item_new`

```c
FatooraStatus fatoora_invoice_line_item_new(const char *description,
    const char *quantity,
    const char *unit_code,
    const char *unit_price,
    const char *rate,
    FatooraVatCategory category,
    FatooraInvoiceLineItem **out,
    FatooraError **error);
```

## Methods

### `fatoora_invoice_line_item_item_gross_price`

```c
FatooraStatus fatoora_invoice_line_item_item_gross_price(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_item_price_discount`

```c
FatooraStatus fatoora_invoice_line_item_item_price_discount(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_item_price_base_quantity`

```c
FatooraStatus fatoora_invoice_line_item_item_price_base_quantity(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_item_price_base_quantity_unit_code`

```c
FatooraStatus fatoora_invoice_line_item_item_price_base_quantity_unit_code(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_adjustments_len`

```c
FatooraStatus fatoora_invoice_line_item_adjustments_len(const FatooraInvoiceLineItem *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `allowances()` or `charges()`.

### `fatoora_invoice_line_item_adjustment`

```c
FatooraStatus fatoora_invoice_line_item_adjustment(const FatooraInvoiceLineItem *self,
    size_t index,
    FatooraAdjustment **out,
    FatooraError **error);
```

Deprecated: use `allowances()` or `charges()`.

### `fatoora_invoice_line_item_adjustment_kind`

```c
FatooraStatus fatoora_invoice_line_item_adjustment_kind(const FatooraInvoiceLineItem *self,
    size_t index,
    FatooraAdjustmentKind *out,
    FatooraError **error);
```

Deprecated: use `allowances()` or `charges()`.

### `fatoora_invoice_line_item_item_seller_identifier`

```c
FatooraStatus fatoora_invoice_line_item_item_seller_identifier(const FatooraInvoiceLineItem *self,
    FatooraOtherId **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_item_buyer_identifier`

```c
FatooraStatus fatoora_invoice_line_item_item_buyer_identifier(const FatooraInvoiceLineItem *self,
    FatooraOtherId **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_item_standard_identifier`

```c
FatooraStatus fatoora_invoice_line_item_item_standard_identifier(const FatooraInvoiceLineItem *self,
    FatooraOtherId **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_with_document_reference`

```c
FatooraStatus fatoora_invoice_line_item_with_document_reference(const FatooraInvoiceLineItem *self,
    const FatooraOriginalInvoiceRef *reference,
    FatooraInvoiceLineItem **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_with_tax_subtotal`

```c
FatooraStatus fatoora_invoice_line_item_with_tax_subtotal(const FatooraInvoiceLineItem *self,
    const FatooraVatBreakdown *subtotal,
    FatooraInvoiceLineItem **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_document_references_len`

```c
FatooraStatus fatoora_invoice_line_item_document_references_len(const FatooraInvoiceLineItem *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `documentReferences()`.

### `fatoora_invoice_line_item_document_reference`

```c
FatooraStatus fatoora_invoice_line_item_document_reference(const FatooraInvoiceLineItem *self,
    size_t index,
    FatooraOriginalInvoiceRef **out,
    FatooraError **error);
```

Deprecated: use `documentReferences()`.

### `fatoora_invoice_line_item_tax_subtotals_len`

```c
FatooraStatus fatoora_invoice_line_item_tax_subtotals_len(const FatooraInvoiceLineItem *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `taxSubtotals()`.

### `fatoora_invoice_line_item_tax_subtotal`

```c
FatooraStatus fatoora_invoice_line_item_tax_subtotal(const FatooraInvoiceLineItem *self,
    size_t index,
    FatooraVatBreakdown **out,
    FatooraError **error);
```

Deprecated: use `taxSubtotals()`.

### `fatoora_invoice_line_item_with_metadata`

```c
FatooraStatus fatoora_invoice_line_item_with_metadata(const FatooraInvoiceLineItem *self,
    const char *id,
    const FatooraTaxExemption *exemption,
    FatooraInvoiceLineItem **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_id`

```c
FatooraStatus fatoora_invoice_line_item_id(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_exemption`

```c
FatooraStatus fatoora_invoice_line_item_exemption(const FatooraInvoiceLineItem *self,
    FatooraTaxExemption **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_description`

```c
FatooraStatus fatoora_invoice_line_item_description(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_unit_code`

```c
FatooraStatus fatoora_invoice_line_item_unit_code(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_quantity`

```c
FatooraStatus fatoora_invoice_line_item_quantity(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_unit_price`

```c
FatooraStatus fatoora_invoice_line_item_unit_price(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_total_amount`

```c
FatooraStatus fatoora_invoice_line_item_total_amount(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_vat_rate`

```c
FatooraStatus fatoora_invoice_line_item_vat_rate(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_vat_amount`

```c
FatooraStatus fatoora_invoice_line_item_vat_amount(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_has_vat_rate`

```c
FatooraStatus fatoora_invoice_line_item_has_vat_rate(const FatooraInvoiceLineItem *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_has_tax_total`

```c
FatooraStatus fatoora_invoice_line_item_has_tax_total(const FatooraInvoiceLineItem *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_has_gross_amount`

```c
FatooraStatus fatoora_invoice_line_item_has_gross_amount(const FatooraInvoiceLineItem *self,
    bool *out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_gross_amount`

```c
FatooraStatus fatoora_invoice_line_item_gross_amount(const FatooraInvoiceLineItem *self,
    char **out,
    FatooraError **error);
```

The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML.

### `fatoora_invoice_line_item_vat_category`

```c
FatooraStatus fatoora_invoice_line_item_vat_category(const FatooraInvoiceLineItem *self,
    FatooraVatCategory *out,
    FatooraError **error);
```

### `fatoora_invoice_line_item_free`

```c
void fatoora_invoice_line_item_free(FatooraInvoiceLineItem *self);
```

Free the handle. Accepts `NULL`.
