use fatoora_core::api::{HttpResponse, InvoiceOperation, ValidationResponse};
use std::{error::Error, fs, path::Path};

// --8<-- [start:store]
/// What you need to read an answer again, next to its body.
type Details = (InvoiceOperation, u16, bool, Option<usize>, Option<u64>);

/// Keeps an answer, also one that broke off or is too large. A database row
/// with six columns works as well.
fn store(
    operation: InvoiceOperation,
    response: &HttpResponse,
) -> Result<(), Box<dyn Error>> {
    let details: Details = (
        operation,
        response.status(),
        response.is_complete(),
        response.exceeded_limit(),
        response.retry_after().map(|wait| wait.as_secs()),
    );
    fs::write("response.body", response.body())?;
    fs::write("response.json", serde_json::to_string(&details)?)?;
    Ok(())
}

/// Reads the answer again. This needs no client, invoice or credentials. An
/// incomplete answer gives the same kind of error as before, and never the
/// outcome of the part that arrived.
fn load() -> Result<ValidationResponse, Box<dyn Error>> {
    let (operation, status, is_complete, exceeded_limit, retry_after): Details =
        serde_json::from_str(&fs::read_to_string("response.json")?)?;
    // An error keeps how long the server asked you to wait.
    let headers = retry_after
        .map(|seconds| ("retry-after".to_owned(), seconds.to_string()));
    let mut response =
        HttpResponse::new(status, headers, fs::read("response.body")?);
    if let Some(limit) = exceeded_limit {
        response = response.too_large(limit);
    } else if !is_complete {
        response = response.interrupted("the stored answer broke off");
    }
    Ok(ValidationResponse::decode_response(operation, &response)?)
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
        // `client.send(&request)` gives you ZATCA's
        // answer. We made this one up.
        let body = br#"{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                        "reportingStatus": "REPORTED"}"#;
        store(
            InvoiceOperation::Reporting,
            &HttpResponse::new(200, [], body),
        )?;
        println!("Stored the answer. Run this again to read it.");
    }
    Ok(())
}
