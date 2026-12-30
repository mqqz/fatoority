# Saudi e-invoices, from your own code

Source: https://docs.fatoority.com/

Create an invoice, sign it, check it against ZATCA's rules, and send it. fatoority is
free and open source, and works offline.

[Choose your language](https://docs.fatoority.com/#choose-your-language)
[View on GitHub](https://github.com/mqqz/fatoority)

No code yet? Try the [free tools](https://fatoority.com/tools/) in your browser: the
[XML validator](https://fatoority.com/tools/xml-validator/), the
[QR code decoder](https://fatoority.com/tools/qr-decoder/) or the
[sample invoice generator](https://fatoority.com/tools/sample-invoice/).

```text title="Your first invoice"
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: xSv8zcIxQCjJgk+HEgcdrD+...
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk...
Local ZATCA validation: passed
Saved signed.xml
```

**Example Store**  
فاتورة ضريبية مبسطة  
Simplified tax invoice

| Item | SAR |
| --- | ---: |
| Notebook, 2 × 50 | 100.00 |
| VAT 15% | 15.00 |
| Total | 115.00 |

![QR code of this invoice, with the seller, VAT number, time, amounts, hash and signature](https://docs.fatoority.com/assets/images/sample-receipt-qr.svg)

## Choose your language

You only see code and pages for the language you choose.

- [Python](https://docs.fatoority.com/python/): Django, FastAPI, scripts
- [JavaScript / TypeScript](https://docs.fatoority.com/javascript/): Node.js, NestJS, browsers
- [C# / .NET](https://docs.fatoority.com/csharp/): ASP.NET Core, .NET 8
- [Kotlin](https://docs.fatoority.com/kotlin/): Android, Spring Boot
- [Java](https://docs.fatoority.com/java/): Spring Boot, Android
- [Dart / Flutter](https://docs.fatoority.com/dart/): Android, iOS and desktop
- [Rust](https://docs.fatoority.com/rust/): Axum, the core library
- [C / C++](https://docs.fatoority.com/c/): CMake, one shared library
- [Command line](https://docs.fatoority.com/cli/): Work with files, no code

## What it does

**Creates invoices**  
You give the seller and the items. The library calculates VAT and totals, and writes the XML.

**Signs them**  
With a key file, or with a key that stays in your HSM or cloud KMS.

**Checks them on your computer**  
Against the schema and all 257 business rules of ZATCA's SDK.

**Makes the QR code**  
Ready to print on a receipt or show on a screen.

**Talks to ZATCA**  
Get your credentials, then report and clear invoices.

**Compared with ZATCA's SDK**  
See [which one you need](https://docs.fatoority.com/zatca-sdk-comparison/) and [how fast each one is](https://docs.fatoority.com/benchmarks/).

## More

- [Look up a ZATCA error](https://fatoority.com/errors/), such as `BR-KSA-98`
- [Ask a question or report a problem](https://github.com/mqqz/fatoority/issues)
- [Contribute](https://docs.fatoority.com/contributing/)

fatoority is an independent project and is not affiliated with ZATCA. It is available under
the [MIT or Apache-2.0 license](https://github.com/mqqz/fatoority#license).
