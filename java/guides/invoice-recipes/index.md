# Discounts, VAT and credit notes

Source: https://docs.fatoority.com/java/guides/invoice-recipes/

Each recipe changes a few lines of [the invoice you created](https://docs.fatoority.com/java/guides/invoice-creation/).

## Price per pack, with a line discount

SAR 100 buys a pack of 10. Selling 25 units with SAR 10 off costs SAR 240, plus
SAR 36 VAT.

```java
try (LineItemBuilder line = LineItemBuilder.create();
     Adjustment amount = Adjustment.amount(new BigDecimal("10"));
     Adjustment discount = amount.withReason("Volume discount", null)) {
    line.setItemName("Notebook");
    line.setInvoicedQuantity(new BigDecimal("25"));
    line.setInvoicedQuantityUnitCode("PCE");
    line.setItemNetPrice(new BigDecimal("100")); // SAR 100 for ...
    line.setItemPriceBaseQuantity(new BigDecimal("10")); // ... every 10 units
    line.setVatCategory(VatCategory.Standard);
    line.setVatRate(new BigDecimal("15"));
    line.addAllowance(discount);
    try (InvoiceLineItem item = line.build()) {
        builder.addItem(item);
    }
}
```

## Discount on the whole invoice

SAR 10 off a SAR 100 invoice leaves SAR 90, plus SAR 13.50 VAT. The buyer pays
SAR 103.50. A discount has its own VAT rate, because it lowers the taxable amount
of that rate.

```java
try (Adjustment amount = Adjustment.amount(new BigDecimal("10"));
     Adjustment discount = amount.withReason("Loyalty discount", null);
     TaxExemption none = TaxExemption.create()) { // The discount is standard-rated.
    builder.addAllowance(discount, VatCategory.Standard, new BigDecimal("15"), none);
}
```

Delivery fees and other surcharges work the same way, with
`InvoiceBuilder.addCharge`.

## Items with different VAT rates

SAR 100 at 15% and SAR 50 at 0% gives SAR 15 VAT. The buyer pays SAR 165. Give
each item its own category; the totals per rate are calculated for you.

```java
builder.addLineItem("Medicine", new BigDecimal("1"), "PCE", new BigDecimal("50"),
    new BigDecimal("0"), VatCategory.Zero);
try (TaxExemption exemption =
         TaxExemption.create("VATEX-SA-35", "Medicines and medical equipment")) {
    builder.addTaxExemption(VatCategory.Zero, new BigDecimal("0"), exemption);
}
```

The totals have the taxable amount and the VAT of each category and rate:

```java
try (InvoiceTotals totals = invoice.totals()) {
    for (VatBreakdownData group : totals.getVatBreakdown())
        System.out.println(group.getCategory() + " " + group.getRate() + "%: "
            + group.getTaxableAmount() + " + " + group.getTaxAmount() + " VAT");
}
```

Zero-rated and exempt items usually need a reason code. The local
[validation](https://docs.fatoority.com/java/guides/validation/) tells you when one is missing.

## Credit note

A credit note names the invoice it corrects and says why. Amounts stay positive.
It needs its own ID, UUID, counter and previous hash, and a payment means code like any invoice.

```java
try (OriginalInvoiceRef original = OriginalInvoiceRef.create("INV-1001");
     InvoiceBuilder builder = InvoiceBuilder.newWithReference(
         InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified,
         original, "Return of goods")) {
    // Set the header, seller and lines as before, then build.
```

A debit note is the same with the debit-note type.

## Deduct a prepayment

The buyer already paid SAR 23 in advance (SAR 20 plus SAR 3 VAT), so SAR 92 is
left to pay. The prepayment invoice appears as an extra line with a zero price.

```java
try (OriginalInvoiceRef original = OriginalInvoiceRef.create("PRE-1001",
         "b2a43c49-3aab-4e3b-9d67-0da45a5e33cc", "2026-10-25", "09:00:00Z");
     TaxExemption none = TaxExemption.create();
     VatBreakdown paid = VatBreakdown.create(VatCategory.Standard, new BigDecimal("15"),
         new BigDecimal("20"), new BigDecimal("3"), none);
     InvoiceLineItem advance = InvoiceLineItem.prepayment("Advance payment", original, paid)) {
    builder.addItem(advance);
}
```

`InvoiceLineItem.prepayment` marks the line with `386`, the code for a prepayment invoice. ZATCA requires the
ID, issue date and issue time of that invoice.

- If there are several advances, add one line for each. The prepaid amount is the sum of what they state,
  so you do not set it. If you do set it with `setPrepaidAmount`, it must be equal to that sum.
- If an advance has more than one VAT rate, add the others to the line with `withTaxSubtotal`.
  Start with a VAT category that this invoice also sells, or the ZATCA check gives a warning
  such as `BR-Z-01`.
- State the VAT amount as the advance invoice does. A [small rounding difference](https://docs.fatoority.com/java/reference/numbers/#calculated-and-supplied-values)
  is allowed. An amount that does not fit the rate, or VAT in a category other than standard, fails
  when you build the invoice.

## Next

- [Sign the invoice](https://docs.fatoority.com/java/guides/invoice-signing/)
- [How amounts are rounded](https://docs.fatoority.com/java/reference/numbers/)
- [Every field you can set](https://docs.fatoority.com/java/reference/invoice-model/), such as purchase orders, delivery dates and notes
