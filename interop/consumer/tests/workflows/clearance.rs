//! Workflow 4: standard invoices, with the functions that the guide shows.
use crate::onboarding::guide::{clear, clear_or_report};
use crate::support::*;
use base64ct::{Base64, Encoding};
use fatoora_core::Timestamp;
use fatoora_core::api::{
    ClearanceStatus, ClearedInvoiceProblem, HttpResponse, InvoiceOperation, InvoiceOutcome,
    ReportingStatus, ValidationResponse, ZatcaError,
};
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{ChainPosition, SignedInvoice};
use serde_json::{Value, json};

/// The example of ZATCA's API specification, with its spelling mistake.
const DISABLED: &str =
    include_str!("../../../../fatoora-core/tests/fixtures/clearance/specification-303.json");

/// A standard invoice, and the document that the gateway makes of it: the same invoice with
/// another signature and QR code.
fn invoice(device: &Device) -> Result<(SignedInvoice, String)> {
    let position = ChainPosition::first();
    let invoice = sale(STANDARD, position.clone())?.build()?;
    let stamped = invoice.clone().sign(&crate::support::device().signer)?;
    let signed = invoice.sign(&device.signer)?;
    let now = Timestamp::now();
    Validator::new().validate_for_issuance(&signed, &position, now)?;
    Ok((signed, stamped.xml().to_owned()))
}

fn cleared(xml: &str, warnings: Value) -> Value {
    json!({
        "validationResults": {
            "status": if warnings == json!([]) { "PASS" } else { "WARNING" },
            "warningMessages": warnings,
        },
        "clearanceStatus": "CLEARED",
        "clearedInvoice": Base64::encode_string(xml.as_bytes()),
    })
}

#[tokio::test]
async fn the_buyer_gets_the_invoice_that_came_back() -> Result<()> {
    let device = device();
    let (submitted, stamped) = invoice(&device)?;
    let warning = json!([{"code": "BR-KSA-98", "message": "Submitted late"}]);
    let gateway = Gateway::start([
        answer(200, cleared(&stamped, json!([]))),
        answer(202, cleared(&stamped, warning)),
    ]);
    let client = gateway.client();

    let for_buyer = clear(&client, &submitted, &device.credentials).await?;
    assert_eq!(for_buyer.as_deref(), Some(stamped.as_str()));
    assert_eq!(gateway.requests()[0].header("clearance-status"), Some("1"));

    // Warnings do not stop an invoice, and stay readable.
    let response = client
        .clear_standard_invoice(&submitted, &device.credentials, None)
        .await?;
    assert_eq!(response.outcome(), InvoiceOutcome::Accepted);
    let warnings = response.validation_results().warning_messages();
    assert_eq!(warnings[0].code(), Some("BR-KSA-98"));
    let matched = response.match_cleared_invoice(&submitted)?.unwrap();
    assert_eq!(matched.uuid(), submitted.uuid());
    assert_eq!(matched.invoice_hash(), submitted.invoice_hash());
    assert_ne!(matched.qr_code(), submitted.qr_code());
    Ok(())
}

#[test]
fn an_answer_for_another_invoice_is_noticed() -> Result<()> {
    let device = device();
    let (submitted, _) = invoice(&device)?;
    let (_, other) = invoice(&device)?;
    let body = cleared(&other, json!([])).to_string();
    let response = ValidationResponse::decode_response(
        InvoiceOperation::Clearance,
        &HttpResponse::new(200, [], body.as_bytes()),
    )?;
    // The invoice is cleared at ZATCA, so this is no reason to issue it again.
    response.ensure_accepted()?;
    let error = response.match_cleared_invoice(&submitted).unwrap_err();
    assert!(matches!(
        error,
        ZatcaError::ClearedInvoice {
            problem: ClearedInvoiceProblem::FieldMismatch(_),
            ..
        }
    ));
    Ok(())
}

#[tokio::test]
async fn a_duplicate_may_come_without_the_cleared_invoice() -> Result<()> {
    let device = device();
    let (submitted, stamped) = invoice(&device)?;
    let mut without = cleared(&stamped, json!([]));
    without.as_object_mut().unwrap().remove("clearedInvoice");
    let gateway = Gateway::start([
        answer(208, cleared(&stamped, json!([]))),
        answer(208, without),
    ]);
    let client = gateway.client();

    let found = clear(&client, &submitted, &device.credentials).await?;
    assert_eq!(found.as_deref(), Some(stamped.as_str()));

    // Accepted, but there is nothing for the buyer: `None`, and not an error or the sent XML.
    let missing = clear(&client, &submitted, &device.credentials).await?;
    assert_eq!(missing, None);
    Ok(())
}

#[tokio::test]
async fn a_duplicate_can_look_rejected_in_its_body() -> Result<()> {
    let device = device();
    let (submitted, _) = invoice(&device)?;
    let body = json!({"validationResults": {"status": "ERROR"}, "clearanceStatus": "NOT_CLEARED"});
    let gateway = Gateway::start([answer(208, body)]);
    let response = clear_or_report(&gateway.client(), &submitted, &device.credentials).await?;
    // The status of the body does not say `Cleared`, so look at the outcome.
    assert_eq!(response.outcome(), InvoiceOutcome::Duplicate);
    assert_eq!(
        response.clearance_status(),
        Some(&ClearanceStatus::NotCleared)
    );
    Ok(())
}

#[tokio::test]
async fn the_same_invoice_is_reported_while_clearance_is_disabled() -> Result<()> {
    let device = device();
    let (submitted, _) = invoice(&device)?;
    let gateway = Gateway::start([
        Answer::Http(303, vec![("Location", REPORTING.into())], DISABLED.into()),
        answer(
            200,
            json!({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED"}),
        ),
    ]);
    let response = clear_or_report(&gateway.client(), &submitted, &device.credentials).await?;

    assert_eq!(gateway.paths(), [CLEARANCE, REPORTING]);
    let requests = gateway.requests();
    assert_eq!(requests[0].body, requests[1].body);
    assert_eq!(requests[1].header("clearance-status"), Some("0"));
    // Reported, not cleared. There is nothing from ZATCA to give to the buyer.
    assert_eq!(
        response.reporting_status(),
        Some(&ReportingStatus::Reported)
    );
    assert_eq!(response.clearance_status(), None);
    assert!(response.match_cleared_invoice(&submitted).is_err());
    Ok(())
}

#[tokio::test]
async fn another_redirect_is_not_reported() -> Result<()> {
    let device = device();
    let (submitted, _) = invoice(&device)?;
    let gateway = Gateway::start([
        Answer::Http(
            303,
            vec![("Location", REPORTING.into())],
            "See other".into(),
        ),
        answer(200, json!({"reportingStatus": "REPORTED"})),
    ]);
    let error = clear_or_report(&gateway.client(), &submitted, &device.credentials)
        .await
        .unwrap_err();
    assert_eq!(error.http_status(), Some(303));
    assert!(!matches!(error, ZatcaError::ClearanceDisabled(_)));
    assert_eq!(gateway.paths(), [CLEARANCE]);
    Ok(())
}

/// The recorded answers of the sandbox, and one with a signature like that of the simulation
/// environment. See the README next to them for where they come from.
#[test]
fn recorded_answers_match_the_submitted_invoice() -> Result<()> {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fatoora-core/tests/fixtures/clearance"
    );
    let read = |name: &str| std::fs::read_to_string(format!("{folder}/{name}"));
    let submitted = SignedInvoice::from_xml(&read("submitted.xml")?)?;
    for (name, status, verifies) in [
        ("sandbox-202.json", 202, false),
        ("synthetic-200.json", 200, true),
    ] {
        let body = read(name)?;
        let operation = InvoiceOperation::Clearance;
        let response = ValidationResponse::decode_response(
            operation,
            &HttpResponse::new(status, [], body.as_bytes()),
        )?;
        let cleared = response.match_cleared_invoice(&submitted)?.unwrap();
        assert_eq!(cleared.verify_signature().is_ok(), verifies, "{name}");
    }
    Ok(())
}
