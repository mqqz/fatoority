[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraLineItemBuilder

Source: https://docs.fatoority.com/c/reference/api/FatooraLineItemBuilder/

Builds one line with price bases, gross prices, allowances or charges.

```c
typedef struct FatooraLineItemBuilder FatooraLineItemBuilder
```

## Create

### `fatoora_line_item_builder_new`

```c
FatooraStatus fatoora_line_item_builder_new(FatooraLineItemBuilder **out,
    FatooraError **error);
```

## Methods

### `fatoora_line_item_builder_set_tax_total_present`

```c
FatooraStatus fatoora_line_item_builder_set_tax_total_present(FatooraLineItemBuilder *self,
    bool present,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_gross_amount_present`

```c
FatooraStatus fatoora_line_item_builder_set_gross_amount_present(FatooraLineItemBuilder *self,
    bool present,
    FatooraError **error);
```

### `fatoora_line_item_builder_build`

```c
FatooraStatus fatoora_line_item_builder_build(FatooraLineItemBuilder *self,
    FatooraInvoiceLineItem **out,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_name`

```c
FatooraStatus fatoora_line_item_builder_set_item_name(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_invoiced_quantity_unit_code`

```c
FatooraStatus fatoora_line_item_builder_set_invoiced_quantity_unit_code(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_price_base_quantity_unit_code`

```c
FatooraStatus fatoora_line_item_builder_set_item_price_base_quantity_unit_code(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_id`

```c
FatooraStatus fatoora_line_item_builder_set_id(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_invoiced_quantity`

```c
FatooraStatus fatoora_line_item_builder_set_invoiced_quantity(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_net_price`

```c
FatooraStatus fatoora_line_item_builder_set_item_net_price(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_gross_price`

```c
FatooraStatus fatoora_line_item_builder_set_item_gross_price(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_price_discount`

```c
FatooraStatus fatoora_line_item_builder_set_item_price_discount(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_price_base_quantity`

```c
FatooraStatus fatoora_line_item_builder_set_item_price_base_quantity(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_line_net_amount`

```c
FatooraStatus fatoora_line_item_builder_set_line_net_amount(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_line_vat_amount`

```c
FatooraStatus fatoora_line_item_builder_set_line_vat_amount(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_line_amount_with_vat`

```c
FatooraStatus fatoora_line_item_builder_set_line_amount_with_vat(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_vat_rate`

```c
FatooraStatus fatoora_line_item_builder_set_vat_rate(FatooraLineItemBuilder *self,
    const char *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_vat_category`

```c
FatooraStatus fatoora_line_item_builder_set_vat_category(FatooraLineItemBuilder *self,
    FatooraVatCategory value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_exemption`

```c
FatooraStatus fatoora_line_item_builder_set_exemption(FatooraLineItemBuilder *self,
    const FatooraTaxExemption *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_add_allowance`

```c
FatooraStatus fatoora_line_item_builder_add_allowance(FatooraLineItemBuilder *self,
    const FatooraAdjustment *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_add_charge`

```c
FatooraStatus fatoora_line_item_builder_add_charge(FatooraLineItemBuilder *self,
    const FatooraAdjustment *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_add_document_reference`

```c
FatooraStatus fatoora_line_item_builder_add_document_reference(FatooraLineItemBuilder *self,
    const FatooraOriginalInvoiceRef *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_add_tax_subtotal`

```c
FatooraStatus fatoora_line_item_builder_add_tax_subtotal(FatooraLineItemBuilder *self,
    const FatooraVatBreakdown *value,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_seller_identifier`

```c
FatooraStatus fatoora_line_item_builder_set_item_seller_identifier(FatooraLineItemBuilder *self,
    const char *value,
    const char *scheme,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_buyer_identifier`

```c
FatooraStatus fatoora_line_item_builder_set_item_buyer_identifier(FatooraLineItemBuilder *self,
    const char *value,
    const char *scheme,
    FatooraError **error);
```

### `fatoora_line_item_builder_set_item_standard_identifier`

```c
FatooraStatus fatoora_line_item_builder_set_item_standard_identifier(FatooraLineItemBuilder *self,
    const char *value,
    const char *scheme,
    FatooraError **error);
```

### `fatoora_line_item_builder_free`

```c
void fatoora_line_item_builder_free(FatooraLineItemBuilder *self);
```

Free the handle. Accepts `NULL`.
