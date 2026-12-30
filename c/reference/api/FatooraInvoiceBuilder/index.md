[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraInvoiceBuilder

Source: https://docs.fatoority.com/c/reference/api/FatooraInvoiceBuilder/

Collects invoice fields and lines, then calculates totals and VAT when you build.

```c
typedef struct FatooraInvoiceBuilder FatooraInvoiceBuilder
```

## Create

### `fatoora_invoice_builder_new_with_reference`

```c
FatooraStatus fatoora_invoice_builder_new_with_reference(FatooraInvoiceTypeKind kind,
    FatooraInvoiceSubType subtype,
    const FatooraOriginalInvoiceRef *reference,
    const char *reason,
    FatooraInvoiceBuilder **out,
    FatooraError **error);
```

Construct a credit or debit note with a complete billing reference.

### `fatoora_invoice_builder_new`

```c
FatooraStatus fatoora_invoice_builder_new(const FatooraInvoiceOptions *options,
    FatooraInvoiceBuilder **out,
    FatooraError **error);
```

## Methods

### `fatoora_invoice_builder_add_seller_identifier`

```c
FatooraStatus fatoora_invoice_builder_add_seller_identifier(FatooraInvoiceBuilder *self,
    const char *value,
    const char *scheme,
    FatooraError **error);
```

Add another identifier to the seller that is set.

It belongs to that seller: setting the seller again replaces it too. Fails if no seller is set yet.

### `fatoora_invoice_builder_add_buyer_identifier`

```c
FatooraStatus fatoora_invoice_builder_add_buyer_identifier(FatooraInvoiceBuilder *self,
    const char *value,
    const char *scheme,
    FatooraError **error);
```

Add another identifier to the buyer that is set.

It belongs to that buyer: setting the buyer again replaces it too. Fails if no buyer is set yet.

### `fatoora_invoice_builder_add_vat_breakdown`

```c
FatooraStatus fatoora_invoice_builder_add_vat_breakdown(FatooraInvoiceBuilder *self,
    const FatooraVatBreakdown *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_add_payment_means`

```c
FatooraStatus fatoora_invoice_builder_add_payment_means(FatooraInvoiceBuilder *self,
    const FatooraPaymentMeans *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_add_note`

```c
FatooraStatus fatoora_invoice_builder_add_note(FatooraInvoiceBuilder *self,
    const char *language,
    const char *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_add_allowance`

```c
FatooraStatus fatoora_invoice_builder_add_allowance(FatooraInvoiceBuilder *self,
    const FatooraAdjustment *value,
    FatooraVatCategory category,
    const char *rate,
    const FatooraTaxExemption *exemption,
    FatooraError **error);
```

Append a document-level allowance (discount).

### `fatoora_invoice_builder_add_charge`

```c
FatooraStatus fatoora_invoice_builder_add_charge(FatooraInvoiceBuilder *self,
    const FatooraAdjustment *value,
    FatooraVatCategory category,
    const char *rate,
    const FatooraTaxExemption *exemption,
    FatooraError **error);
```

Append a document-level charge.

### `fatoora_invoice_builder_set_buyer_without_address`

```c
FatooraStatus fatoora_invoice_builder_set_buyer_without_address(FatooraInvoiceBuilder *self,
    const char *name,
    const char *vat_id,
    const char *other_id,
    const char *scheme,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_payment_instruction`

```c
FatooraStatus fatoora_invoice_builder_set_payment_instruction(FatooraInvoiceBuilder *self,
    const char *instruction,
    FatooraError **error);
```

Sets the reason for a credit or debit note: the first note of every payment means, as ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the first payment means. The payment means can be added before or after this call, and their own notes follow. If a payment means already starts with the same text, it is not repeated there. Replaces the note of an earlier call and the reason given to the constructor, but no note of a payment means.

### `fatoora_invoice_builder_set_prepaid_amount`

```c
FatooraStatus fatoora_invoice_builder_set_prepaid_amount(FatooraInvoiceBuilder *self,
    const char *amount,
    FatooraError **error);
```

Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment lines: building adds up what they state. An amount that is set, also zero, must be equal to that sum.

### `fatoora_invoice_builder_set_payable_rounding_amount`

```c
FatooraStatus fatoora_invoice_builder_set_payable_rounding_amount(FatooraInvoiceBuilder *self,
    const char *amount,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_delivery`

```c
FatooraStatus fatoora_invoice_builder_set_delivery(FatooraInvoiceBuilder *self,
    const char *actual,
    const char *latest,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_tax_currency`

```c
FatooraStatus fatoora_invoice_builder_set_tax_currency(FatooraInvoiceBuilder *self,
    const char *currency,
    const char *amount,
    FatooraError **error);
```

### `fatoora_invoice_builder_add_tax_exemption`

```c
FatooraStatus fatoora_invoice_builder_add_tax_exemption(FatooraInvoiceBuilder *self,
    FatooraVatCategory category,
    const char *rate,
    const FatooraTaxExemption *exemption,
    FatooraError **error);
```

### `fatoora_invoice_builder_add_adjustment`

```c
FatooraStatus fatoora_invoice_builder_add_adjustment(FatooraInvoiceBuilder *self,
    const FatooraAllowanceCharge *adjustment,
    FatooraError **error);
```

### `fatoora_invoice_builder_add_item`

```c
FatooraStatus fatoora_invoice_builder_add_item(FatooraInvoiceBuilder *self,
    const FatooraInvoiceLineItem *item,
    FatooraError **error);
```

### `fatoora_invoice_builder_add_billing_reference`

```c
FatooraStatus fatoora_invoice_builder_add_billing_reference(FatooraInvoiceBuilder *self,
    const FatooraOriginalInvoiceRef *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_purchase_order_id`

```c
FatooraStatus fatoora_invoice_builder_set_purchase_order_id(FatooraInvoiceBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_contract_id`

```c
FatooraStatus fatoora_invoice_builder_set_contract_id(FatooraInvoiceBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_id`

```c
FatooraStatus fatoora_invoice_builder_set_id(FatooraInvoiceBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_uuid`

```c
FatooraStatus fatoora_invoice_builder_set_uuid(FatooraInvoiceBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_issue_datetime`

```c
FatooraStatus fatoora_invoice_builder_set_issue_datetime(FatooraInvoiceBuilder *self,
    const char *value,
    FatooraError **error);
```

Set the time of issue. The invoice states a `Date` in Riyadh time, and its milliseconds are dropped, not rounded. A string is Riyadh time, such as `2026-03-01T00:30:00`, which can also end with `+03:00`, or UTC, such as `2026-02-28T21:30:00Z`.

### `fatoora_invoice_builder_set_currency`

```c
FatooraStatus fatoora_invoice_builder_set_currency(FatooraInvoiceBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_previous_invoice_hash`

```c
FatooraStatus fatoora_invoice_builder_set_previous_invoice_hash(FatooraInvoiceBuilder *self,
    const char *value,
    FatooraError **error);
```

Sets the hash of the invoice issued before this one, in Base64. It is not a checksum of the previous XML file, and the builder does not check it.

### `fatoora_invoice_builder_set_invoice_counter`

```c
FatooraStatus fatoora_invoice_builder_set_invoice_counter(FatooraInvoiceBuilder *self,
    uint64_t value,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_chain_position`

```c
FatooraStatus fatoora_invoice_builder_set_chain_position(FatooraInvoiceBuilder *self,
    const FatooraChainPosition *value,
    FatooraError **error);
```

Set the invoice counter and the previous invoice hash together.

Building fails if either was also set on its own to another value.

### `fatoora_invoice_builder_set_vat_category`

```c
FatooraStatus fatoora_invoice_builder_set_vat_category(FatooraInvoiceBuilder *self,
    FatooraVatCategory value,
    FatooraError **error);
```

Deprecated: Remove the call. It has no effect: every line has its own VAT category.

### `fatoora_invoice_builder_set_flags`

```c
FatooraStatus fatoora_invoice_builder_set_flags(FatooraInvoiceBuilder *self,
    int32_t value,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_seller`

```c
FatooraStatus fatoora_invoice_builder_set_seller(FatooraInvoiceBuilder *self,
    const FatooraPartyOptions *options,
    FatooraError **error);
```

### `fatoora_invoice_builder_set_buyer`

```c
FatooraStatus fatoora_invoice_builder_set_buyer(FatooraInvoiceBuilder *self,
    const FatooraPartyOptions *options,
    FatooraError **error);
```

### `fatoora_invoice_builder_add_line_item`

```c
FatooraStatus fatoora_invoice_builder_add_line_item(FatooraInvoiceBuilder *self,
    const FatooraLineItemOptions *options,
    FatooraError **error);
```

### `fatoora_invoice_builder_build`

```c
FatooraStatus fatoora_invoice_builder_build(FatooraInvoiceBuilder *self,
    FatooraFinalizedInvoice **out,
    FatooraError **error);
```

### `fatoora_invoice_builder_free`

```c
void fatoora_invoice_builder_free(FatooraInvoiceBuilder *self);
```

Free the handle. Accepts `NULL`.
