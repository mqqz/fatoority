# Discounts, VAT and credit notes

Source: https://docs.fatoority.com/rust/guides/invoice-recipes/

Each recipe changes a few lines of [the invoice you created](https://docs.fatoority.com/rust/guides/invoice-creation/).

## Price per pack, with a line discount

SAR 100 buys a pack of 10. Selling 25 units with SAR 10 off costs SAR 240, plus
SAR 36 VAT.

```rust
let item = LineItem::builder()
    .item_name("Notebook")
    .invoiced_quantity(25.into())
    .invoiced_quantity_unit_code("PCE")
    .item_net_price(100.into()) // SAR 100 for ...
    .item_price_base_quantity(10.into()) // ... every 10 units
    .vat_category(VatCategory::Standard)
    .vat_rate(15.into())
    .allowance(
        Adjustment::amount(10.into()).with_reason("Volume discount"),
    )
    .build()?;
```

## Discount on the whole invoice

SAR 10 off a SAR 100 invoice leaves SAR 90, plus SAR 13.50 VAT. The buyer pays
SAR 103.50. A discount has its own VAT rate, because it lowers the taxable amount
of that rate.

```rust
let builder = builder.allowance(DocumentAdjustment::new(
    Adjustment::amount(10.into()).with_reason("Loyalty discount"),
    VatCategory::Standard,
    15.into(),
));
```

Delivery fees and other surcharges work the same way, with
`.charge(...)`.

## Items with different VAT rates

SAR 100 at 15% and SAR 50 at 0% gives SAR 15 VAT. The buyer pays SAR 165. Give
each item its own category; the totals per rate are calculated for you.

```rust
let medicine = LineItem::new(
    "Medicine",
    1.into(),
    "PCE",
    50.into(),
    0.into(),
    VatCategory::Zero,
)?;
let builder = builder.line_item(medicine).tax_exemption(
    VatCategory::Zero,
    0.into(),
    TaxExemption::default()
        .with_reason_code("VATEX-SA-35")
        .with_reason("Medicines and medical equipment"),
);
```

The totals have the taxable amount and the VAT of each category and rate:

```rust
for group in invoice.totals().vat_breakdown() {
    println!(
        "{:?} {}%: {} + {} VAT",
        group.category(),
        group.rate(),
        group.taxable_amount(),
        group.tax_amount()
    );
}
```

Zero-rated and exempt items usually need a reason code. The local
[validation](https://docs.fatoority.com/rust/guides/validation/) tells you when one is missing.

## Credit note

A credit note names the invoice it corrects and says why. Amounts stay positive.
It needs its own ID, UUID, counter and previous hash, and a payment means code like any invoice.

```rust
let kind = InvoiceType::CreditNote(InvoiceSubType::Simplified);
let builder =
    new_invoice(kind)? // A new ID, UUID, time and chain position.
        .billing_reference(OriginalInvoiceRef::new("INV-1001"))
        .payment_instruction("Return of goods");
```

A debit note is the same with the debit-note type.

## Deduct a prepayment

The buyer already paid SAR 23 in advance (SAR 20 plus SAR 3 VAT), so SAR 92 is
left to pay. The prepayment invoice appears as an extra line with a zero price.

```rust
let original = OriginalInvoiceRef::new("PRE-1001")
    .with_uuid("b2a43c49-3aab-4e3b-9d67-0da45a5e33cc".parse()?)
    .with_issue_date("2026-10-25".parse()?)
    .with_issue_time("09:00:00Z".parse()?);
let paid = VatBreakdown::new(
    VatCategory::Standard,
    15.into(),
    20.into(),
    3.into(),
)?;
let advance = LineItem::prepayment("Advance payment", original, paid)?;
let builder = builder.line_item(advance);
```

`LineItem::prepayment` marks the line with `386`, the code for a prepayment invoice. ZATCA requires the
ID, issue date and issue time of that invoice.

- If there are several advances, add one line for each. The prepaid amount is the sum of what they state,
  so you do not set it. If you do set it with `prepaid_amount`, it must be equal to that sum.
- If an advance has more than one VAT rate, add the others to the line with `tax_subtotal`.
  Start with a VAT category that this invoice also sells, or the ZATCA check gives a warning
  such as `BR-Z-01`.
- State the VAT amount as the advance invoice does. A [small rounding difference](https://docs.fatoority.com/rust/reference/numbers/#calculated-and-supplied-values)
  is allowed. An amount that does not fit the rate, or VAT in a category other than standard, fails
  when you build the invoice.

## Next

- [Sign the invoice](https://docs.fatoority.com/rust/guides/invoice-signing/)
- [How amounts are rounded](https://docs.fatoority.com/rust/reference/numbers/)
- [Every field you can set](https://docs.fatoority.com/rust/reference/invoice-model/), such as purchase orders, delivery dates and notes
