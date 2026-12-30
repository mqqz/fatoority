[All types](https://docs.fatoority.com/python/reference/api/)

# LineItemBuilder

Source: https://docs.fatoority.com/python/reference/api/LineItemBuilder/

Builds one line item for `InvoiceBuilder.add_item`-style use; setters chain.

## Constructor

### `LineItemBuilder`

```python
LineItemBuilder()
```

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `build`

```python
build() -> InvoiceLineItem
```

### `set_item_name`

```python
set_item_name(value: str) -> LineItemBuilder
```

### `set_invoiced_quantity_unit_code`

```python
set_invoiced_quantity_unit_code(value: str) -> LineItemBuilder
```

### `set_item_price_base_quantity_unit_code`

```python
set_item_price_base_quantity_unit_code(value: str) -> LineItemBuilder
```

### `set_id`

```python
set_id(value: str) -> LineItemBuilder
```

### `set_invoiced_quantity`

```python
set_invoiced_quantity(value: Decimal | str | int) -> LineItemBuilder
```

### `set_item_net_price`

```python
set_item_net_price(value: Decimal | str | int) -> LineItemBuilder
```

### `set_item_gross_price`

```python
set_item_gross_price(value: Decimal | str | int) -> LineItemBuilder
```

### `set_item_price_discount`

```python
set_item_price_discount(value: Decimal | str | int) -> LineItemBuilder
```

### `set_item_price_base_quantity`

```python
set_item_price_base_quantity(value: Decimal | str | int) -> LineItemBuilder
```

### `set_tax_total_present`

```python
set_tax_total_present(present: bool) -> LineItemBuilder
```

### `set_gross_amount_present`

```python
set_gross_amount_present(present: bool) -> LineItemBuilder
```

### `set_line_net_amount`

```python
set_line_net_amount(value: Decimal | str | int) -> LineItemBuilder
```

### `set_line_vat_amount`

```python
set_line_vat_amount(value: Decimal | str | int) -> LineItemBuilder
```

### `set_line_amount_with_vat`

```python
set_line_amount_with_vat(value: Decimal | str | int) -> LineItemBuilder
```

### `set_vat_rate`

```python
set_vat_rate(value: Decimal | str | int) -> LineItemBuilder
```

### `set_vat_category`

```python
set_vat_category(value: VatCategory) -> LineItemBuilder
```

### `set_exemption`

```python
set_exemption(value: TaxExemption) -> LineItemBuilder
```

### `add_allowance`

```python
add_allowance(value: Adjustment) -> LineItemBuilder
```

Add a line allowance; its VAT category and rate are the line's.

### `add_charge`

```python
add_charge(value: Adjustment) -> LineItemBuilder
```

Add a line charge; its VAT category and rate are the line's.

### `add_document_reference`

```python
add_document_reference(value: OriginalInvoiceRef) -> LineItemBuilder
```

### `add_tax_subtotal`

```python
add_tax_subtotal(value: VatBreakdown) -> LineItemBuilder
```

### `set_item_seller_identifier`

```python
set_item_seller_identifier(
    value: Union[str, Identifier],
    scheme: Optional[str]=None
) -> LineItemBuilder
```

### `set_item_buyer_identifier`

```python
set_item_buyer_identifier(
    value: Union[str, Identifier],
    scheme: Optional[str]=None
) -> LineItemBuilder
```

### `set_item_standard_identifier`

```python
set_item_standard_identifier(
    value: Union[str, Identifier],
    scheme: Optional[str]=None
) -> LineItemBuilder
```
