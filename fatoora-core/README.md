# fatoora-core: ZATCA Phase 2 SDK for Rust

Open-source Rust library for Saudi Arabian e-invoicing (Fatoora), and the core of
the [Fatoority](https://github.com/mqqz/fatoority) SDK. Generate, sign, validate
and submit ZATCA invoices in pure Rust, without Java or the official SDK.

- Standard and simplified tax invoices, credit notes, debit notes and prepayments
- Typed builders and UBL 2.1 XML generation with exact decimal VAT and totals
- Offline XSD and business-rule validation (all 257 rules of ZATCA SDK 238-R3.4.8)
- ECDSA signing, invoice hashes and QR code generation, with the key in memory or in an HSM or KMS
- CSR generation and device onboarding (compliance and production CSIDs)
- Async clearance and reporting client, or prepared requests for your own HTTP transport

The test suite includes property tests, fuzzing and recorded comparisons with the
official SDK. [Guides](https://docs.fatoority.com) ·
[API reference](https://docs.rs/fatoora-core) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

Also available as a [CLI](https://crates.io/crates/fatoora-cli) and for
[Python](https://pypi.org/project/fatoority/),
[JavaScript / TypeScript](https://www.npmjs.com/package/fatoority),
[C# / .NET](https://www.nuget.org/packages/Fatoority),
[Kotlin / Java / Android](https://central.sonatype.com/artifact/com.fatoority/fatoority),
[Dart / Flutter](https://pub.dev/packages/fatoority) and
[C / C++](https://crates.io/crates/fatoora-ffi).

> Fatoority is not affiliated with or endorsed by ZATCA (Zakat, Tax and Customs Authority).

## Installation

```sh
cargo add fatoora-core
```

## Quick start

Build a simplified invoice, sign it and check it against ZATCA's rules, all
offline. To try it without onboarding, use the demonstration
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples).

```rust
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::{Validator, ZatcaValidationOptions};
use fatoora_core::invoice::{
    Address, CountryCode, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, OtherId, Party,
    PaymentMeans, SellerRole, VatCategory, VatId,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Hash of the previous invoice; this is the fixed value for a device's first one.
    let previous_hash = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

    let seller = Party::<SellerRole>::new(
        "Example Store",
        Address::new(CountryCode::parse("SA")?, "Riyadh", "King Fahd Road", "1234", "12222")
            .with_additional_number("5678")
            .with_district("Olaya"),
        VatId::parse("399999999900003")?,
        Some(OtherId::with_scheme("7003339333", "CRN")),
    );
    let invoice = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-1001")
        .uuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d".parse()?)
        .issue_datetime("2026-10-26T09:00:00Z".parse()?)
        .currency("SAR".parse()?)
        .previous_invoice_hash(previous_hash.parse()?)
        .invoice_counter(1)
        .seller(seller)
        .payment_means(PaymentMeans::new("10"))
        .vat_category(VatCategory::Standard)
        .line_item(LineItem::new(
            "Notebook", "2".parse()?, "PCE", "50".parse()?, "15".parse()?, VatCategory::Standard,
        )?)
        .build()?;
    println!("{} {}", invoice.totals().tax_amount(), invoice.totals().payable_amount()); // 15 115

    // Sign with the certificate and key issued during onboarding.
    let signer = InvoiceSigner::from_pem(
        &std::fs::read_to_string("certificate.pem")?,
        &std::fs::read_to_string("private-key.pem")?,
    )?;
    let signed = invoice.sign(&signer)?;
    std::fs::write("signed.xml", signed.xml())?;
    println!("{}", signed.qr_code());

    // Run ZATCA's XSD and business rules locally before submitting.
    let options = ZatcaValidationOptions {
        previous_invoice_hash: Some(previous_hash.parse()?),
        ..Default::default()
    };
    let report = Validator::new().validate_zatca(signed.xml(), &options)?;
    println!("valid: {}", report.is_valid());
    Ok(())
}
```

## Submit to ZATCA

Report a simplified invoice (or clear a standard one with
`clear_standard_invoice`) using the credentials from onboarding. The client is
async; this example runs on Tokio.

```rust
use fatoora_core::api::{ClearanceMode, CsidCredentials, Production, ZatcaClient};
use fatoora_core::config::{Config, Environment};
use fatoora_core::invoice::xml::parse::parse_signed_invoice_xml;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let environment = Environment::NonProduction; // or Simulation, Production
    let client = ZatcaClient::new(Config::new(environment))?;
    let credentials = CsidCredentials::<Production>::new(
        environment, None, std::env::var("ZATCA_TOKEN")?, std::env::var("ZATCA_SECRET")?,
    );
    let invoice = parse_signed_invoice_xml(&std::fs::read_to_string("signed.xml")?)?;
    let response = client
        .report_simplified_invoice(&invoice, &credentials, ClearanceMode::Disabled, Some("en"))
        .await?;
    response.ensure_accepted()?; // A successful HTTP status alone is not acceptance.
    Ok(())
}
```

## Onboard a device

Generate the signing key and the certificate signing request that ZATCA exchanges
for a compliance CSID:

```rust
use fatoora_core::config::Environment;
use fatoora_core::csr::{CsrProperties, SigningKey};

let properties = CsrProperties::from_file("csr.properties")?;
let key = SigningKey::generate();
let csr = properties.build(&key, Environment::NonProduction)?;
std::fs::write("csr.pem", csr.to_pem()?)?;
std::fs::write("key.pem", key.to_pem()?)?;
```

## Guides

| Task | Guide |
| --- | --- |
| Build invoices, credit notes, discounts, mixed VAT | [Invoice creation](https://docs.fatoority.com/rust/guides/invoice-creation/), [recipes](https://docs.fatoority.com/rust/guides/invoice-recipes/) |
| Sign with a PEM key, or an HSM or cloud KMS | [Signing](https://docs.fatoority.com/rust/guides/invoice-signing/), [external signing](https://docs.fatoority.com/rust/guides/external-signing/) |
| Read validation reports | [Validation](https://docs.fatoority.com/rust/guides/validation/) |
| CSR, CSIDs, reporting and clearance | [CSR](https://docs.fatoority.com/rust/guides/csr/), [API requests](https://docs.fatoority.com/rust/guides/api/) |
| Tested scope against the official SDK | [SDK compatibility](https://docs.fatoority.com/development/sdk-parity/) |

Passing local validation does not establish certificate issuer trust or
acceptance by the ZATCA gateway.

## License

Licensed under either the [MIT License](https://github.com/mqqz/fatoority/blob/main/LICENSE-MIT)
or the [Apache License, Version 2.0](https://github.com/mqqz/fatoority/blob/main/LICENSE-APACHE),
at your option. Bundled schemas and ZATCA-derived validation rules keep their
upstream terms; see
[THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md).
