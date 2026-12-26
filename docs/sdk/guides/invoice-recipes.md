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

## Items with different VAT rates

SAR 100 at 15% and SAR 50 at 0% gives SAR 15 VAT. The buyer pays SAR 165. Give
each item its own category; the totals per rate are calculated for you.

{{ recipe("mixed-vat") }}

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

`386` is the code for a prepayment invoice. Without it the line counts as a
normal sale.

## Next

- [Sign the invoice](invoice-signing.md)
- [How amounts are rounded](../reference/numbers.md)
- [Every field you can set](../reference/invoice-model.md), such as purchase orders, delivery dates and notes
