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

fatoority is an open-source SDK and CLI for Saudi e-invoicing (Fatoora). Build standard and
simplified UBL invoices, sign them and validate them locally. Use the API client to report
simplified invoices or request clearance for standard invoices. The CLI prepares submission
payloads without sending them.

The language bindings share a Rust core. Validation runs offline without installing ZATCA's SDK
or a separate Java runtime.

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
    implementation("com.fatoority:fatoority:0.9.0")
}
```

</details>

<details>
<summary><b>Maven</b></summary>

```xml
<dependency>
  <groupId>com.fatoority</groupId>
  <artifactId>fatoority</artifactId>
  <version>0.9.0</version>
</dependency>
```

</details>

For Android, use `com.fatoority:fatoority-android:0.9.0`. Both JVM and Android packages use
the `com.fatoora` namespace.

For C and C++, download the `fatoora-ffi-*` archive for your platform and follow the
[compilation and linking instructions](https://github.com/mqqz/fatoority/blob/main/fatoora-ffi/README.md).
Prebuilt CLI binaries (`fatoora-cli-*`) are available on [GitHub Releases](https://github.com/mqqz/fatoority/releases).

## Your first invoice

This Python example builds and signs a simplified invoice, then runs the local issuance check
against the expected chain position. It writes `signed.xml` without contacting ZATCA.
The installation table links to equivalent examples for each language.

Use fatoority 0.9 or later. Save
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples)
beside the program. These public test credentials require no ZATCA account. Never use them in production.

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

# IssuanceValidationError blocks issuance. Warnings remain available on success.
validated = signed.validate_for_issuance(position)
for warning in validated.warnings:
    print(warning.code, warning.message)
Path("signed.xml").write_bytes(validated.invoice.xml.encode())
print(signed.invoice_hash, signed.qr_code)
```

Use the [sandbox walkthrough](https://docs.fatoority.com/guides/sandbox-walkthrough/) to test reporting.
For your own device, [create a CSR](https://docs.fatoority.com/python/guides/csr/) and obtain credentials
before you [send an invoice to ZATCA](https://docs.fatoority.com/python/guides/api/).

## What it does

| Task | What you get |
| --- | --- |
| [Create invoices](https://docs.fatoority.com/guides/invoice-creation/) | Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL XML |
| [Calculate VAT](https://docs.fatoority.com/guides/invoice-recipes/) | Exact decimal totals, with mixed rates, exemptions, discounts and charges |
| [Read XML](https://docs.fatoority.com/reference/xml/) | Parse UBL XML. Signed import also verifies signature, digest and QR consistency. |
| [Check invoices](https://docs.fatoority.com/guides/validation/) | UBL 2.1 schema, 257 assertion sites covering 245 distinct business rule IDs in ZATCA SDK 238-R3.4.8, and applicable signature, QR and previous-hash checks |
| [Sign](https://docs.fatoority.com/guides/invoice-signing/) | The signature, invoice hash and [QR code](https://docs.fatoority.com/guides/qr/), with a PEM or DER key |
| [Use an HSM or KMS](https://docs.fatoority.com/guides/external-signing/) | Sign CSRs and invoices without exporting the private key |
| [Onboard a device](https://docs.fatoority.com/guides/csr/) | The private key, the CSR and the credentials (CSIDs) |
| [Use ZATCA's API](https://docs.fatoority.com/guides/api/) | Compliance checks, reporting, clearance and renewal |

Local validation cannot establish certificate trust, revocation status or ZATCA's acceptance.
[What local validation proves](https://docs.fatoority.com/python/concepts/validation/) has the details.

## Speed, size and tests

These results compare fatoority 0.9.0 with ZATCA SDK 238-R3.4.8 on Linux x64.
Validation timings are warm-call medians for one simplified and one standard invoice.
The startup measurement uses the simplified invoice.

| | fatoority | ZATCA's .NET SDK | ZATCA's Java SDK |
| --- | --- | --- | --- |
| Validate an invoice | 1.2 to 1.3 ms | 269 ms | 106 to 123 ms |
| Start a .NET process and sign an invoice | 51 ms | 249 ms | |
| Uncompressed size added to a .NET 8 app for Linux x64 | 17 MB | 105 MB | |

On these fixtures, warm validation was over 200× faster than the .NET SDK and 88–95× faster
than the Java SDK. See the [benchmark methodology and results](https://docs.fatoority.com/benchmarks/) and
[fatoority or ZATCA's own SDK?](https://docs.fatoority.com/zatca-sdk-comparison/) for the other differences.

The tests include property tests of the calculations, fuzzing of the XML, QR code and signing inputs,
and [recorded comparisons with ZATCA's own SDK](https://docs.fatoority.com/development/sdk-parity/).

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): UBL schema and ZATCA business rule checks
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Contributing

Bug reports, fixes and documentation are welcome. Read
[CONTRIBUTING.md](https://github.com/mqqz/fatoority/blob/main/CONTRIBUTING.md) first, and report a security problem [in private](https://github.com/mqqz/fatoority/security/policy).

## Author

[@mqqz](https://github.com/mqqz) created and maintains fatoority. Contact the maintainer for help with ZATCA integrations.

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
