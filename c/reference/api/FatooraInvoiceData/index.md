[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraInvoiceData

Source: https://docs.fatoority.com/c/reference/api/FatooraInvoiceData/

The fields of an invoice.

```c
typedef struct FatooraInvoiceData FatooraInvoiceData
```

## Methods

### `fatoora_invoice_data_issue_time`

```c
FatooraStatus fatoora_invoice_data_issue_time(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_issue_date`

```c
FatooraStatus fatoora_invoice_data_issue_date(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_payment_means_len`

```c
FatooraStatus fatoora_invoice_data_payment_means_len(const FatooraInvoiceData *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `paymentMeans()`.

### `fatoora_invoice_data_payment_means`

```c
FatooraStatus fatoora_invoice_data_payment_means(const FatooraInvoiceData *self,
    size_t index,
    FatooraPaymentMeans **out,
    FatooraError **error);
```

The means of payment, in order.

### `fatoora_invoice_data_purchase_order_id`

```c
FatooraStatus fatoora_invoice_data_purchase_order_id(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_contract_id`

```c
FatooraStatus fatoora_invoice_data_contract_id(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_payment_instruction`

```c
FatooraStatus fatoora_invoice_data_payment_instruction(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_actual_delivery_date`

```c
FatooraStatus fatoora_invoice_data_actual_delivery_date(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_latest_delivery_date`

```c
FatooraStatus fatoora_invoice_data_latest_delivery_date(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_tax_currency`

```c
FatooraStatus fatoora_invoice_data_tax_currency(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_tax_currency_amount`

```c
FatooraStatus fatoora_invoice_data_tax_currency_amount(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_adjustments_len`

```c
FatooraStatus fatoora_invoice_data_adjustments_len(const FatooraInvoiceData *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `adjustments()`.

### `fatoora_invoice_data_adjustment`

```c
FatooraStatus fatoora_invoice_data_adjustment(const FatooraInvoiceData *self,
    size_t index,
    FatooraAllowanceCharge **out,
    FatooraError **error);
```

Deprecated: use `adjustments()`.

### `fatoora_invoice_data_id`

```c
FatooraStatus fatoora_invoice_data_id(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_uuid`

```c
FatooraStatus fatoora_invoice_data_uuid(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_previous_invoice_hash`

```c
FatooraStatus fatoora_invoice_data_previous_invoice_hash(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_payment_means_code`

```c
FatooraStatus fatoora_invoice_data_payment_means_code(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_currency`

```c
FatooraStatus fatoora_invoice_data_currency(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_issue_datetime`

```c
FatooraStatus fatoora_invoice_data_issue_datetime(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

The issue time on the clock that the invoice states, as RFC 3339 text: `2026-03-01T00:30:00+03:00` for Riyadh time, or with a final `Z` for UTC. The builder takes this text, so a new invoice can state the same date and time. An imported time of 24:00:00 reads as 00:00:00 on the next day.

### `fatoora_invoice_data_invoice_level_charge`

```c
FatooraStatus fatoora_invoice_data_invoice_level_charge(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_invoice_level_discount`

```c
FatooraStatus fatoora_invoice_data_invoice_level_discount(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_allowance_reason`

```c
FatooraStatus fatoora_invoice_data_allowance_reason(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_invoice_counter`

```c
FatooraStatus fatoora_invoice_data_invoice_counter(const FatooraInvoiceData *self,
    uint64_t *out,
    FatooraError **error);
```

### `fatoora_invoice_data_vat_category`

```c
FatooraStatus fatoora_invoice_data_vat_category(const FatooraInvoiceData *self,
    FatooraVatCategory *out,
    FatooraError **error);
```

Deprecated: Read the VAT breakdown of the totals. This is only the category of the first line.

### `fatoora_invoice_data_flags`

```c
FatooraStatus fatoora_invoice_data_flags(const FatooraInvoiceData *self,
    uint8_t *out,
    FatooraError **error);
```

### `fatoora_invoice_data_invoice_type_kind`

```c
FatooraStatus fatoora_invoice_data_invoice_type_kind(const FatooraInvoiceData *self,
    FatooraInvoiceTypeKind *out,
    FatooraError **error);
```

### `fatoora_invoice_data_invoice_sub_type`

```c
FatooraStatus fatoora_invoice_data_invoice_sub_type(const FatooraInvoiceData *self,
    FatooraInvoiceSubType *out,
    FatooraError **error);
```

### `fatoora_invoice_data_seller`

```c
FatooraStatus fatoora_invoice_data_seller(const FatooraInvoiceData *self,
    FatooraParty **out,
    FatooraError **error);
```

### `fatoora_invoice_data_buyer`

```c
FatooraStatus fatoora_invoice_data_buyer(const FatooraInvoiceData *self,
    FatooraParty **out,
    FatooraError **error);
```

### `fatoora_invoice_data_note`

```c
FatooraStatus fatoora_invoice_data_note(const FatooraInvoiceData *self,
    FatooraInvoiceNote **out,
    FatooraError **error);
```

### `fatoora_invoice_data_line_items_len`

```c
FatooraStatus fatoora_invoice_data_line_items_len(const FatooraInvoiceData *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `lineItems()`.

### `fatoora_invoice_data_line_item`

```c
FatooraStatus fatoora_invoice_data_line_item(const FatooraInvoiceData *self,
    size_t index,
    FatooraInvoiceLineItem **out,
    FatooraError **error);
```

Deprecated: use `lineItems()`.

### `fatoora_invoice_data_original_invoice_ref`

```c
FatooraStatus fatoora_invoice_data_original_invoice_ref(const FatooraInvoiceData *self,
    FatooraOriginalInvoiceRef **out,
    FatooraError **error);
```

### `fatoora_invoice_data_original_invoice_reason`

```c
FatooraStatus fatoora_invoice_data_original_invoice_reason(const FatooraInvoiceData *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_data_notes_len`

```c
FatooraStatus fatoora_invoice_data_notes_len(const FatooraInvoiceData *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `notes()`.

### `fatoora_invoice_data_note_at`

```c
FatooraStatus fatoora_invoice_data_note_at(const FatooraInvoiceData *self,
    size_t index,
    FatooraInvoiceNote **out,
    FatooraError **error);
```

Deprecated: use `notes()`.

### `fatoora_invoice_data_billing_references_len`

```c
FatooraStatus fatoora_invoice_data_billing_references_len(const FatooraInvoiceData *self,
    size_t *out,
    FatooraError **error);
```

Deprecated: use `billingReferences()`.

### `fatoora_invoice_data_billing_reference`

```c
FatooraStatus fatoora_invoice_data_billing_reference(const FatooraInvoiceData *self,
    size_t index,
    FatooraOriginalInvoiceRef **out,
    FatooraError **error);
```

Deprecated: use `billingReferences()`.

### `fatoora_invoice_data_free`

```c
void fatoora_invoice_data_free(FatooraInvoiceData *self);
```

Free the handle. Accepts `NULL`.
