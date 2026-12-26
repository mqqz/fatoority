---
title: Saudi E-Invoicing SDK for ZATCA Phase 2
description: Create, sign, validate and report Saudi e-invoices from Python, JavaScript, C#, Kotlin, Java, Flutter, Rust, C or the command line.
hide: [navigation, toc]
---

<div class="fy-hero" markdown>
<div markdown>

# Saudi e-invoices, from your own code

Create an invoice, sign it, check it against ZATCA's rules, and send it. fatoority is
free and open source, and works offline.

[Choose your language](#choose-your-language){ .md-button .md-button--primary }
[View on GitHub](https://github.com/mqqz/fatoority){ .md-button }

</div>
<div markdown>

```text title="Your first invoice"
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5F...
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5...
Local ZATCA validation: passed
Saved signed.xml
```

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
You give the seller and the items. It calculates VAT and totals, and writes the XML.

**Signs them**  
With a key file, or with a key that stays in your HSM or cloud KMS.

**Checks them on your computer**  
Against the schema and all 257 business rules of ZATCA's SDK.

**Makes the QR code**  
Ready to print on a receipt or show on a screen.

**Talks to ZATCA**  
It gets your credentials, then reports and clears invoices.

**Compared with ZATCA's SDK**  
See [how the results compare](development/sdk-parity.md) and [how fast it is](benchmarks.md).

</div>

## More

- [Ask a question or report a problem](https://github.com/mqqz/fatoority/issues)
- [Contribute](contributing.md)

fatoority is an independent project and is not affiliated with ZATCA. It is available under
the [MIT or Apache-2.0 license](https://github.com/mqqz/fatoority#license).
