<p align="center">
  <a href="https://fatoority.com"><img src="https://github.com/mqqz/fatoority/raw/main/docs/assets/images/crab-logo.webp" height="150" alt="The fatoority crab"></a>
</p>

<h1 align="center">fatoority: ZATCA Phase 2 e-invoicing SDK</h1>

<p align="center">
  <a href="https://github.com/mqqz/fatoority/actions/workflows/rust.yml"><img src="https://img.shields.io/github/actions/workflow/status/mqqz/fatoority/rust.yml?branch=main&label=tests&logo=github" alt="Test status"></a>
  <a href="https://codecov.io/gh/mqqz/fatoority"><img src="https://codecov.io/gh/mqqz/fatoority/graph/badge.svg?token=JRI6609XU6" alt="Test coverage"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue" alt="License: MIT or Apache 2.0"></a>
</p>

<p align="center">
  <a href="https://fatoority.com">Homepage</a> ·
  <a href="https://docs.fatoority.com">Documentation</a> ·
  <a href="https://fatoority.com/tools/">Free ZATCA tools</a> ·
  <a href="https://fatoority.com/errors/">ZATCA errors explained</a> ·
  <a href="https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md">Changelog</a>
</p>

fatoority is an open-source library and command line tool for Saudi e-invoicing (Fatoora). It builds
standard and simplified invoices from your data, signs them, checks them against ZATCA's rules on your
own machine, and reports or clears them through ZATCA's API. The same Rust core runs in every
language below, and you need neither Java nor ZATCA's own SDK.

<p dir="rtl" lang="ar">مكتبة برمجية مفتوحة المصدر للمرحلة الثانية (الربط والتكامل) من الفوترة الإلكترونية في السعودية: تنشئ الفواتير وتوقّعها وتتحقق منها وترسلها إلى هيئة الزكاة والضريبة والجمارك.</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/images/steps-dark.svg">
    <img src="docs/assets/images/steps-light.svg" alt="1. Build the invoice. 2. Sign it. 3. Check it on your own machine. 4. Report or clear it with ZATCA.">
  </picture>
</p>

> [!NOTE]
> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

## Install

| Language | Install | Package | Documentation |
| --- | --- | --- | --- |
| Python | `pip install fatoority` | [![PyPI version](https://img.shields.io/pypi/v/fatoority?label=PyPI&logo=pypi&logoColor=white)](https://pypi.org/project/fatoority/) | [Guide](https://docs.fatoority.com/python/) |
| JavaScript, TypeScript | `npm install fatoority` | [![npm version](https://img.shields.io/npm/v/fatoority?label=npm&logo=npm)](https://www.npmjs.com/package/fatoority) | [Guide](https://docs.fatoority.com/javascript/) |
| C#, .NET 8 | `dotnet add package Fatoority` | [![NuGet version](https://img.shields.io/nuget/v/Fatoority?label=NuGet&logo=nuget)](https://www.nuget.org/packages/Fatoority) | [Guide](https://docs.fatoority.com/csharp/) |
| Java | Maven or Gradle, see below | [![Maven Central version](https://img.shields.io/maven-central/v/com.fatoority/fatoority?label=Maven%20Central&logo=apachemaven)](https://central.sonatype.com/artifact/com.fatoority/fatoority) | [Guide](https://docs.fatoority.com/java/) |
| Kotlin, Android | Gradle, see below | [![Maven Central version for Android](https://img.shields.io/maven-central/v/com.fatoority/fatoority-android?label=Maven%20Central&logo=apachemaven)](https://central.sonatype.com/artifact/com.fatoority/fatoority-android) | [Guide](https://docs.fatoority.com/kotlin/) |
| Flutter, Dart | `flutter pub add fatoority` | [![pub.dev version](https://img.shields.io/pub/v/fatoority?label=pub.dev&logo=dart)](https://pub.dev/packages/fatoority) | [Guide](https://docs.fatoority.com/dart/) |
| Rust | `cargo add fatoora-core` | [![crates.io version](https://img.shields.io/crates/v/fatoora-core?label=crates.io&logo=rust)](https://crates.io/crates/fatoora-core) | [Guide](https://docs.fatoority.com/rust/) |
| C, C++ | [Download the library](https://github.com/mqqz/fatoority/releases) | [![crates.io version of the C library](https://img.shields.io/crates/v/fatoora-ffi?label=crates.io&logo=rust)](https://crates.io/crates/fatoora-ffi) | [Guide](https://docs.fatoority.com/c/) |
| Command line | `cargo install fatoora-cli` | [![crates.io version of the command line](https://img.shields.io/crates/v/fatoora-cli?label=crates.io&logo=rust)](https://crates.io/crates/fatoora-cli) | [Guide](https://docs.fatoority.com/cli/) |

<details>
<summary><b>Gradle</b>, for Kotlin and Java</summary>

```kotlin
repositories { mavenCentral() }
dependencies {
    implementation("com.fatoority:fatoority:0.8.0")
}
```

</details>

<details>
<summary><b>Maven</b></summary>

```xml
<dependency>
  <groupId>com.fatoority</groupId>
  <artifactId>fatoority</artifactId>
  <version>0.8.0</version>
</dependency>
```

</details>

On Android, use `com.fatoority:fatoority-android:0.8.0` instead. In both, the package to import is
`com.fatoora`.

For C and C++, download the `fatoora-ffi-*` archive for your platform. The
[fatoora-ffi README](https://github.com/mqqz/fatoority/blob/main/fatoora-ffi/README.md)
shows how to compile and link. The
[releases](https://github.com/mqqz/fatoority/releases) also have the command line tool as a ready program
(`fatoora-cli-*`).

## Your first invoice

This program builds a simplified invoice, signs it and runs the strict check: the schema,
ZATCA's rules, the signature, the QR code, the certificate and the invoice's place in the chain.
Nothing is sent. You need fatoority 0.9 or later.

To try it without a ZATCA account, save
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples)
next to your program. They are public, so use them only for testing.

This is Python. The guides in the table above have the same program for each language.

```python
from datetime import datetime, timezone
from pathlib import Path
from uuid import uuid4

from fatoora import (Address, ChainPosition, InvoiceBuilder, InvoiceSigner, InvoiceSubType,
                     InvoiceTypeKind, PaymentMeans, VatCategory)

# The device's first invoice. For the next one, use ChainPosition.after(counter, hash).
position = ChainPosition.first()

invoice = (
    InvoiceBuilder(
        InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
        id="INV-1001",
        uuid=uuid4(),
        issue_datetime=datetime.now(timezone.utc),
        currency="SAR",
        chain_position=position,
    )
    .set_seller(
        "Example Store",
        address=Address("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                        additional_number="5678", district="Olaya"),
        vat_id="399999999900003", other_id="7003339333", other_id_scheme="CRN",
    )
    .add_payment_means(PaymentMeans("10"))  # 10 = cash
    .add_line_item(description="Notebook", quantity="2", unit_code="PCE", unit_price="50",
                   vat_rate="15", vat_category=VatCategory.STANDARD)
    .build()
)
print(invoice.totals.tax_amount, invoice.totals.payable_amount)  # 15 115

# Sign with the certificate and key of your device.
signer = InvoiceSigner.from_pem(Path("certificate.pem").read_text(),
                                Path("private-key.pem").read_text())
signed = invoice.sign(signer)

# The strict check raises IssuanceValidationError if anything is wrong.
validated = signed.validate_for_issuance(position)
for warning in validated.warnings:
    print(warning.code, warning.message)
Path("signed.xml").write_bytes(validated.invoice.xml.encode())
print(signed.invoice_hash, signed.qr_code)
```

Next, [create a CSR](https://docs.fatoority.com/python/guides/csr/) for your device and
[send the invoice to ZATCA](https://docs.fatoority.com/python/guides/api/). The
[sandbox walkthrough](https://docs.fatoority.com/guides/sandbox-walkthrough/) is one complete program, from an
invoice to a report in ZATCA's sandbox.

## What it does

The links open a page where you choose your language.

| Task | What you get |
| --- | --- |
| [Create invoices](https://docs.fatoority.com/guides/invoice-creation/) | Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL XML |
| [Calculate VAT](https://docs.fatoority.com/guides/invoice-recipes/) | Exact decimal totals, with mixed rates, exemptions, discounts and charges |
| [Read XML](https://docs.fatoority.com/reference/xml/) | The invoice as data. A signed invoice is only accepted if its signature, hash and QR code agree. |
| [Check invoices](https://docs.fatoority.com/guides/validation/) | The UBL schema and all 257 business rules of ZATCA's SDK 238-R3.4.8, plus the signature, QR code and hash chain |
| [Sign](https://docs.fatoority.com/guides/invoice-signing/) | The signature, invoice hash and [QR code](https://docs.fatoority.com/guides/qr/), with a PEM or DER key |
| [Use an HSM or KMS](https://docs.fatoority.com/guides/external-signing/) | CSRs and signatures from a key that never leaves it |
| [Onboard a device](https://docs.fatoority.com/guides/csr/) | The private key, the CSR and the credentials (CSIDs) |
| [Use ZATCA's API](https://docs.fatoority.com/guides/api/) | Compliance checks, reporting, clearance and renewal |

A check on your own machine cannot tell if ZATCA trusts your certificate or will accept the invoice.
[What local validation proves](https://docs.fatoority.com/python/concepts/validation/) has the details.

## Speed, size and tests

| | fatoority | ZATCA's .NET SDK | ZATCA's Java SDK |
| --- | --- | --- | --- |
| Validate an invoice | 1.3 to 1.4 ms | 266 to 279 ms | 103 to 113 ms |
| Start a .NET process and sign an invoice | 53 ms | 251 ms | |
| Added to a .NET app for Linux | 16 MB | 105 MB | |

So validation is over 200 times faster than with the .NET SDK, and 75 to 85 times faster than with the
Java SDK. The times are for the code of version 0.9, with two invoices on one Linux computer; version
0.8 takes about 6 ms for each validation. The size is that of 0.8.0. See
[how all of this was measured](https://docs.fatoority.com/benchmarks/), and
[fatoority or ZATCA's own SDK?](https://docs.fatoority.com/zatca-sdk-comparison/) for the other differences.

The tests include property tests of the calculations, fuzzing of the XML, QR code and signing inputs,
and [recorded comparisons with ZATCA's own SDK](https://docs.fatoority.com/development/sdk-parity/).

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): the UBL schema and all 257 business rules
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Contributing

Bug reports, fixes and documentation are welcome. Read
[CONTRIBUTING.md](https://github.com/mqqz/fatoority/blob/main/CONTRIBUTING.md) first, and report a security problem [in private](https://github.com/mqqz/fatoority/security/policy).

## Author

[@mqqz](https://github.com/mqqz) started fatoority and maintains it next to other work. Need help with
a ZATCA integration? Get in touch.

## ZATCA's own pages

- [E-invoicing](https://zatca.gov.sa/en/E-Invoicing/Pages/default.aspx)
- [SDK download](https://sandbox.zatca.gov.sa/downloadSDK)
- [Developer sandbox](https://sandbox.zatca.gov.sa/IntegrationSandbox)

## License

The original code is licensed under the [MIT License](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option.

Schemas, validation rules, test files and dependencies from others keep their own licenses, and the
project license does not replace them. Read the [third-party notices](THIRD_PARTY_NOTICES.md) for the
sources, the terms and the open questions about permission.
