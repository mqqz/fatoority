[All types](https://docs.fatoority.com/python/reference/api/)

# InvoiceBuilder

Source: https://docs.fatoority.com/python/reference/api/InvoiceBuilder/

Builds an invoice. Setters return the builder, so calls chain.

Pass the header fields as keyword arguments, use the setters, or mix both:

```python
invoice = (InvoiceBuilder(InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
                          id="INV-1", uuid=uuid4(), issue_datetime=now,
                          currency="SAR", chain_position=ChainPosition.first())
           .set_seller(Party("Acme", address, vat_id="399999999900003"))
           .add_line_item("Item", 1, "PCE", 100, 15, VatCategory.STANDARD)
           .build())
```

`seller=` and `buyer=` take a `Party` (see `set_seller`/`set_buyer`). `vat_category=` is deprecated and has no effect: every line has its own.

## Constructor

### `InvoiceBuilder`

```python
InvoiceBuilder(
    invoice_type: InvoiceTypeKind,
    invoice_subtype: InvoiceSubType,
    *,
    id: Optional[str]=None,
    uuid: Optional[UUID | str]=None,
    issue_datetime: Optional[datetime | str]=None,
    currency: Optional[str]=None,
    previous_invoice_hash: Optional[str]=None,
    invoice_counter: Optional[int]=None,
    vat_category: Optional[VatCategory]=None,
    flags: Optional[Union[int, InvoiceFlag]]=None,
    original_invoice: Optional[OriginalInvoiceRef]=None,
    original_invoice_reason: Optional[str]=None,
    seller: Optional[Party]=None,
    buyer: Optional[Party]=None,
    chain_position: Optional[ChainPosition]=None
)
```

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `set_id`

```python
set_id(invoice_id: str) -> InvoiceBuilder
```

### `set_uuid`

```python
set_uuid(uuid: UUID | str) -> InvoiceBuilder
```

### `set_issue_datetime`

```python
set_issue_datetime(issue_datetime: datetime | str) -> InvoiceBuilder
```

Accepts a timezone-aware `datetime`, which is written in Riyadh time, or text.

Text is `YYYY-MM-DDTHH:MM:SS` in Riyadh time, or with a final `Z` in UTC. Between 00:00 and 03:00 in Riyadh, the UTC date is the day before, which can be in another tax period. Riyadh time can also end with `+03:00`; another offset is an error.

### `set_currency`

```python
set_currency(currency_code: str) -> InvoiceBuilder
```

### `set_previous_invoice_hash`

```python
set_previous_invoice_hash(previous_invoice_hash: str) -> InvoiceBuilder
```

Set the base64 hash of the invoice issued before this one.

Take it from that invoice's `invoice_hash`. It is not a checksum of the XML file, and the builder does not check it.

### `set_invoice_counter`

```python
set_invoice_counter(invoice_counter: int) -> InvoiceBuilder
```

### `set_chain_position`

```python
set_chain_position(chain_position: ChainPosition) -> InvoiceBuilder
```

Set the invoice counter and the previous invoice hash together.

Building fails if either was also set on its own to another value.

### `set_vat_category`

```python
set_vat_category(vat_category: VatCategory) -> InvoiceBuilder
```

Deprecated: has no effect, because every line has its own VAT category.

### `set_flags`

```python
set_flags(flags: Union[int, InvoiceFlag]) -> InvoiceBuilder
```

### `set_delivery`

```python
set_delivery(
    actual: Optional[date | str]=None,
    latest: Optional[date | str]=None
) -> InvoiceBuilder
```

### `set_tax_currency`

```python
set_tax_currency(currency: str, amount: Decimal | str | int) -> InvoiceBuilder
```

### `set_payment_instruction`

```python
set_payment_instruction(instruction: str) -> InvoiceBuilder
```

Set the reason for a credit or debit note: the first note of every payment means.

ZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the first payment means.

The payment means can be added before or after this call, and their own notes follow. If a payment means already starts with the same text, it is not repeated there. Replaces the note of an earlier call and `original_invoice_reason`, but no note of a payment means.

### `set_prepaid_amount`

```python
set_prepaid_amount(amount: Decimal | str | int) -> InvoiceBuilder
```

Sets the prepaid amount, which reduces the amount to pay. Not needed with prepayment lines: building adds up what they state. An amount that is set, also zero, must be equal to that sum.

### `set_payable_rounding_amount`

```python
set_payable_rounding_amount(amount: Decimal | str | int) -> InvoiceBuilder
```

### `set_purchase_order_id`

```python
set_purchase_order_id(value: str) -> InvoiceBuilder
```

### `set_contract_id`

```python
set_contract_id(value: str) -> InvoiceBuilder
```

### `add_note`

```python
add_note(text: str, *, language: Optional[str]=None) -> InvoiceBuilder
```

### `add_billing_reference`

```python
add_billing_reference(value: OriginalInvoiceRef) -> InvoiceBuilder
```

### `add_payment_means`

```python
add_payment_means(value: PaymentMeans) -> InvoiceBuilder
```

### `set_seller`

```python
set_seller(
    name: Union[str, Party],
    *,
    vat_id: Optional[str]=None,
    address: Optional[Address]=None,
    country_code: Optional[str]=None,
    city: Optional[str]=None,
    street: Optional[str]=None,
    building_number: Optional[str]=None,
    postal_code: Optional[str]=None,
    additional_street: Optional[str]=None,
    additional_number: Optional[str]=None,
    district: Optional[str]=None,
    province: Optional[str]=None,
    other_id: Optional[str]=None,
    other_id_scheme: Optional[str]=None
) -> InvoiceBuilder
```

Set the seller from a `Party` (with an address and VAT ID), or from `name`, `vat_id=` and `address=Address(...)` or the address fields.

### `set_buyer`

```python
set_buyer(
    name: Union[str, Party],
    *,
    address: Optional[Address]=None,
    country_code: Optional[str]=None,
    city: Optional[str]=None,
    street: Optional[str]=None,
    building_number: Optional[str]=None,
    postal_code: Optional[str]=None,
    vat_id: Optional[str]=None,
    other_id: Optional[str]=None,
    other_id_scheme: Optional[str]=None,
    additional_street: Optional[str]=None,
    additional_number: Optional[str]=None,
    district: Optional[str]=None,
    province: Optional[str]=None
) -> InvoiceBuilder
```

Set the buyer from a `Party` (its address is optional), or from `name` and `address=Address(...)` or the address fields.

### `set_buyer_without_address`

```python
set_buyer_without_address(
    name: str,
    vat_id: Optional[str]=None,
    other_id: Optional[str]=None,
    scheme: Optional[str]=None
) -> InvoiceBuilder
```

### `add_seller_identifier`

```python
add_seller_identifier(
    value: Union[str, Identifier],
    scheme: Optional[str]=None
) -> InvoiceBuilder
```

Deprecated: give the seller its identifiers, `Party(..., identifiers=(...))`.

Adds an identifier to the seller that is set, and fails if none is.

### `add_buyer_identifier`

```python
add_buyer_identifier(
    value: Union[str, Identifier],
    scheme: Optional[str]=None
) -> InvoiceBuilder
```

Deprecated: give the buyer its identifiers, `Party(..., identifiers=(...))`.

Adds an identifier to the buyer that is set, and fails if none is.

### `add_line_item`

```python
add_line_item(
    description: str,
    quantity: Decimal | str | int,
    unit_code: str,
    unit_price: Decimal | str | int,
    vat_rate: Decimal | str | int,
    vat_category: VatCategory,
    *,
    id: Optional[str]=None,
    exemption: TaxExemption=TaxExemption(),
    document_references: tuple[OriginalInvoiceRef, ...]=(),
    tax_subtotals: tuple[VatBreakdown, ...]=()
) -> InvoiceBuilder
```

### `add_item`

```python
add_item(item: InvoiceLineItem) -> InvoiceBuilder
```

Add a line item. `total_amount` and `vat_amount` are calculated when `None`.

### `add_vat_breakdown`

```python
add_vat_breakdown(value: VatBreakdown) -> InvoiceBuilder
```

### `add_tax_exemption`

```python
add_tax_exemption(
    category: VatCategory,
    rate: Decimal | str | int,
    exemption: TaxExemption
) -> InvoiceBuilder
```

### `add_allowance`

```python
add_allowance(
    value: Adjustment,
    category: Optional[VatCategory]=None,
    rate: Optional[Decimal | str | int]=None,
    exemption: Optional[TaxExemption]=None
) -> InvoiceBuilder
```

Append a document-level allowance (discount) in `category` at `rate`.

`category`, `rate` and `exemption` default to the adjustment's own fields.

### `add_charge`

```python
add_charge(
    value: Adjustment,
    category: Optional[VatCategory]=None,
    rate: Optional[Decimal | str | int]=None,
    exemption: Optional[TaxExemption]=None
) -> InvoiceBuilder
```

Append a document-level charge in `category` at `rate`.

`category`, `rate` and `exemption` default to the adjustment's own fields.

### `add_adjustment`

```python
add_adjustment(adjustment: Adjustment) -> InvoiceBuilder
```

Append a document-level allowance or charge described entirely by `adjustment`: its `charge` flag, VAT `category` and `rate` (all required here), exemption, tax category count and omitted rate. Values read from `invoice.adjustments` round-trip through it unchanged.

### `build`

```python
build() -> FinalizedInvoice
```
