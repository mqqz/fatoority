---
title: "ZATCA Credit Notes, Discounts and VAT{{ in_language }}"
description: Short {{ language }} recipes for pack prices, invoice discounts, mixed VAT, credit notes and prepayments on Saudi e-invoices.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Discounts, VAT and credit notes

Each recipe changes a few lines of [the invoice you created](invoice-creation.md).

## Price per pack, with a line discount

SAR 100 buys a pack of 10. Selling 25 units with SAR 10 off costs SAR 240, plus
SAR 36 VAT.

{{ recipe("price-per-pack") }}

## Discount on the whole invoice

SAR 10 off a SAR 100 invoice leaves SAR 90, plus SAR 13.50 VAT. The buyer pays
SAR 103.50. A discount has its own VAT rate, because it lowers the taxable amount
of that rate.

{{ recipe("document-discount") }}

Delivery fees and other surcharges work the same way, with
{% if slug == "rust" %}`.charge(...)`{% else %}{{ api("InvoiceBuilder.add_charge") }}{% endif %}.

## Items with different VAT rates { #vat-breakdown }

SAR 100 at 15% and SAR 50 at 0% gives SAR 15 VAT. The buyer pays SAR 165. Give
each item its own category; the totals per rate are calculated for you.

{{ recipe("mixed-vat") }}

The totals have the taxable amount and the VAT of each category and rate:

=== "Rust"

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

=== "Python"

    ```python
    for group in invoice.vat_breakdown:
        print(f"{group.category.name} {group.rate}%: "
              f"{group.taxable_amount} + {group.tax_amount} VAT")
    ```

=== "JavaScript"

    ```javascript
    for (const group of invoice.totals().vatBreakdown()) {
      console.log(
        `${group.category.value} ${group.rate}%: ` +
        `${group.taxableAmount} + ${group.taxAmount} VAT`,
      );
    }
    ```

=== "C#"

    ```csharp
    using var totals = invoice.Totals();
    foreach (var group in totals.VatBreakdowns)
        Console.WriteLine($"{group.Category} {group.Rate}%: " +
            $"{group.TaxableAmount} + {group.TaxAmount} VAT");
    ```

=== "Kotlin"

    ```kotlin
    invoice.totals().use { totals ->
        for (group in totals.vatBreakdown)
            println("${group.category} ${group.rate}%: " +
                "${group.taxableAmount} + ${group.taxAmount} VAT")
    }
    ```

=== "Java"

    ```java
    try (InvoiceTotals totals = invoice.totals()) {
        for (VatBreakdownData group : totals.getVatBreakdown())
            System.out.println(group.getCategory() + " " + group.getRate() + "%: "
                + group.getTaxableAmount() + " + " + group.getTaxAmount() + " VAT");
    }
    ```

=== "Dart"

    ```dart
    for (final group in invoice.totals.vatBreakdown) {
      print('${group.category.name} ${group.rate}%: '
          '${group.taxableAmount} + ${group.taxAmount} VAT');
    }
    ```

=== "C"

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
[validation](validation.md) tells you when one is missing.

## Credit note

A credit note names the invoice it corrects and says why. Amounts stay positive.
It needs its own ID, UUID, counter and previous hash, and a payment means code like any invoice.

{{ recipe("credit-note") }}

A debit note is the same with the debit-note type.

## Deduct a prepayment

The buyer already paid SAR 23 in advance (SAR 20 plus SAR 3 VAT), so SAR 92 is
left to pay. The prepayment invoice appears as an extra line with a zero price.

{{ recipe("prepayment") }}

{% set line = {"csharp": "InvoiceLineItem.Prepayment", "c": "fatoora_invoice_line_item_prepayment", "rust": "LineItem::prepayment"}.get(slug, "InvoiceLineItem.prepayment") %}
{% set total = {"csharp": "SetPrepaidAmount", "c": "fatoora_invoice_builder_set_prepaid_amount", "rust": "prepaid_amount", "python": "set_prepaid_amount"}.get(slug, "setPrepaidAmount") %}
`{{ line }}` marks the line with `386`, the code for a prepayment invoice. ZATCA requires the
ID, issue date and issue time of that invoice.

- If there are several advances, add one line for each. The prepaid amount is the sum of what they state,
  so you do not set it. If you do set it with `{{ total }}`, it must be equal to that sum.
- If an advance has more than one VAT rate, {% if slug == "python" %}pass one `VatBreakdown` for each rate{% else %}add the others to the line with `{{ {"csharp": "WithTaxSubtotal", "c": "fatoora_invoice_line_item_with_tax_subtotal", "rust": "tax_subtotal"}.get(slug, "withTaxSubtotal") }}`{% endif %}.
  Start with a VAT category that this invoice also sells, or the ZATCA check gives a warning
  such as `BR-Z-01`.
- State the VAT amount as the advance invoice does. A [small rounding difference](../reference/numbers.md#calculated-and-supplied-values)
  is allowed. An amount that does not fit the rate, or VAT in a category other than standard, fails
  when you build the invoice.

## Next

- [Sign the invoice](invoice-signing.md)
- [How amounts are rounded](../reference/numbers.md)
- [Every field you can set](../reference/invoice-model.md), such as purchase orders, delivery dates and notes
