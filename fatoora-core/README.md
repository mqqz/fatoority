# fatoora-core: ZATCA Phase 2 SDK for Rust

fatoora-core is an open-source Rust crate for Saudi e-invoicing (Fatoora), and the core of
[fatoority](https://github.com/mqqz/fatoority). It builds, signs, checks and submits ZATCA invoices in Rust,
and it needs neither Java nor ZATCA's own SDK.

[Documentation](https://docs.fatoority.com/rust/) · [API reference](https://docs.rs/fatoora-core) · [Free ZATCA tools](https://fatoority.com/tools/) ·
[ZATCA errors explained](https://fatoority.com/errors/) · [Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

- Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL 2.1 XML
- VAT and totals, calculated with an exact `Decimal`
- Offline UBL 2.1 validation and ZATCA SDK 238-R3.4.8 business rules (257 assertion sites, 245 distinct rule IDs)
- Signatures, invoice hashes and QR codes, with the key in memory or in an HSM or KMS
- CSRs, and the compliance and production credentials (CSIDs) of a device
- Reporting and clearance, with an `async` client or prepared requests for your own

> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

## Installation

```sh
cargo add fatoora-core
```

You need Rust 1.92 or later. The crate works on Linux, macOS, Windows, Android and, without the HTTP
client, on `wasm32-unknown-unknown`. The `uuid` feature adds a conversion from `uuid::Uuid`.

fatoority is also a [command line tool](https://crates.io/crates/fatoora-cli) and a package for
[Python](https://pypi.org/project/fatoority/),
[JavaScript and TypeScript](https://www.npmjs.com/package/fatoority),
[C#](https://www.nuget.org/packages/Fatoority),
[Kotlin and Java](https://central.sonatype.com/artifact/com.fatoority/fatoority),
[Dart and Flutter](https://pub.dev/packages/fatoority) and
[C and C++](https://crates.io/crates/fatoora-ffi).

## Quick start

This program builds a simplified invoice, signs it and runs the strict check: the schema,
ZATCA's rules, the signature, the QR code, the certificate and the invoice's place in the chain.
Nothing is sent. You need fatoority 0.9 or later.

To try it without a ZATCA account, save
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples)
next to your program. They are public, so use them only for testing.

The example makes a new UUID for each invoice:

```sh
cargo add fatoora-core --features uuid
cargo add uuid --features v4
```

```rust
use fatoora_core::Timestamp;
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{
    Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, OtherId,
    PaymentMeans, Seller, VatCategory,
};
use uuid::Uuid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The device's first invoice. For the next one, use ChainPosition::after(counter, hash).
    let position = ChainPosition::first();

    let seller = Seller::new(
        "Example Store",
        Address::new("SA".parse()?, "Riyadh", "King Fahd Road", "1234", "12222")
            .with_additional_number("5678")
            .with_district("Olaya"),
        "399999999900003".parse()?, // VAT number
        Some(OtherId::with_scheme("7003339333", "CRN")),
    );
    let invoice = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-1001")
        .uuid(Uuid::new_v4().into())
        .issue_datetime(Timestamp::now().into())
        .currency("SAR".parse()?)
        .chain_position(position.clone())
        .seller(seller)
        .payment_means(PaymentMeans::new("10")) // 10 = cash
        .line_item(LineItem::new(
            "Notebook", 2.into(), "PCE", 50.into(), 15.into(), VatCategory::Standard,
        )?)
        .build()?;
    println!("{} {}", invoice.totals().tax_amount(), invoice.totals().payable_amount()); // 15 115

    // Sign with the certificate and key of your device.
    let signer = InvoiceSigner::from_pem(
        &std::fs::read_to_string("certificate.pem")?,
        &std::fs::read_to_string("private-key.pem")?,
    )?;
    let signed = invoice.sign(&signer)?;

    // The strict check returns an IssuanceValidationError if validation fails. Warnings are returned on success.
    let validated = Validator::new().validate_for_issuance(&signed, &position, Timestamp::now())?;
    for warning in validated.warnings() {
        println!("{} {}", warning.code(), warning.message());
    }
    std::fs::write("signed.xml", validated.invoice().xml())?;
    println!("{}", signed.qr_code());
    Ok(())
}
```

## Submit to ZATCA

This reports a simplified invoice. For a standard invoice, call `clear_standard_invoice`, and give
the buyer the XML that ZATCA returns. The client is `async` and needs Tokio
(`cargo add tokio --features macros,rt-multi-thread`).

```rust
use fatoora_core::api::{ProductionCsid, ZatcaClient};
use fatoora_core::config::Environment;
use fatoora_core::invoice::SignedInvoice;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let environment = Environment::NonProduction; // the sandbox; or Simulation, Production
    let client = ZatcaClient::new(environment)?;
    let credentials = ProductionCsid::new(
        environment, None, std::env::var("ZATCA_TOKEN")?, std::env::var("ZATCA_SECRET")?,
    );
    let invoice = SignedInvoice::from_xml(&std::fs::read_to_string("signed.xml")?)?;
    let response = client
        .report_simplified_invoice(&invoice, &credentials, Some("en"))
        .await?;
    response.ensure_accepted()?; // HTTP success alone is not acceptance.
    Ok(())
}
```

## Onboard a device

Create the private key and the certificate request (CSR) once per device. Start from the sample
[`csr.properties`](https://github.com/mqqz/fatoority/blob/main/docs/assets/examples/csr.properties):

```rust
use fatoora_core::config::Environment;
use fatoora_core::csr::{CsrProperties, SigningKey};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let properties = CsrProperties::from_file("csr.properties")?;
    let key = SigningKey::generate();
    let csr = properties.build(&key, Environment::NonProduction)?;
    std::fs::write("csr.pem", csr.to_pem()?)?;
    std::fs::write("key.pem", key.to_pem()?)?; // Keep this file secret.
    Ok(())
}
```

Then send ZATCA the CSR and an OTP, the one-time password that you get in the Fatoora portal, with
`request_compliance_csid`. Send your sample invoices with `check_invoice_compliance`, and get the
final credentials with `request_production_csid`. [API requests](https://docs.fatoority.com/rust/guides/api/) has the code.

## Guides

| Goal | Guide |
| --- | --- |
| Use it in a web service | [Axum](https://docs.fatoority.com/rust/guides/axum/) |
| Follow one invoice from start to sandbox | [Sandbox walkthrough](https://docs.fatoority.com/rust/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts and mixed VAT | [Invoice creation](https://docs.fatoority.com/rust/guides/invoice-creation/), [recipes](https://docs.fatoority.com/rust/guides/invoice-recipes/) |
| Sign with a PEM key, or with an HSM or cloud KMS | [Signing](https://docs.fatoority.com/rust/guides/invoice-signing/), [external signing](https://docs.fatoority.com/rust/guides/external-signing/) |
| Check invoices before you send them | [Validation](https://docs.fatoority.com/rust/guides/validation/), [what it proves](https://docs.fatoority.com/rust/concepts/validation/) |
| Create a CSR, get credentials, report and clear | [CSR](https://docs.fatoority.com/rust/guides/csr/), [API requests](https://docs.fatoority.com/rust/guides/api/) |
| Move to production and renew credentials | [Go live](https://docs.fatoority.com/rust/guides/go-live/) |
| Fix common errors | [Troubleshooting](https://docs.fatoority.com/rust/guides/troubleshooting/) |
| Look something up | [Rust crate](https://docs.fatoority.com/rust/reference/package/), [docs.rs](https://docs.rs/fatoora-core) |

## Good to know

| Topic | What to know |
| --- | --- |
| Amounts | `Decimal`. There is no conversion from `f64`, because it cannot hold most amounts exactly. |
| Ownership | `build` takes the builder and `sign` takes the invoice, also when they fail. Clone what you want to try again with. |
| Threads | Signers, keys, invoices and the client are `Send` and `Sync`. Create one `InvoiceSigner` and share it in an `Arc`. |
| Async | Only the client is `async`. In a server, run the checks in `tokio::task::spawn_blocking`. |
| Enums | Many are `#[non_exhaustive]`, so a `match` on them needs a `_` arm. |
| Timeout | A request can take 60 seconds. Use `ZatcaClient::with_timeout(environment, Duration::from_secs(30))` for another limit. |
| WebAssembly | There is no HTTP client and no clock. Use prepared requests, and pass the time to `sign_at` and to the checks. |
| No clear result | A timeout or server error can leave submission status unknown. The client does not retry automatically. Retry the same operation with the exact signed XML, without rebuilding or signing again. |
| Local checks | The ZATCA validation profile skips signature and QR stages for standard invoices. Local checks cannot establish certificate trust or predict acceptance. |

The tests include property tests, fuzzing and
[recorded comparisons with ZATCA's SDK](https://docs.fatoority.com/development/sdk-parity/). The
[benchmarks](https://docs.fatoority.com/benchmarks/) compare the speed.

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): UBL schema and ZATCA business rule checks
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Upgrading

Version 0.9 has breaking changes. Read [Upgrade from 0.8 to 0.9](https://docs.fatoority.com/rust/upgrading/0.9/) first. Older guides: [0.8](https://docs.fatoority.com/rust/upgrading/0.8/), [0.7](https://docs.fatoority.com/rust/upgrading/0.7/), [0.6](https://docs.fatoority.com/rust/upgrading/0.6/).

## License

The crate is licensed under the [MIT License](https://github.com/mqqz/fatoority/blob/main/LICENSE-MIT)
or the [Apache License, Version 2.0](https://github.com/mqqz/fatoority/blob/main/LICENSE-APACHE), at your
option. The UBL schemas, and the validation rules and messages from ZATCA's SDK, keep their own terms,
including LGPL v3. Read [THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md)
before you distribute them.
