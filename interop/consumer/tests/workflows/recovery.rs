//! Workflow 3: an invoice outlives the program that issued it.
//!
//! Each function below stands for one run of the program. It gets a folder, the address of the
//! gateway and, only where it sends, the credentials. Nothing else survives.
use crate::support::*;
use fatoora_core::Timestamp;
use fatoora_core::api::{
    HttpResponse, InvoiceOperation, InvoiceOutcome, ProductionCsid, ValidationResponse, ZatcaError,
};
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{ChainPosition, SignedInvoice};
use serde_json::json;
use std::fs;
use std::path::Path;

/// Signs, checks and stores an invoice. The signer and the invoice are gone afterwards.
fn issue(folder: &Path) -> Result<ProductionCsid> {
    let device = device();
    let position = ChainPosition::first();
    let signed = sale(SIMPLIFIED, position.clone())?
        .build()?
        .sign(&device.signer)?;
    let now = Timestamp::now();
    let validated = Validator::new().validate_for_issuance(&signed, &position, now)?;
    fs::write(
        folder.join("submission.json"),
        validated.invoice().to_submission_json(),
    )?;
    Ok(device.credentials)
}

fn stored_invoice(folder: &Path) -> Result<SignedInvoice> {
    let json = fs::read_to_string(folder.join("submission.json"))?;
    Ok(SignedInvoice::from_submission_json(&json)?)
}

/// Sends the stored invoice once, and stores the answer before reading it.
async fn submit(
    folder: &Path,
    gateway: &Gateway,
    credentials: &ProductionCsid,
) -> Result<std::result::Result<InvoiceOutcome, ZatcaError>> {
    let client = gateway.client();
    let invoice = stored_invoice(folder)?;
    let request = client.prepare_report_simplified_invoice(&invoice, credentials, None)?;
    let response = match client.send(&request).await {
        Ok(response) => response,
        Err(error) => return Ok(Err(error)),
    };
    store(folder, request.operation(), &response)?;
    Ok(request.decode_response(&response).map(|r| r.outcome()))
}

fn store(folder: &Path, operation: InvoiceOperation, response: &HttpResponse) -> Result<()> {
    let evidence = serde_json::to_string(&(operation, response.status(), response.is_complete()))?;
    fs::write(folder.join("answer.json"), evidence)?;
    Ok(fs::write(folder.join("answer.body"), response.body())?)
}

/// Reads the stored answer. It needs neither a client nor the invoice.
fn stored_answer(folder: &Path) -> Result<ValidationResponse> {
    let evidence = fs::read_to_string(folder.join("answer.json"))?;
    let (operation, status, is_complete): (_, _, bool) = serde_json::from_str(&evidence)?;
    let mut response = HttpResponse::new(status, [], fs::read(folder.join("answer.body"))?);
    if !is_complete {
        response = response.interrupted("the stored answer broke off");
    }
    Ok(ValidationResponse::decode_http_response(
        operation, &response,
    )?)
}

#[tokio::test]
async fn a_lost_answer_is_resolved_by_sending_the_same_document() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let folder = folder.path();
    let credentials = issue(folder)?;
    let submission = fs::read(folder.join("submission.json"))?;
    let gateway = Gateway::start([
        Answer::Lost,
        // ZATCA kept the invoice the first time.
        answer(
            409,
            json!({"validationResults": {"status": "PASS"}, "reportingStatus": "NOT_REPORTED"}),
        ),
    ]);

    // ZATCA received the invoice, but the program cannot know that.
    let error = submit(folder, &gateway, &credentials).await?.unwrap_err();
    assert!(matches!(error, ZatcaError::NetworkError(_)), "{error}");
    assert_eq!(error.http_status(), None);
    assert!(!error.is_unsent());
    assert!(error.should_resend_to_confirm());
    assert!(!folder.join("answer.json").exists());
    // The SDK did not try again by itself.
    assert_eq!(gateway.requests().len(), 1);

    // The application decides to send it again, after a restart.
    let outcome = submit(folder, &gateway, &credentials).await?.unwrap();
    assert_eq!(outcome, InvoiceOutcome::Duplicate);

    // ZATCA got the same bytes twice: the ones that were stored before the first request.
    let requests = gateway.requests();
    assert_eq!(gateway.paths(), [REPORTING, REPORTING]);
    assert!(requests.iter().all(|request| request.body == submission));
    let restored = stored_invoice(folder)?;
    assert_eq!(requests[1].json()["uuid"], restored.uuid().as_str());
    assert_eq!(
        requests[1].json()["invoiceHash"],
        restored.invoice_hash().as_str()
    );
    assert_eq!(requests[1].json()["invoice"], restored.to_xml_base64());

    // After one more restart, the stored answer means the same.
    let answer = stored_answer(folder)?;
    assert_eq!(answer.outcome(), InvoiceOutcome::Duplicate);
    assert_eq!(answer.http_status(), Some(409));
    answer.ensure_accepted()?;
    // A duplicate counts as accepted, but its status is not `Reported`.
    assert_ne!(answer.reporting_status().unwrap().as_str(), "REPORTED");
    Ok(())
}

#[tokio::test]
async fn an_answer_that_breaks_off_is_kept_but_is_no_outcome() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let folder = folder.path();
    let credentials = issue(folder)?;
    let accepted = json!({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED"});
    let gateway = Gateway::start([
        Answer::CutOff(200, accepted.to_string()),
        answer(200, accepted),
    ]);

    let error = submit(folder, &gateway, &credentials).await?.unwrap_err();
    assert_eq!(error.http_status(), Some(200));
    assert!(error.should_resend_to_confirm());
    // The program keeps it, and after a restart it is still no outcome.
    let error = stored_answer(folder).unwrap_err().to_string();
    assert!(error.contains("200"), "{error}");

    let outcome = submit(folder, &gateway, &credentials).await?.unwrap();
    assert_eq!(outcome, InvoiceOutcome::Accepted);
    assert_eq!(stored_answer(folder)?.outcome(), InvoiceOutcome::Accepted);
    Ok(())
}

/// An application with its own HTTP client gives the SDK the answer with its headers.
#[test]
fn an_answer_from_another_http_client_keeps_the_time_to_wait() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let credentials = issue(folder.path())?;
    let invoice = stored_invoice(folder.path())?;
    let client = offline_client();
    let request = client.prepare_report_simplified_invoice(&invoice, &credentials, None)?;

    let headers = [("Retry-After".to_owned(), "120".to_owned())];
    let response = HttpResponse::new(429, headers, "");
    let error = request.decode_response(&response).unwrap_err();
    assert_eq!(error.retry_after().map(|wait| wait.as_secs()), Some(120));
    assert!(error.is_transient());
    // The shorter way has no headers.
    let error = request.decode(429, b"").unwrap_err();
    assert_eq!(error.retry_after(), None);
    Ok(())
}
