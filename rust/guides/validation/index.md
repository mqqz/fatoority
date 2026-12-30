# Validate an invoice

Source: https://docs.fatoority.com/rust/guides/validation/

Find mistakes before ZATCA does. Every check works offline. Which one you run depends on what you want to know:

| You want to | Use |
| --- | --- |
| Send an invoice | [The strict check](https://docs.fatoority.com/rust/guides/validation/#before-you-send-an-invoice), which fails unless the invoice passes |
| See what is wrong with an invoice | [The ZATCA check](https://docs.fatoority.com/rust/guides/validation/#run-the-zatca-check), which gives you a report |
| Know only that the XML has the right structure | [The schema check](https://docs.fatoority.com/rust/guides/validation/#check-only-the-schema) |

You need [a project with the package installed](https://docs.fatoority.com/rust/#set-up-a-project) and
a sample invoice:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/previous-hash.txt
```

The example prints the report as JSON, so add `serde_json`:

```sh
cargo add serde_json
```

## Run the ZATCA check

The ZATCA check runs the business rules and checks the signature, the QR code and the previous invoice hash.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/rust/validation.rs):

```rust title="src/main.rs"
use fatoora_core::invoice::validation::{Validator, ZatcaValidationOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let validator = Validator::new();
    let xml = std::fs::read_to_string("invoice.xml")?;
    if std::env::args().any(|arg| arg == "--zatca") {
        let options = ZatcaValidationOptions {
            previous_invoice_hash: Some(
                std::fs::read_to_string("previous-hash.txt")?.parse()?,
            ),
            ..Default::default()
        };
        let report = validator.validate_zatca(&xml, &options)?;
        println!("{}", serde_json::to_string_pretty(&report)?);
        if !report.is_valid() {
            std::process::exit(1);
        }
    } else {
        validator.validate_xml(&xml)?;
        println!("XSD valid");
    }
    Ok(())
}

```

Run it:

```sh
cargo run -- --zatca
```

This sample is **not signed**, so the report lists signature and QR errors. That is
expected here. Run it on [an invoice you signed](https://docs.fatoority.com/rust/guides/invoice-signing/) to see it pass.

The previous hash is the hash of the invoice before this one. In your
application, take it from your own records, not from the invoice you are checking.

## Read the report

| Result | What to do |
| --- | --- |
| Valid | Continue. Keep any warnings. |
| Not valid, with errors | Fix the invoice data. Each finding has a rule code and a message. |
| Not valid, but no errors | The check is incomplete. Usually the previous hash is missing. |

Check `ZatcaValidationReport::is_valid` first,
then go through the findings of each stage.

## Before you send an invoice

**New in 0.9** The report is for finding mistakes, and it is easy to forget to read it. As the last step
before you store and send a signed invoice, use the strict check instead. It takes the signed invoice and its
[place in the chain](https://docs.fatoority.com/rust/reference/invoice-model/#chain-position), and fails unless the invoice passes:

```rust
match Validator::new().validate_for_issuance(&signed, &position, Timestamp::now()) {
    Ok(validated) => {
        for warning in validated.warnings() {
            println!("{}: {}", warning.code(), warning.message());
        }
        let invoice = validated.invoice(); // store its xml(), then send it
    }
    Err(error) => {
        for finding in error.findings() {
            eprintln!("{}: {}", finding.code(), finding.message());
        }
    }
}
```

Besides the ZATCA check, it compares the invoice counter and the certificate with the invoice.
To keep a record of the check, store the [issuance report](https://docs.fatoority.com/rust/reference/invoice-validation/#issuance-report).
The result and the error both have it.
See the [strict check](https://docs.fatoority.com/rust/reference/invoice-validation/#issuance) for the details.

## Check only the schema

The schema check is quick, and tells you that the XML has the structure of UBL 2.1. It does not run the
business rules, so an invoice that passes can still be rejected.

Run the same program without `--zatca`:

```sh
cargo run
```

It prints `XSD valid`.

## Next

- [What local validation proves](https://docs.fatoority.com/rust/concepts/validation/), and what only ZATCA can tell
- [Send the invoice to ZATCA](https://docs.fatoority.com/rust/guides/api/)
- [Validation reference](https://docs.fatoority.com/rust/reference/invoice-validation/)
