---
title: What Local ZATCA Validation Proves
description: What fatoority's local ZATCA checks cover, what only ZATCA can decide, and which SDK version the rules come from.
canonical: python
---

# What local validation proves

Local validation checks an invoice offline against a specific SDK version. ZATCA evaluates
the submission against its current rules and records.

| Checked locally | Requires remote information |
| --- | --- |
| The XML follows the UBL 2.1 schema | Whether your certificate is trusted and not revoked |
| Applicable business rules from ZATCA SDK `238-R3.4.8` | Whether the seller is registered |
| The signature matches the XML and the certificate | Whether the invoice is a duplicate |
| The QR code agrees with the invoice | Whether the invoice is accepted |
| The previous invoice hash is the one you supply | |

The SDK contains **257 assertion sites** with **245 distinct business rule IDs**.
A rule can apply in several contexts. For example, four assertions share `BR-KSA-79`.
Use the assertion site and XML location to distinguish findings with the same ID.

## Good to know

- Building and signing do not run these checks. Validate explicitly.
- The chain check needs the previous invoice's hash from **your** records. Without
  it the report is incomplete, and an incomplete report is never valid.
- For standard invoices the ZATCA check skips the signature and the QR code, because ZATCA
  adds its stamp during clearance.
- Warnings do not invalidate a report. Review them before submission.
- Changing the client environment does not change the bundled rule set.
{% if slug != "cli" %}

## Which step proves what

| You have | What you know |
| --- | --- |
| A built invoice | Required builder fields, ranges and selected amount relationships passed validation |
| A signed invoice | Also, its hash, signature and QR code match its content |
| A valid report | The XML passes the schema, the business rules and the other checks above |
| An invoice that passed the [strict check](../reference/invoice-validation.md#issuance) | The expected counter and previous hash match. The certificate is within its validity period. Missing VAT or invoice-type information can produce warnings. |
| A response with the outcome **Accepted**{ .fy-accepted } | ZATCA reported or cleared the invoice |

{% endif %}

See [validate an invoice](../guides/validation.md) for the code, and the
[comparison with ZATCA's SDK](/development/sdk-parity/) for how this is tested.
