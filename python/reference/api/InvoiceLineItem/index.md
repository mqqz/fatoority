[All types](https://docs.fatoority.com/python/reference/api/)

# InvoiceLineItem

Source: https://docs.fatoority.com/python/reference/api/InvoiceLineItem/

A line item, as read from an invoice or added with `InvoiceBuilder.add_item`.

As input only `description`, `unit_code`, `quantity`, `unit_price`, `vat_rate` and `vat_category` are required: the line net amount (`total_amount`) and VAT (`vat_amount`) are calculated when omitted. A given `total_amount` must be within 0.01 of the calculation. A given `vat_amount` is kept and not compared, but it must be zero in a category other than standard. Values read from an invoice always carry them.

Pass the amounts and the rate by keyword: a `vat_rate` and a `vat_amount` in the wrong order are not noticed.

## Constructor

### `InvoiceLineItem`

```python
InvoiceLineItem(
    description: str,
    unit_code: str,
    quantity: Decimal,
    unit_price: Decimal,
    total_amount: Optional[Decimal] = None,
    vat_rate: Decimal = field(default=None),
    vat_amount: Optional[Decimal] = None,
    vat_category: VatCategory = field(default=None),
    id: Optional[str] = None,
    exemption: TaxExemption = TaxExemption(),
    document_references: tuple[OriginalInvoiceRef, ...] = (),
    tax_subtotals: tuple[VatBreakdown, ...] = (),
    item_price_base_quantity: Optional[Decimal] = None,
    item_price_base_quantity_unit_code: Optional[str] = None,
    item_gross_price: Optional[Decimal] = None,
    item_price_discount: Optional[Decimal] = None,
    adjustments: tuple[Adjustment, ...] = (),
    item_seller_identifier: Optional[Identifier] = None,
    item_buyer_identifier: Optional[Identifier] = None,
    item_standard_identifier: Optional[Identifier] = None,
    omitted_vat_rate: bool = False,
    omitted_tax_amount: bool = False,
    omitted_gross_amount: bool = False,
    gross_amount: Optional[Decimal] = field(default=None, init=False, compare=False)
)
```

## Create

### `prepayment`

```python
prepayment(
    description: str,
    reference: OriginalInvoiceRef,
    *paid: VatBreakdown
) -> InvoiceLineItem
```

The line that deducts an invoice for an advance payment.

ZATCA requires the ID, issue date and issue time of that invoice in `reference`. Its document type code is set to `386`. `paid` is the amount before VAT and the VAT that it states, one value for each of its VAT categories and rates. A rate that a value omits is stated as zero, because ZATCA requires it here. The line itself is zero and has the VAT category and rate of the first one, so start with a category that this invoice also sells.

`InvoiceBuilder.build` adds up the prepaid amount.

## Properties

| Property |
| --- |
| `description: str` |
| `unit_code: str` |
| `quantity: Decimal` |
| `unit_price: Decimal` |
| `total_amount: Optional[Decimal]` |
| `vat_rate: Decimal` |
| `vat_amount: Optional[Decimal]` |
| `vat_category: VatCategory` |
| `id: Optional[str]` |
| `exemption: TaxExemption` |
| `document_references: tuple[OriginalInvoiceRef, ...]` The documents this line refers to, such as a prepayment invoice. |
| `tax_subtotals: tuple[VatBreakdown, ...]` VAT subtotals of the line, used for prepayments. |
| `item_price_base_quantity: Optional[Decimal]` |
| `item_price_base_quantity_unit_code: Optional[str]` |
| `item_gross_price: Optional[Decimal]` |
| `item_price_discount: Optional[Decimal]` |
| `adjustments: tuple[Adjustment, ...]` |
| `item_seller_identifier: Optional[Identifier]` |
| `item_buyer_identifier: Optional[Identifier]` |
| `item_standard_identifier: Optional[Identifier]` |
| `omitted_vat_rate: bool` |
| `omitted_tax_amount: bool` |
| `omitted_gross_amount: bool` |
| `gross_amount: Optional[Decimal]` The line amount with VAT (KSA-12, `cbc:RoundingAmount`), as the XML states it: the total amount plus the VAT amount. Absent if the line leaves it out of the XML. |
