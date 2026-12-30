# ZATCA Phase 2 Rust SDK

Source: https://docs.fatoority.com/rust/

Create, sign and validate a Saudi e-invoice (ZATCA Phase 2, Fatoora) in a few
minutes. This runs on your computer. You need no ZATCA account and no internet
connection after the install.

## Set up a project

```sh
cargo new zatca-demo && cd zatca-demo
cargo add fatoora-core --features uuid
cargo add uuid --features v4
```

Then download a practice certificate and key. They are public, so use them only
for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Your first invoice

This sells two notebooks at SAR 50 each, plus 15% VAT.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/sdk/rust/main.rs):

```rust title="src/main.rs"
// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
use fatoora_core::Timestamp;
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{
    Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceType,
    LineItem, OtherId, PaymentMeans, Seller, VatCategory,
};
use uuid::Uuid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The place of this invoice in the chain of the device. After the first
    // one, store the counter and hash of each invoice, and use
    // ChainPosition::after(counter, hash).
    let position = ChainPosition::first();

    // 1. Build the invoice. Totals and VAT are calculated for you.
    let address = Address::new(
        "SA".parse()?,
        "Riyadh",
        "King Fahd Road",
        "1234",
        "12222",
    )
    .with_additional_number("5678")
    .with_district("Olaya");
    let seller = Seller::new(
        "Example Store",
        address,
        "399999999900003".parse()?, // VAT number
        Some(OtherId::with_scheme("7003339333", "CRN")),
    );
    let item = LineItem::new(
        "Notebook",
        2.into(),
        "PCE",
        50.into(),
        15.into(),
        VatCategory::Standard,
    )?;
    let invoice =
        InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
            .id("INV-1001")
            .uuid(Uuid::new_v4().into())
            .issue_datetime(Timestamp::now().into())
            .currency("SAR".parse()?)
            .chain_position(position.clone())
            .seller(seller)
            .payment_means(PaymentMeans::new("10")) // 10 = cash
            .line_item(item)
            .build()?;
    let totals = invoice.totals();
    println!(
        "Net: {} SAR, VAT: {} SAR, payable: {} SAR",
        totals.line_extension(),
        totals.tax_amount(),
        totals.payable_amount()
    );

    // 2. Sign it. This adds the cryptographic stamp, the
    // invoice hash and the QR code.
    let signer = InvoiceSigner::from_pem(
        &std::fs::read_to_string("certificate.pem")?,
        &std::fs::read_to_string("private-key.pem")?,
    )?;
    let signed = invoice.sign(&signer)?;
    println!("Invoice hash: {}", signed.invoice_hash());
    println!("QR payload: {}...", &signed.qr_code()[..32]);

    // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
    // hash chain and certificate.
    let now = Timestamp::now();
    let validated = match Validator::new()
        .validate_for_issuance(&signed, &position, now)
    {
        Ok(validated) => validated,
        Err(error) => {
            for finding in error.findings() {
                eprintln!("{} {}", finding.code(), finding.message());
            }
            return Err(
                "Local ZATCA validation failed; nothing was saved".into()
            );
        }
    };
    for warning in validated.warnings() {
        println!("Warning: {} {}", warning.code(), warning.message());
    }
    println!("Local ZATCA validation: passed");

    std::fs::write("signed.xml", validated.invoice().xml())?;
    println!("Saved signed.xml");
    Ok(())
}

```

Run it:

```sh
cargo run
```

You should see:

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

`signed.xml` is a complete Phase 2 invoice, with its signature, hash and QR code.
Your hash will be different, because every invoice has its own ID and time.

## What happened

1. You gave the seller and the items, and fatoority calculated the VAT and wrote the XML.
2. Signing added the signature, the hash and the QR code.
3. The strict check ran all of ZATCA's business rules on your computer. It also compared the
   invoice with the certificate and with its place in the chain.

Nothing was sent to ZATCA. [How e-invoicing works](https://docs.fatoority.com/rust/concepts/e-invoicing/) explains the
signature, the chain and the two kinds of invoice in five minutes.

## Add it to your application

There is a complete example for [Axum](https://docs.fatoority.com/rust/guides/axum/), which also fits Actix Web and Rocket.

Wherever it runs, four things matter:

- Load the certificate and key once, when the application starts, and reuse the signer.
- Keep the counter and the last hash in your database, because every invoice contains the hash
  of the one before it. Lock the device while you issue an invoice, and save everything in one
  transaction.
- Store the signed XML exactly as you got it. Even formatting it breaks the signature.
- ZATCA must clear a standard (B2B) invoice before you give it to the buyer. You can hand over a
  simplified (B2C) invoice right away, and report it within 24 hours.

## Common errors

| You see | Do this |
| --- | --- |
| `the trait bound ... From<Uuid> is not satisfied` | Add the feature: `cargo add fatoora-core --features uuid`. |
| `the trait bound ... From<DateTime<Utc>> is not satisfied` | Convert the time [through `SystemTime`](https://docs.fatoority.com/rust/reference/package/#dates-and-times). |
| `use of moved value` after signing or building | `build` uses up the builder and `sign` uses up the invoice. Read what you need first. |
| `there is no reactor running` | The API client is `async`. Run it inside Tokio. |

[Fix common errors](https://docs.fatoority.com/rust/guides/troubleshooting/) has the errors from building, validating and
sending. For a ZATCA code such as `BR-KSA-98`, see
[ZATCA errors explained](https://fatoority.com/errors/).

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually. The library checks the schema and all 257
business rules of ZATCA's SDK, but ZATCA has the final word. See
[what local validation proves](https://docs.fatoority.com/rust/concepts/validation/).

**Which invoices can it create?** Standard (B2B) and simplified (B2C) tax invoices, credit notes,
debit notes and prepayments.

**Do I need Tokio?** Only for API requests. Building, signing and validating are not `async`.

**Does it compile to WebAssembly?** Yes, with some limits. See
[the package reference](https://docs.fatoority.com/rust/reference/package/).

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](https://docs.fatoority.com/rust/reference/xml-and-schemas/#licenses).

## Next

- [Send your first sandbox invoice](https://docs.fatoority.com/rust/guides/sandbox-walkthrough/)  
  One complete program that you run offline, then against ZATCA's test system.
- [Discounts, VAT and credit notes](https://docs.fatoority.com/rust/guides/invoice-recipes/)  
  Short recipes, with prepayments and other VAT rates.
- [Validate an invoice](https://docs.fatoority.com/rust/guides/validation/)  
  Check your own invoices, or those of another system.
- [Read the QR code](https://docs.fatoority.com/rust/guides/qr/)  
  Get its text and draw it on a receipt.
- [Create a CSR and private key](https://docs.fatoority.com/rust/guides/csr/)  
  The first step to register a device with ZATCA.
- [Report and clear invoices](https://docs.fatoority.com/rust/guides/api/)  
  Get credentials, send invoices and read the result.
- [Sign with an HSM or KMS](https://docs.fatoority.com/rust/guides/external-signing/)  
  Keep the private key out of your application.
- [Go live](https://docs.fatoority.com/rust/guides/go-live/)  
  Move from the sandbox to production.
