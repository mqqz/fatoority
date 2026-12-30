---
title: What Local ZATCA Validation Proves
description: What fatoority's local ZATCA checks cover, what only ZATCA can decide, and which SDK version the rules come from.
canonical: python
---

# What local validation proves

Local validation runs on your machine, without a network connection. It finds
most mistakes before ZATCA sees them. ZATCA still has the final word.

| Checked locally | Only ZATCA can tell |
| --- | --- |
| The XML follows the UBL 2.1 schema | Whether your certificate is trusted and not revoked |
| All 257 business rules of ZATCA's SDK `238-R3.4.8` | Whether the seller is registered |
| The signature matches the XML and the certificate | Whether the invoice is a duplicate |
| The QR code agrees with the invoice | Whether the invoice is accepted |
| The previous invoice hash is the one you supply | |

## Good to know

- Building and signing do not run these checks. Validate explicitly.
- The chain check needs the previous invoice's hash from **your** records. Without
  it the report is incomplete, and an incomplete report is never valid.
- For standard invoices the ZATCA check skips the signature and the QR code, because ZATCA
  adds its stamp during clearance.
- Warnings do not make an invoice invalid. Keep them and look at them.
- The rules are the same in every environment.
{% if slug != "cli" %}

## Which step proves what

| You have | What you know |
| --- | --- |
| A built invoice | The required fields are there, and the amounts add up |
| A signed invoice | Also, its hash, signature and QR code match its content |
| A valid report | The XML passes the schema, the business rules and the other checks above |
| An invoice that passed the [strict check](../reference/invoice-validation.md#issuance) | All of this for one signed invoice. It also has the counter and previous hash that you expect, and its certificate fits the seller, the type of invoice and the date. |
| A response with the outcome **Accepted**{ .fy-accepted } | ZATCA reported or cleared the invoice |

Only the last one is ZATCA's decision.
{% endif %}

See [validate an invoice](../guides/validation.md) for the code, and the
[comparison with ZATCA's SDK](/development/sdk-parity/) for how this is tested.
