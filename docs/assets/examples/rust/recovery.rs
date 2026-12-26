use fatoora_core::api::{InvoiceOperation, ValidationResponse};
use std::{error::Error, fs, path::Path};

// --8<-- [start:store]
/// Keeps an answer. A database row with three columns works as well.
fn store(operation: InvoiceOperation, status: u16, body: &[u8]) -> Result<(), Box<dyn Error>> {
    fs::write("response.body", body)?;
    fs::write("response.json", serde_json::to_string(&(operation, status))?)?;
    Ok(())
}

/// Reads the answer again. This needs no client, invoice or credentials.
fn load() -> Result<ValidationResponse, Box<dyn Error>> {
    let (operation, status): (InvoiceOperation, u16) =
        serde_json::from_str(&fs::read_to_string("response.json")?)?;
    let body = fs::read("response.body")?;
    Ok(ValidationResponse::decode_response(operation, status, &body)?)
}
// --8<-- [end:store]

fn main() -> Result<(), Box<dyn Error>> {
    if Path::new("response.json").exists() {
        let response = load()?;
        println!("Outcome: {:?}", response.outcome());
        for message in response.validation_results().warning_messages() {
            println!("Warning: {}", message.code().unwrap_or("no code"));
        }
    } else {
        // This is where your HTTP client gets ZATCA's answer. We made this one up.
        let body = br#"{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                        "reportingStatus": "REPORTED"}"#;
        store(InvoiceOperation::Reporting, 200, body)?;
        println!("Stored the answer. Run this again to read it.");
    }
    Ok(())
}
