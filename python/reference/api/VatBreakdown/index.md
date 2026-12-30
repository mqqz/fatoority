[All types](https://docs.fatoority.com/python/reference/api/)

# VatBreakdown

Source: https://docs.fatoority.com/python/reference/api/VatBreakdown/

Taxable amount and VAT for one category and rate.

## Constructor

### `VatBreakdown`

```python
VatBreakdown(
    category: VatCategory,
    rate: Decimal,
    taxable_amount: Decimal,
    tax_amount: Decimal,
    exemption: TaxExemption,
    omitted_rate: bool = False
)
```

## Properties

| Property |
| --- |
| `category: VatCategory` |
| `rate: Decimal` |
| `taxable_amount: Decimal` |
| `tax_amount: Decimal` |
| `exemption: TaxExemption` |
| `omitted_rate: bool` |
