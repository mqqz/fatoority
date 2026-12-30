# Discounts, VAT and credit notes

Source: https://docs.fatoority.com/c/guides/invoice-recipes/

Each recipe changes a few lines of [the invoice you created](https://docs.fatoority.com/c/guides/invoice-creation/).

## Price per pack, with a line discount

SAR 100 buys a pack of 10. Selling 25 units with SAR 10 off costs SAR 240, plus
SAR 36 VAT.

```c
static FatooraStatus add_pack_line(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraLineItemBuilder *line = NULL;
    FatooraAdjustment *amount = NULL, *discount = NULL;
    FatooraInvoiceLineItem *item = NULL;
    FatooraStatus status = FATOORA_OK;
    TRY(fatoora_line_item_builder_new(&line, error));
    TRY(fatoora_line_item_builder_set_item_name(line, "Notebook", error));
    TRY(fatoora_line_item_builder_set_invoiced_quantity(line, "25", error));
    TRY(fatoora_line_item_builder_set_invoiced_quantity_unit_code(line, "PCE", error));
    TRY(fatoora_line_item_builder_set_item_net_price(line, "100", error)); /* SAR 100 for ... */
    TRY(fatoora_line_item_builder_set_item_price_base_quantity(line, "10", error)); /* ... every 10 units */
    TRY(fatoora_line_item_builder_set_vat_category(line, FATOORA_VAT_STANDARD, error));
    TRY(fatoora_line_item_builder_set_vat_rate(line, "15", error));
    TRY(fatoora_adjustment_amount("10", &amount, error));
    TRY(fatoora_adjustment_with_reason(amount, "Volume discount", NULL, &discount, error));
    TRY(fatoora_line_item_builder_add_allowance(line, discount, error));
    TRY(fatoora_line_item_builder_build(line, &item, error));
    TRY(fatoora_invoice_builder_add_item(builder, item, error));
cleanup:
    fatoora_invoice_line_item_free(item);
    fatoora_adjustment_free(discount);
    fatoora_adjustment_free(amount);
    fatoora_line_item_builder_free(line);
    return status;
}
```

## Discount on the whole invoice

SAR 10 off a SAR 100 invoice leaves SAR 90, plus SAR 13.50 VAT. The buyer pays
SAR 103.50. A discount has its own VAT rate, because it lowers the taxable amount
of that rate.

```c
static FatooraStatus add_discount(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraAdjustment *amount = NULL, *discount = NULL;
    FatooraTaxExemption *none = NULL; /* The discount is standard-rated. */
    FatooraStatus status = FATOORA_OK;
    TRY(fatoora_adjustment_amount("10", &amount, error));
    TRY(fatoora_adjustment_with_reason(amount, "Loyalty discount", NULL, &discount, error));
    TRY(fatoora_tax_exemption_new(NULL, NULL, &none, error));
    TRY(fatoora_invoice_builder_add_allowance(builder, discount, FATOORA_VAT_STANDARD, "15", none, error));
cleanup:
    fatoora_tax_exemption_free(none);
    fatoora_adjustment_free(discount);
    fatoora_adjustment_free(amount);
    return status;
}
```

Delivery fees and other surcharges work the same way, with
`fatoora_invoice_builder_add_charge`.

## Items with different VAT rates

SAR 100 at 15% and SAR 50 at 0% gives SAR 15 VAT. The buyer pays SAR 165. Give
each item its own category; the totals per rate are calculated for you.

```c
static FatooraStatus add_medicine(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraTaxExemption *exemption = NULL;
    FatooraStatus status = FATOORA_OK;
    FatooraLineItemOptions medicine = {
        .description = "Medicine", .quantity = "1", .unit_code = "PCE",
        .unit_price = "50", .vat_rate = "0", .category = FATOORA_VAT_ZERO
    };
    TRY(fatoora_invoice_builder_add_line_item(builder, &medicine, error));
    TRY(fatoora_tax_exemption_new("VATEX-SA-35", "Medicines and medical equipment", &exemption, error));
    TRY(fatoora_invoice_builder_add_tax_exemption(builder, FATOORA_VAT_ZERO, "0", exemption, error));
cleanup:
    fatoora_tax_exemption_free(exemption);
    return status;
}
```

The totals have the taxable amount and the VAT of each category and rate:

```c
size_t count = 0;
FatooraVatBreakdown *group = NULL;
FatooraVatCategory category;
char *rate = NULL, *taxable = NULL, *vat = NULL;
TRY(fatoora_invoice_totals_vat_breakdown_len(totals, &count, &error));
for (size_t i = 0; i < count; i++) {
    TRY(fatoora_invoice_totals_vat_breakdown(totals, i, &group, &error));
    TRY(fatoora_vat_breakdown_category(group, &category, &error));
    TRY(fatoora_vat_breakdown_rate(group, &rate, &error));
    TRY(fatoora_vat_breakdown_taxable_amount(group, &taxable, &error));
    TRY(fatoora_vat_breakdown_tax_amount(group, &vat, &error));
    printf("%s %s%%: %s + %s VAT\n",
           category == FATOORA_VAT_STANDARD ? "Standard" : "Other",
           rate, taxable, vat);
    fatoora_string_free(vat);
    fatoora_string_free(taxable);
    fatoora_string_free(rate);
    fatoora_vat_breakdown_free(group);
    group = NULL;
    rate = taxable = vat = NULL;
}
/* Free these four after `cleanup:` too, for a call that fails. NULL is fine. */
```

Zero-rated and exempt items usually need a reason code. The local
[validation](https://docs.fatoority.com/c/guides/validation/) tells you when one is missing.

## Credit note

A credit note names the invoice it corrects and says why. Amounts stay positive.
It needs its own ID, UUID, counter and previous hash, and a payment means code like any invoice.

```c
FatooraInvoiceOptions options = {
    .kind = FATOORA_CREDIT_NOTE, .subtype = FATOORA_SIMPLIFIED,
    .original_id = "INV-1001", .reason = "Return of goods"
};
```

A debit note is the same with the debit-note type.

## Deduct a prepayment

The buyer already paid SAR 23 in advance (SAR 20 plus SAR 3 VAT), so SAR 92 is
left to pay. The prepayment invoice appears as an extra line with a zero price.

```c
static FatooraStatus add_advance(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraInvoiceLineItem *advance = NULL;
    FatooraOriginalInvoiceRef *original = NULL;
    FatooraTaxExemption *none = NULL;
    FatooraVatBreakdown *paid = NULL;
    FatooraStatus status = FATOORA_OK;
    TRY(fatoora_original_invoice_ref_new("PRE-1001", "b2a43c49-3aab-4e3b-9d67-0da45a5e33cc",
        "2026-10-25", "09:00:00Z", NULL, &original, error));
    TRY(fatoora_tax_exemption_new(NULL, NULL, &none, error));
    TRY(fatoora_vat_breakdown_new(FATOORA_VAT_STANDARD, "15", "20", "3", none, &paid, error));
    TRY(fatoora_invoice_line_item_prepayment("Advance payment", original, paid, &advance, error));
    TRY(fatoora_invoice_builder_add_item(builder, advance, error));
cleanup:
    fatoora_vat_breakdown_free(paid);
    fatoora_tax_exemption_free(none);
    fatoora_original_invoice_ref_free(original);
    fatoora_invoice_line_item_free(advance);
    return status;
}
```

`fatoora_invoice_line_item_prepayment` marks the line with `386`, the code for a prepayment invoice. ZATCA requires the
ID, issue date and issue time of that invoice.

- If there are several advances, add one line for each. The prepaid amount is the sum of what they state,
  so you do not set it. If you do set it with `fatoora_invoice_builder_set_prepaid_amount`, it must be equal to that sum.
- If an advance has more than one VAT rate, add the others to the line with `fatoora_invoice_line_item_with_tax_subtotal`.
  Start with a VAT category that this invoice also sells, or the ZATCA check gives a warning
  such as `BR-Z-01`.
- State the VAT amount as the advance invoice does. A [small rounding difference](https://docs.fatoority.com/c/reference/numbers/#calculated-and-supplied-values)
  is allowed. An amount that does not fit the rate, or VAT in a category other than standard, fails
  when you build the invoice.

## Next

- [Sign the invoice](https://docs.fatoority.com/c/guides/invoice-signing/)
- [How amounts are rounded](https://docs.fatoority.com/c/reference/numbers/)
- [Every field you can set](https://docs.fatoority.com/c/reference/invoice-model/), such as purchase orders, delivery dates and notes
