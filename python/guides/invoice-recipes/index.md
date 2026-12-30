# Discounts, VAT and credit notes

Source: https://docs.fatoority.com/python/guides/invoice-recipes/

Each recipe changes a few lines of [the invoice you created](https://docs.fatoority.com/python/guides/invoice-creation/).

## Price per pack, with a line discount

SAR 100 buys a pack of 10. Selling 25 units with SAR 10 off costs SAR 240, plus
SAR 36 VAT.

```python
item = (
    LineItemBuilder()
    .set_item_name("Notebook")
    .set_invoiced_quantity("25")
    .set_invoiced_quantity_unit_code("PCE")
    .set_item_net_price("100")  # SAR 100 for ...
    .set_item_price_base_quantity("10")  # ... every 10 units
    .set_vat_category(VatCategory.STANDARD)
    .set_vat_rate("15")
    .add_allowance(Adjustment("10", reason="Volume discount"))
    .build()
)
builder.add_item(item)
```

## Discount on the whole invoice

SAR 10 off a SAR 100 invoice leaves SAR 90, plus SAR 13.50 VAT. The buyer pays
SAR 103.50. A discount has its own VAT rate, because it lowers the taxable amount
of that rate.

```python
builder.add_allowance(
    Adjustment("10", reason="Loyalty discount"), VatCategory.STANDARD, "15",
)
```

Delivery fees and other surcharges work the same way, with
`InvoiceBuilder.add_charge`.

## Items with different VAT rates

SAR 100 at 15% and SAR 50 at 0% gives SAR 15 VAT. The buyer pays SAR 165. Give
each item its own category; the totals per rate are calculated for you.

```python
builder.add_line_item("Medicine", "1", "PCE", "50", "0", VatCategory.ZERO)
builder.add_tax_exemption(
    VatCategory.ZERO, "0",
    TaxExemption("VATEX-SA-35", "Medicines and medical equipment"),
)
```

The totals have the taxable amount and the VAT of each category and rate:

```python
for group in invoice.vat_breakdown:
    print(f"{group.category.name} {group.rate}%: "
          f"{group.taxable_amount} + {group.tax_amount} VAT")
```

Zero-rated and exempt items usually need a reason code. The local
[validation](https://docs.fatoority.com/python/guides/validation/) tells you when one is missing.

## Credit note

A credit note names the invoice it corrects and says why. Amounts stay positive.
It needs its own ID, UUID, counter and previous hash, and a payment means code like any invoice.

```python
builder = InvoiceBuilder(
    InvoiceTypeKind.CREDIT_NOTE, InvoiceSubType.SIMPLIFIED,
    original_invoice=OriginalInvoiceRef("INV-1001"),
    original_invoice_reason="Return of goods",
    **header,  # A new ID, UUID, time and chain position.
)
```

A debit note is the same with the debit-note type.

## Deduct a prepayment

The buyer already paid SAR 23 in advance (SAR 20 plus SAR 3 VAT), so SAR 92 is
left to pay. The prepayment invoice appears as an extra line with a zero price.

```python
original = OriginalInvoiceRef(
    "PRE-1001", uuid="b2a43c49-3aab-4e3b-9d67-0da45a5e33cc",
    issue_date="2026-10-25", issue_time="09:00:00Z",
)
paid = VatBreakdown(VatCategory.STANDARD, "15", "20", "3", TaxExemption())
builder.add_item(InvoiceLineItem.prepayment("Advance payment", original, paid))
```

`InvoiceLineItem.prepayment` marks the line with `386`, the code for a prepayment invoice. ZATCA requires the
ID, issue date and issue time of that invoice.

- If there are several advances, add one line for each. The prepaid amount is the sum of what they state,
  so you do not set it. If you do set it with `set_prepaid_amount`, it must be equal to that sum.
- If an advance has more than one VAT rate, pass one `VatBreakdown` for each rate.
  Start with a VAT category that this invoice also sells, or the ZATCA check gives a warning
  such as `BR-Z-01`.
- State the VAT amount as the advance invoice does. A [small rounding difference](https://docs.fatoority.com/python/reference/numbers/#calculated-and-supplied-values)
  is allowed. An amount that does not fit the rate, or VAT in a category other than standard, fails
  when you build the invoice.

## Next

- [Sign the invoice](https://docs.fatoority.com/python/guides/invoice-signing/)
- [How amounts are rounded](https://docs.fatoority.com/python/reference/numbers/)
- [Every field you can set](https://docs.fatoority.com/python/reference/invoice-model/), such as purchase orders, delivery dates and notes
