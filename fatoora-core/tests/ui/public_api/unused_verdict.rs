#![deny(unused_must_use)]
use fatoora_core::api::{InvoiceOperation, ValidationResponse};
use fatoora_core::invoice::validation::Validator;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let validator = Validator::new();
    ValidationResponse::decode_response(InvoiceOperation::Reporting, 200, b"{}")?;
    validator.validate_xml_report("<Invoice/>")?;
    validator.validate_zatca("<Invoice/>", &Default::default())?;
    Ok(())
}
