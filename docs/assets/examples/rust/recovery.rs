use fatoora_core::api::{HttpResponse, InvoiceOperation, ValidationResponse};
use std::{error::Error, fs, path::Path};

// --8<-- [start:store]
/// Keeps an answer, also one that broke off. A database row with four columns works as well.
fn store(operation: InvoiceOperation, response: &HttpResponse) -> Result<(), Box<dyn Error>> {
    let details = (operation, response.status(), response.is_complete());
    fs::write("response.body", response.body())?;
    fs::write("response.json", serde_json::to_string(&details)?)?;
    Ok(())
}

/// Reads the answer again. This needs no client, invoice or credentials. An answer that broke
/// off gives an error, and never the outcome of the part that arrived.
fn load() -> Result<ValidationResponse, Box<dyn Error>> {
    let (operation, status, is_complete): (InvoiceOperation, u16, bool) =
        serde_json::from_str(&fs::read_to_string("response.json")?)?;
    let mut response = HttpResponse::new(status, [], fs::read("response.body")?);
    if !is_complete {
        response = response.interrupted("the stored answer broke off");
    }
    Ok(ValidationResponse::decode_http_response(operation, &response)?)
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
        // `client.send(&request)` gives you ZATCA's answer. We made this one up.
        let body = br#"{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                        "reportingStatus": "REPORTED"}"#;
        store(InvoiceOperation::Reporting, &HttpResponse::new(200, [], body))?;
        println!("Stored the answer. Run this again to read it.");
    }
    Ok(())
}
