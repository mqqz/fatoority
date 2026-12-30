//! Workflow 5: what to do when something goes wrong depends on what went wrong.
use crate::support::*;
use fatoora_core::Timestamp;
use fatoora_core::api::{InvoiceOutcome, ValidationResponse, ZatcaError};
use fatoora_core::invoice::validation::{IssuanceOutcome, IssuanceValidationError, Validator};
use fatoora_core::invoice::{ChainPosition, InvoiceSubType, InvoiceType, SignedInvoice};
use serde_json::json;
use std::time::Duration;

/// The next step for an invoice that was submitted, as in "Sending an invoice again" of the
/// API client reference.
#[derive(Debug, PartialEq)]
enum NextStep {
    /// ZATCA has it.
    Done,
    /// ZATCA refused it: issue a corrected document with a place of its own in the chain.
    Correct,
    /// Send the same signed XML again, not before this time has passed.
    SendAgain(Option<Duration>),
    /// Nothing was sent and it would fail again, or ZATCA refused the request and not the
    /// invoice. Someone has to look at it.
    Investigate,
}

fn next_step(result: std::result::Result<ValidationResponse, ZatcaError>) -> NextStep {
    match result {
        Ok(response) => match response.outcome() {
            InvoiceOutcome::Accepted | InvoiceOutcome::Duplicate => NextStep::Done,
            InvoiceOutcome::Rejected => NextStep::Correct,
            // ZATCA answered, but not clearly. That is no rejection.
            _ if response.should_resend_to_confirm() => NextStep::SendAgain(None),
            _ => NextStep::Investigate,
        },
        // ZATCA may have it, or it never left.
        Err(error) if error.should_resend_to_confirm() || error.is_transient() => {
            NextStep::SendAgain(error.retry_after())
        }
        // A rejection with HTTP 400 is an error, and has the outcome of one with HTTP 200.
        Err(error) if error.outcome() == Some(InvoiceOutcome::Rejected) => NextStep::Correct,
        Err(_) => NextStep::Investigate,
    }
}

async fn report(gateway: &Gateway, device: &Device, invoice: &SignedInvoice) -> NextStep {
    let client = gateway.client();
    next_step(
        client
            .report_simplified_invoice(invoice, &device.credentials, None)
            .await,
    )
}

/// An invoice that fails here was never issued, so the corrected one takes the same place.
#[test]
fn a_local_failure_uses_no_place_in_the_chain() -> Result<()> {
    let device = device();
    let position = ChainPosition::first();
    // The builder names the missing field.
    let incomplete = sale(SIMPLIFIED, position.clone())?.id(" ").build();
    assert!(incomplete.unwrap_err().to_string().contains("Id"));

    // The strict check finds what the builder does not know: the place in the chain is taken.
    let signed = sale(SIMPLIFIED, position.clone())?
        .build()?
        .sign(&device.signer)?;
    let taken = ChainPosition::after_invoice(&signed)?;
    let now = Timestamp::now();
    let error = Validator::new()
        .validate_for_issuance(&signed, &taken, now)
        .unwrap_err();
    let IssuanceValidationError::Invalid(report) = &error else {
        panic!("{error}")
    };
    assert_eq!(report.outcome(), IssuanceOutcome::Rejected);
    let codes: Vec<_> = error.findings().map(|f| f.code()).collect();
    assert_eq!(codes, ["PIH_MISMATCH", "ICV_MISMATCH"]);

    let corrected = sale(SIMPLIFIED, taken.clone())?
        .build()?
        .sign(&device.signer)?;
    Validator::new().validate_for_issuance(&corrected, &taken, now)?;
    Ok(())
}

#[tokio::test]
async fn each_answer_has_its_own_next_step() -> Result<()> {
    let device = device();
    let invoice = sale(SIMPLIFIED, ChainPosition::first())?
        .build()?
        .sign(&device.signer)?;
    let rejected = json!({"validationResults": {"status": "ERROR", "errorMessages": [
        {"code": "BR-KSA-08", "message": "Seller identification is wrong"}
    ]}, "reportingStatus": "NOT_REPORTED"});
    let accepted = json!({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED"});
    // A status that nobody knows is no rejection.
    let unclear = json!({"validationResults": {"status": "PASS"}, "reportingStatus": "PENDING"});
    let cases = [
        ("reported", answer(200, accepted), NextStep::Done),
        (
            "already reported",
            answer(409, rejected.clone()),
            NextStep::Done,
        ),
        (
            "definitive rejection",
            answer(400, rejected.clone()),
            NextStep::Correct,
        ),
        (
            "rejection with HTTP 200",
            answer(200, rejected),
            NextStep::Correct,
        ),
        ("not clear", answer(200, unclear), NextStep::SendAgain(None)),
        (
            "no JSON",
            Answer::Http(200, vec![], "<html>".into()),
            NextStep::SendAgain(None),
        ),
        ("no answer", Answer::Lost, NextStep::SendAgain(None)),
        (
            "too many requests",
            Answer::Http(429, vec![("Retry-After", "30".into())], String::new()),
            NextStep::SendAgain(Some(Duration::from_secs(30))),
        ),
        (
            "server error",
            answer(503, json!({})),
            NextStep::SendAgain(None),
        ),
        (
            "wrong credentials",
            answer(401, json!({})),
            NextStep::Investigate,
        ),
    ];
    for (name, answer, expected) in cases {
        let gateway = Gateway::start([answer]);
        assert_eq!(
            report(&gateway, &device, &invoice).await,
            expected,
            "{name}"
        );
        // Whatever happened, the SDK sent it once.
        assert_eq!(gateway.requests().len(), 1, "{name}");
    }
    Ok(())
}

/// A connection that was never made is the only failure without doubt.
#[tokio::test]
async fn an_unsent_request_is_not_an_uncertain_one() -> Result<()> {
    let device = device();
    let invoice = sale(SIMPLIFIED, ChainPosition::first())?
        .build()?
        .sign(&device.signer)?;
    let client = offline_client();
    let error = client
        .report_simplified_invoice(&invoice, &device.credentials, None)
        .await
        .unwrap_err();
    assert!(matches!(error, ZatcaError::ConnectFailed(_)), "{error}");
    assert!(error.is_unsent() && error.is_transient());
    assert!(!error.should_resend_to_confirm());
    assert_eq!(next_step(Err(error)), NextStep::SendAgain(None));

    // The wrong kind of invoice is refused before anything is sent, and stays wrong.
    let standard = sale(STANDARD, ChainPosition::first())?
        .build()?
        .sign(&device.signer)?;
    let error = client
        .report_simplified_invoice(&standard, &device.credentials, None)
        .await
        .unwrap_err();
    assert!(error.is_unsent() && !error.is_transient());
    Ok(())
}

/// A rejected invoice was issued: it keeps its counter and hash, and the next document follows
/// it. The corrected document has a new UUID and place.
#[tokio::test]
async fn a_correction_is_a_new_document() -> Result<()> {
    let device = device();
    let first = ChainPosition::first();
    let rejected = sale(SIMPLIFIED, first)?.build()?.sign(&device.signer)?;
    let body = json!({"validationResults": {"status": "ERROR"}, "reportingStatus": "NOT_REPORTED"});
    let accepted = json!({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED"});
    let gateway = Gateway::start([answer(400, body), answer(200, accepted)]);
    assert_eq!(
        report(&gateway, &device, &rejected).await,
        NextStep::Correct
    );

    let next = ChainPosition::after_invoice(&rejected)?;
    let corrected = sale(SIMPLIFIED, next.clone())?
        .build()?
        .sign(&device.signer)?;
    let now = Timestamp::now();
    Validator::new().validate_for_issuance(&corrected, &next, now)?;
    assert_eq!(corrected.data().invoice_counter(), 2);
    assert_ne!(corrected.uuid(), rejected.uuid());
    assert_eq!(report(&gateway, &device, &corrected).await, NextStep::Done);
    Ok(())
}

/// A credit or debit note is no answer to a rejection. It changes an invoice that was issued
/// and stays valid, and names it. When the law asks for one is not for the SDK to say.
#[test]
fn a_note_changes_an_accepted_invoice() -> Result<()> {
    let device = device();
    let original = sale(SIMPLIFIED, ChainPosition::first())?
        .build()?
        .sign(&device.signer)?;
    let mut last = original.clone();
    for kind in [
        InvoiceType::CreditNote(InvoiceSubType::Simplified),
        InvoiceType::DebitNote(InvoiceSubType::Simplified),
    ] {
        let position = ChainPosition::after_invoice(&last)?;
        let signed = note(kind, position.clone(), &original)?
            .build()?
            .sign(&device.signer)?;
        let now = Timestamp::now();
        Validator::new().validate_for_issuance(&signed, &position, now)?;
        assert_eq!(
            signed.data().billing_references()[0].id(),
            original.data().id()
        );
        // Amounts stay positive.
        assert_eq!(
            signed.totals().payable_amount(),
            original.totals().payable_amount()
        );
        last = signed;
    }
    assert_eq!(last.data().invoice_counter(), 3);
    Ok(())
}
