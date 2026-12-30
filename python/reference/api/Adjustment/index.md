[All types](https://docs.fatoority.com/python/reference/api/)

# Adjustment

Source: https://docs.fatoority.com/python/reference/api/Adjustment/

An allowance or charge, on the document or on a line.

Give a fixed `amount`, or use `percent_of` for a percentage of a base amount. `reason`/`reason_code` describe it. The other fields apply to document-level entries: `charge` (`False` for an allowance), the VAT `category` and `rate` (or `omitted_rate=True` for an out-of-scope entry without a rate), the `exemption` and the number of identical `cac:TaxCategory` elements (`tax_category_count`). `InvoiceBuilder.add_allowance`/`add_charge` take the category and rate as arguments instead; values read from an invoice carry all fields (line adjustments report their line's category and rate).

## Constructor

### `Adjustment`

```python
Adjustment(
    amount: Decimal,
    reason: Optional[str] = None,
    reason_code: Optional[str] = None,
    base_amount: Optional[Decimal] = None,
    percentage: Optional[Decimal] = None,
    charge: bool = False,
    category: Optional[VatCategory] = None,
    rate: Optional[Decimal] = None,
    exemption: TaxExemption = TaxExemption(),
    tax_category_count: int = 1,
    omitted_rate: bool = False
)
```

## Create

### `percent_of`

```python
percent_of(
    base: Decimal | str | int,
    percent: Decimal | str | int,
    **fields: Any
) -> Adjustment
```

`percent` percent of `base`, for example `Adjustment.percent_of(250, 10)`.

The amount is calculated as the core does; pass `amount=` to supply it instead (it must then match). Other keyword arguments set the remaining fields.

## Properties

| Property |
| --- |
| `amount: Decimal` |
| `reason: Optional[str]` |
| `reason_code: Optional[str]` |
| `base_amount: Optional[Decimal]` |
| `percentage: Optional[Decimal]` |
| `charge: bool` |
| `category: Optional[VatCategory]` |
| `rate: Optional[Decimal]` |
| `exemption: TaxExemption` |
| `tax_category_count: int` |
| `omitted_rate: bool` |

## Methods

### `with_reason`

```python
with_reason(reason: Optional[str]=None, code: Optional[str]=None) -> Adjustment
```

Return a copy with the reason text and/or reason code set.
