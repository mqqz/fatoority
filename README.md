<h1 align="center">
  🇸🇦 fatoority 🧾
  </br>
  <a href="https://github.com/mqqz/fatoority">
    <img src="https://github.com/mqqz/fatoority/blob/main/docs/assets/images/crab-logo.webp" height=150px alt="fatoority-logo">
  </a>
</h1>
<p align="center">
<a target="_blank" href="#license"><img src="https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-green.svg"/></a>
<a href="https://codecov.io/gh/mqqz/fatoority"><img src="https://codecov.io/gh/mqqz/fatoority/graph/badge.svg?token=JRI6609XU6"/></a>
</p>
<p align="center">
<a href="https://docs.fatoority.com">🌐 Homepage</a> &nbsp;&bull;&nbsp;
<a href="#-features">⚡ Features</a> &nbsp;&bull;&nbsp;
<a href="#-installation">📥 Installation</a> &nbsp;&bull;&nbsp;
<a href="#-examples">💡 Examples</a> &nbsp;&bull;&nbsp;
<a href="#%EF%B8%8F-documentation">🗂️ Documentation</a>
</p>

#

`fatoority` is an open-source ZATCA Phase 2 SDK and CLI for Saudi e-invoicing (Fatoora). Build standard and
simplified invoices from application data, including credit notes, debit notes,
and prepayment invoices. Calculate totals and VAT, generate UBL XML, then sign
and validate invoices locally before submitting them through the ZATCA APIs.

With bindings and support for many programming languages:
- 🦀 Rust <a href="https://crates.io/crates/fatoora-core"><img src="https://img.shields.io/crates/v/fatoora-core?logo=rust&label=fatoora-core" alt="fatoora-core Crates.io Version"/></a>
  
- 🐍 Python <a href="https://pypi.org/project/fatoority/"><img src="https://img.shields.io/pypi/v/fatoority?logo=python" alt="PyPi Version"/></a>

- 🇯‌🇸‌ JavaScript / TypeScript <a href="https://www.npmjs.com/package/fatoority"><img src="https://img.shields.io/npm/v/fatoority?logo=javascript" alt="NPM Version"/></a>

- 🟣 C# / .NET <a href="https://www.nuget.org/packages/Fatoority"><img src="https://img.shields.io/nuget/v/Fatoority?logo=dotnet" alt="NuGet Version"/></a>

- ☕ Kotlin / Java / Android <a href="https://central.sonatype.com/artifact/com.fatoority/fatoority"><img src="https://img.shields.io/maven-central/v/com.fatoority/fatoority?logo=kotlin" alt="Maven Central Version"/></a>

- 🎯🦋 Dart/Flutter <a href="https://pub.dev/packages/fatoority"><img src="https://img.shields.io/pub/v/fatoority?logo=dart" alt="Pub Version"/></a>

- 🌀 C/C++ (through the C FFI see [releases](https://github.com/mqqz/fatoority/releases))

- 🔌 Also, a Command Line Interface (CLI) Tool  <a href="https://crates.io/crates/fatoora-cli"><img src="https://img.shields.io/crates/v/fatoora-cli?logo=rust&label=fatoora-cli" alt="fatoora-cli Crates.io Version"/></a>

## 🏆 Why use fatoority for ZATCA e-invoicing?

- 🚀 **Faster than the official ZATCA SDK.** In our benchmarks, signing an e-invoice is over 10× faster than ZATCA's .NET SDK and over 3× faster than its Java SDK. Validation takes under 2 ms, which is more than 200× faster than the .NET SDK and about 75× to 85× faster than the Java one. [See the ZATCA SDK benchmarks](https://docs.fatoority.com/benchmarks/) and run them yourself.
- 📴 **Works offline.** Create UBL XML invoices, sign them, validate them and generate ZATCA QR codes on your own machine. You only need a connection to talk to ZATCA, and you never have to install the official SDK.
- ✅ **Finds invoice errors before you submit.** All 257 business rules from ZATCA's SDK run locally, along with the UBL schemas. Each problem comes with its rule code, so you know [what to fix](https://docs.fatoority.com/guides/validation/). ZATCA still has the final say when you send the invoice.
- 📱 **Runs where your app runs.** Add Saudi e-invoicing to a server, a browser app through WebAssembly, a Flutter app for mobile or desktop, or a native Android app. Every language uses the same Rust core, so you get the same totals and hashes everywhere.
- 📨 **Connects to the Fatoora platform for you.** Onboard a device and get its CSID, renew it, then report simplified invoices and clear standard ones with the built-in [ZATCA API client](https://docs.fatoority.com/guides/api/). If you already have an HTTP client you like, use that instead.
- 🔐 **Lets you keep the private key in your HSM.** [Sign ZATCA invoices with an HSM or cloud KMS](https://docs.fatoority.com/guides/external-signing/), and the key never leaves it.
- 🧪 **Tested against the official SDK.** We compare hashes, signatures, QR codes and validation results with recorded output from ZATCA's SDK, and fuzz the code on top of that. Here's [what our ZATCA SDK compatibility tests cover](https://docs.fatoority.com/development/sdk-parity/) and where we differ.

> **Disclaimer**:
> `fatoority` is not affiliated, associated, authorized, endorsed by, or in any way officially connected with ZATCA (Zakat, Tax and Customs Authority), or any of its subsidiaries or its affiliates.
> The official ZATCA website can be found at https://zatca.gov.sa.

## 🗂️ Documentation
[Choose your language](https://docs.fatoority.com) for a quickstart, short guides and
the reference. The [sandbox walkthrough](https://docs.fatoority.com/guides/sandbox-walkthrough/)
is one complete program: create an invoice, sign it, validate it and report it.

For local XML output, start with [invoice creation](https://docs.fatoority.com/guides/invoice-creation/), browse the
[guides](https://docs.fatoority.com), or read the [Rust API reference](https://docs.rs/fatoora-core/latest/fatoora_core/).

## ⚡ Features

| Build into your application | What fatoority provides |
| --- | --- |
| 🧾 [Invoice creation](https://docs.fatoority.com/guides/invoice-creation/) | Typed builders for standard and simplified tax invoices, credit/debit notes, and prepayments; UBL XML output. |
| 💰 [Pricing and VAT](https://docs.fatoority.com/guides/invoice-recipes/) | Exact decimal calculations, mixed VAT categories and rates, exemptions, line and document discounts/charges, price-base quantities, and payable totals. |
| 💼 [Business document data](https://docs.fatoority.com/reference/invoice-model/) | Purchase orders, contracts, delivery dates, payment accounts/instructions, repeated references, and party/item identifiers. |
| </>  [XML import](https://docs.fatoority.com/reference/xml/) | Read supported invoice fields into structured data. Signed import checks signature, digest, and QR consistency and retains the original XML. |
| ✅ [Local validation](https://docs.fatoority.com/guides/validation/) | UBL schemas and all 257 business-rule assertions in the pinned SDK 238-R3.4.8 profile, with structured findings and explicit stage coverage. |
| ✍️ [Invoice Signing](https://docs.fatoority.com/guides/invoice-signing/) | Sign XML with a matching certificate and key, and compute invoice hashes. |
| 🔐 [HSM and KMS Signing](https://docs.fatoority.com/guides/external-signing/) | Generate the CSR and sign invoices with a key that never leaves an HSM, cloud KMS or other external signer. |
| 𖣯 [QR Generation](https://docs.fatoority.com/guides/qr/) | Generate base64 QR payloads or read them from signed XML. |
| 📩 [CSR Generation](https://docs.fatoority.com/guides/csr/) | Generate signing keys and certificate requests for device onboarding. |
| 📨 [API Requests](https://docs.fatoority.com/guides/api/) | Obtain and renew credentials, check compliance, report simplified invoices, and request standard-invoice clearance. |

## 📥 Installation
<details>
<summary>Rust</summary>
  
```sh
cargo add fatoora-core
```
</details>

<details>
<summary>Python</summary>
  
```sh
pip install fatoority
```
</details>

<details>
<summary>JavaScript / TypeScript</summary>

```sh
npm install fatoority
```
</details>

<details>
<summary>C# / .NET 8</summary>

```sh
dotnet add package Fatoority
```

</details>

<details>
<summary>Kotlin / Java / Android</summary>

Install a published release from Maven Central.

**Gradle** (`build.gradle.kts`):

```kotlin
repositories { mavenCentral() }
dependencies {
    implementation("com.fatoority:fatoority:0.8.0")
}
```

**Maven** (`pom.xml`):

```xml
<dependency>
  <groupId>com.fatoority</groupId>
  <artifactId>fatoority</artifactId>
  <version>0.8.0</version>
</dependency>
```

For Android, use `com.fatoority:fatoority-android:0.8.0` instead of the desktop
artifact. Java/Kotlin imports remain `com.fatoora`.

</details>

<details>
<summary>Dart / Flutter</summary>

**Dart** 3.10 or later:

```sh
dart pub add fatoority
```

**Flutter** 3.38.1 or later:

```sh
flutter pub add fatoority
```

Then import it with `import 'package:fatoority/fatoority.dart';`. The package includes
the native libraries for Android, iOS, macOS, Windows and Linux. See the
[Dart reference](https://docs.fatoority.com/dart/reference/package/) for supported
architectures and the network permission that Android and macOS apps need.

</details>

<details>
<summary>C/C++</summary>
  
Download the `fatoora-ffi-*` archive for your platform from
[releases](https://github.com/mqqz/fatoority/releases) and extract it. The shared
library is at the archive root. The C API header is `include/fatoora.h`,
with its adapter in `src/fatoora.c` and generated headers in `include/generated`; C++ headers
are in `include/diplomat-cpp` and expose types in namespace `fatoora`.

For example, on Linux, compile your application from the extracted directory:

```sh
cc -std=c11 -Iinclude app.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o app
c++ -std=c++17 -Iinclude/diplomat-cpp app.cpp -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o app-cpp
```

Include `fatoora.h` in C or `fatoora/Config.hpp` in C++. Keep the shared library
beside these executables. On Windows, link the supplied import library and keep
the DLLs from the archive beside your executable.

To build the library from a source checkout:

```sh
cargo build -p fatoora-ffi --release --locked
```

The [C API](https://docs.fatoority.com/c/reference/package/)
provides one `fatoora.h`, plain strings, shared errors, and named-field options.
Compile `bindings/c/fatoora.c` once with your application, add `bindings/c` to
your include path, and link `fatoora_ffi`. Release archives also include the C
examples under `examples/c`.

The library is written to `target/release/`. The generated headers are checked in
under `bindings/c/generated` and `bindings/cpp`; raw ABI callers use those include paths and
`-Ltarget/release` when compiling against a source build. Cargo does not regenerate
headers. After changing bridge declarations, follow the
[Diplomat generation workflow](https://github.com/mqqz/fatoority/blob/main/docs/development/diplomat.md#generate-and-verify).
</details>

<details>
<summary>CLI</summary>
  
The cli tool can also be installed with `cargo`: 

```
cargo install fatoora-cli
```
Alternatively, you can grab the precompiled binary for your platform on the repo's [releases](https://github.com/mqqz/fatoority/releases) (`fatoora-cli-*`). Extract the archive and run `fatoora`.
</details>

## 💡 Examples

<details>
<summary>Create an invoice</summary>

Build a simplified invoice with two SAR 50 items and 15% VAT. The library
calculates SAR 15 VAT and a SAR 115 payable total, then writes `invoice.xml`.
This example uses demonstration identity and invoice-history data; replace them
for your integration. Running it replaces `invoice.xml` in the working folder.

Install with `pip install fatoority`, save as `creation.py`, and run `python creation.py`.

```python
from datetime import datetime, timezone
from pathlib import Path
from uuid import UUID
from fatoora import (Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceTypeKind,
                     PaymentMeans, VatCategory)

seller_address = Address(
    "SA", "Riyadh", "King Fahd Road", "1234", "12222",
    additional_number="5678", district="Olaya",
)
invoice = (
    InvoiceBuilder(
        InvoiceTypeKind.TAX, InvoiceSubType.SIMPLIFIED,
        id="INV-1001",
        uuid=UUID("8e6000cf-1a98-4174-b3e7-b5d5954bc10d"),
        issue_datetime=datetime(2026, 10, 26, 9, 0, tzinfo=timezone.utc),
        currency="SAR",
        # The device's first invoice. For the next one: ChainPosition.after(counter, hash).
        chain_position=ChainPosition.first(),
        vat_category=VatCategory.STANDARD,
    )
    .set_seller("Example Store", address=seller_address, vat_id="399999999900003",
                other_id="7003339333", other_id_scheme="CRN")
    .add_payment_means(PaymentMeans("10"))
    .add_line_item(description="Notebook", quantity="2", unit_code="PCE", unit_price="50",
                   vat_rate="15", vat_category=VatCategory.STANDARD)
    .build()
)
Path("invoice.xml").write_text(invoice.xml, encoding="utf-8")
totals = invoice.totals
print(f"VAT: {totals.tax_amount} SAR")
print(f"Payable: {totals.payable_amount} SAR")
print("Saved invoice.xml")
```

See [invoice creation](https://docs.fatoority.com/guides/invoice-creation/) for the
Rust example and next steps. Building checks model fields and arithmetic; run
local validation separately before submission.
</details>

<details>
<summary>CSR Generation</summary>

Rust
```rust
use fatoora_core::config::Environment;
use fatoora_core::csr::{CsrProperties, SigningKey};

let props = CsrProperties::from_file("csr.properties")?;
let key = SigningKey::generate();
let csr = props.build(&key, Environment::NonProduction)?;
let csr_pem = csr.to_pem()?;
let key_pem = key.to_pem()?;
```

Python
```python
from fatoora import CsrProperties, Environment, SigningKey

props = CsrProperties.from_file("csr.properties")
key = SigningKey.generate()
csr = props.build(key, Environment.NON_PRODUCTION)
csr_pem = csr.to_pem_base64()
key_pem = key.to_pem()
```

JavaScript
```js
import { CsrProperties, Environment, SigningKey } from 'fatoority';

const key = SigningKey.generate();
const csr = CsrProperties.fromStr(propertiesText).build(key, Environment.NonProduction);
const csrPem = csr.toPem();
```

Dart
```dart
import 'package:fatoority/fatoority.dart';

final key = SigningKey.generate();
final csr = CsrProperties.fromFile('csr.properties').build(key, Environment.nonProduction);
final csrPem = csr.toPem();
final keyPem = key.toPem();
key.dispose();
```

CLI
```bash
fatoora csr --csr-config csr.properties --generated-csr csr.pem --private-key key.pem --pem
```
</details>

<details>
<summary>Invoice Signing</summary>

Rust
```rust
use fatoora_core::invoice::sign::InvoiceSigner;

let cert_pem = std::fs::read_to_string("cert.pem")?;
let key_pem = std::fs::read_to_string("key.pem")?;
let signer = InvoiceSigner::from_pem(cert_pem.trim(), key_pem.trim())?;
let xml = std::fs::read_to_string("invoice.xml")?;
let signed_xml = signer.sign_xml(&xml)?;
```

CLI
```bash
fatoora sign --invoice invoice.xml --cert cert.pem --key key.pem --signed-invoice signed.xml
```
</details>

<details>
<summary>Validation</summary>

Rust
```rust
use fatoora_core::invoice::validation::{Validator, ZatcaValidationOptions};

let xml = std::fs::read_to_string("invoice.xml")?;
let options = ZatcaValidationOptions {
    previous_invoice_hash: Some(previous_hash_from_history),
    ..Default::default()
};
let report = Validator::new().validate_zatca(&xml, &options)?;
if !report.is_valid() {
    // Inspect stages and findings; missing predecessor context is incomplete.
}
```

CLI
```bash
fatoora validate --invoice invoice.xml --profile zatca --format json \
  --previous-invoice-hash "$PREVIOUS_INVOICE_HASH"
```

The local profile implements all 257 business-rule assertions from SDK
`238-R3.4.8`, plus applicable signature, QR and predecessor checks. It preserves
warnings and partial reports. Standard invoices skip signature/QR checks under
this SDK profile. Local validation does not establish issuer trust or remote
acceptance. `Validator::validate_xml` and the default CLI profile
continue to check XSD only.
</details>

<details>
<summary>QR Generation & Reading</summary>

Rust
```rust
use fatoora_core::invoice::SignedInvoice;

let xml = std::fs::read_to_string("signed.xml")?;
let signed = SignedInvoice::from_xml(&xml)?;
let qr = signed.qr_code();
```

CLI
```bash
fatoora qr --invoice invoice.xml
fatoora qr --invoice signed.xml
fatoora qr --invoice signed.xml --fail-on-signed
fatoora qr-read --invoice signed.xml
```
</details>

<details>
<summary>Invoice Hash</summary>

Rust
```rust
use fatoora_core::invoice::compute_invoice_hash;

let xml = std::fs::read_to_string("invoice.xml")?;
let hash = compute_invoice_hash(&xml)?;
```

CLI
```bash
fatoora generate-hash --invoice invoice.xml
```
</details>

<details>
<summary>Invoice Request Payload</summary>

Rust
```rust
use fatoora_core::invoice::SignedInvoice;

let xml = std::fs::read_to_string("signed.xml")?;
let signed = SignedInvoice::from_xml(&xml)?;
let json = signed.to_submission_json(); // Has no credentials.
```

CLI
```bash
fatoora invoice-request --invoice signed.xml --api-request request.json
```
</details>

For discounts, mixed VAT, credit notes, and prepayments, see the
[invoice recipes](https://docs.fatoority.com/guides/invoice-recipes/).

## 🤝 Contributing

Contributions are always welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for more details.

## 🪧 Roadmap
- Increase test coverage to 100% (Inshallah)
- Expand bindings to other languages (subject to demand)
- PDF invoice generation

## Author 🤓

This project began as a personal undertaking, and 
continues to be developed and maintained by me [@mqqz](https://github.com/mqqz).

While this means development happens alongside other commitments, I do my
best to keep the project maintained and responsive to issues. Contributions,
feedback, and suggestions are always welcome.

If you or your team are working on fintech or ZATCA integrations and need help building
reliable scalable infrastructure, feel free to get in touch.

## 🔗 Relevant Links
- [ZATCA E-Invoicing Homepage](https://zatca.gov.sa/en/E-Invoicing/Pages/default.aspx)
- [ZATCA Fatoora SDK](https://sandbox.zatca.gov.sa/downloadSDK)
- [ZATCA API Sandbox](https://sandbox.zatca.gov.sa/IntegrationSandbox)

## License

This project's code is licensed under either the [MIT License](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option.

Third-party schemas, fixtures, templates, and dependencies retain their applicable
upstream licenses and notices. The project license does not relicense those materials.

See [third-party notices](THIRD_PARTY_NOTICES.md) for attribution, applicable
terms, and outstanding permission questions.
