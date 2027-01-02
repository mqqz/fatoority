---
title: Saudi E-Invoicing SDK for ZATCA Phase 2
description: Create, sign, validate and report Saudi e-invoices from Python, JavaScript, C#, Kotlin, Java, Flutter, Rust, C or the command line.
hide: [navigation, toc]
---

<div class="fy-hero" markdown>
<div markdown>

# Saudi e-invoices, from your own code

Build, sign and validate Saudi e-invoices offline with fatoority, a free and open-source SDK.
Connect to ZATCA for onboarding, reporting and clearance.

[Choose your language](#choose-your-language){ .md-button .md-button--primary }
[View on GitHub](https://github.com/mqqz/fatoority){ .md-button }

No code yet? Try the [free tools](https://fatoority.com/tools/) in your browser: the
[XML validator](https://fatoority.com/tools/xml-validator/), the
[QR code decoder](https://fatoority.com/tools/qr-decoder/) or the
[sample invoice generator](https://fatoority.com/tools/sample-invoice/).
{ .fy-tools }

</div>
<div class="fy-print" markdown>

```text title="Your first invoice"
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: xSv8zcIxQCjJgk+HEgcdrD+...
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk...
Local ZATCA validation: passed
Saved signed.xml
```

<div class="fy-receipt" markdown>
<div markdown>

**Example Store**  
<span lang="ar">فاتورة ضريبية مبسطة</span>  
Simplified tax invoice

| Item | SAR |
| --- | ---: |
| Notebook, 2 × 50 | 100.00 |
| VAT 15% | 15.00 |
| Total | 115.00 |

</div>

![QR code of this invoice, with the seller, VAT number, time, amounts, hash and signature](assets/images/sample-receipt-qr.svg){ .fy-qr width="162" height="162" }

</div>

</div>
</div>

## Choose your language

You only see code and pages for the language you choose.

<div class="fy-cards" markdown="0">
{{ language_cards }}
</div>

## What it does

<div class="fy-features" markdown>

**Creates invoices**  
You give the seller and the items. The library calculates VAT and totals, and writes the XML.

**Signs them**  
Use a local key file or delegate signing to an HSM or cloud KMS.

**Checks them on your computer**  
Validate UBL XML against the schema and 257 assertion sites covering 245 distinct business rule IDs in ZATCA's SDK.

**Makes the QR code**  
Ready to print on a receipt or show on a screen.

**Talks to ZATCA**  
Obtain device credentials, report simplified invoices and request clearance for standard invoices.

**Compared with ZATCA's SDK**  
See [which one you need](zatca-sdk-comparison.md) and [how fast each one is](benchmarks.md).

</div>

## More

- [Look up a ZATCA error](https://fatoority.com/errors/), such as `BR-KSA-98`
- [Ask a question or report a problem](https://github.com/mqqz/fatoority/issues)
- [Contribute](contributing.md)

fatoority is an independent project and is not affiliated with ZATCA. It is available under
the [MIT or Apache-2.0 license](https://github.com/mqqz/fatoority#license).
