---
title: "Create a ZATCA Invoice{{ in_language }}"
description: Build a Saudi e-invoice from your own data in {{ language }}. fatoority calculates VAT and totals and writes the UBL XML.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Create an invoice

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [{{ "the command line installed" if slug == "cli" else "a project with the package installed" }}](../index.md#set-up-a-project).

{{ example("creation", output="VAT: 15 SAR\nPayable: 115 SAR\nSaved invoice.xml") }}

## What you provide

- **An ID and a UUID.** The ID is yours, such as `INV-1001`. Use a new random UUID each time.
- **The issue time.** Between midnight and 03:00 in Riyadh, the date in UTC is the day
  before; see [time of issue](../reference/invoice-model.md#issue-time).
- **Its place in the chain**: its counter, and the hash of the
  [invoice before it](../concepts/e-invoicing.md#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](../reference/invoice-model.md#chain-position).
- **The seller**, with a VAT number and address. Add a buyer for a standard (B2B) invoice.
- **At least one item**, with its price before VAT.

{% if slug == "c" %}
Pass amounts as decimal strings, such as `"50"`, so nothing is rounded on the way in.
{% elif slug == "javascript" %}
Pass amounts as strings, such as `'50'`, so nothing is rounded on the way in.
{% elif slug == "python" %}
Pass amounts as strings, integers or `Decimal`. A `float` is rejected.
{% elif slug == "csharp" %}
Amounts are `decimal`, so nothing is rounded on the way in.
{% elif slug == "rust" %}
Amounts are `Decimal`, so nothing is rounded on the way in. Write a whole number as `50.into()`, and
parse any other from text: `"10.50".parse()?`.
{% elif slug == "dart" %}
Amounts are `Decimal`, so nothing is rounded on the way in. Avoid creating them from a `double`.
{% else %}
Amounts are `BigDecimal`. Create them from text, so nothing is rounded on the way in.
{% endif %}

## Next

- [Add discounts, other VAT rates and credit notes](invoice-recipes.md)
- [Sign the invoice](invoice-signing.md)
- [Every field you can set](../reference/invoice-model.md)
