use fatoora_core::invoice::ChainPosition;
use fatoora_core::invoice::validation::{Validator, ZatcaValidationOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = include_str!("../tests/fixtures/sdk-parity/cases/standard-invoice/input.xml");
    let options = ZatcaValidationOptions {
        // This sample has the hash of a first invoice. For a later one, use the hash you stored.
        previous_invoice_hash: Some(ChainPosition::first().previous_invoice_hash().clone()),
        evaluated_at: Some("2026-09-23T12:00:00+03:00".parse()?),
    };
    let validator = Validator::new();
    let report = validator.validate_zatca(xml, &options)?;
    assert!(report.is_valid());
    println!("{}", serde_json::to_string_pretty(&report)?);
    let rejected = validator.validate_zatca("<wrong/>", &options)?;
    assert!(rejected.has_errors());
    assert!(!rejected.is_valid());
    Ok(())
}
