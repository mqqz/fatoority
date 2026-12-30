//! Workflow 1: a new device gets its credentials, with the functions that the guide shows.
use crate::support::*;
use fatoora_core::Timestamp;
use fatoora_core::api::ZatcaError;
use fatoora_core::csr::SigningKey;
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{ChainPosition, InvoiceSubType, InvoiceType};
use serde_json::json;

#[path = "../../../../docs/assets/examples/rust/onboarding.rs"]
#[allow(dead_code)] // The clearance workflow uses the other functions.
pub mod guide;

/// One sample of each document that the CSR allows. Samples are not issued: they take no place
/// in the chain of the device.
fn samples() -> Result<Vec<fatoora_core::invoice::FinalizedInvoice>> {
    use InvoiceSubType::{Simplified, Standard};
    let mut samples = Vec::new();
    for subtype in [Simplified, Standard] {
        let invoice = sale(InvoiceType::Tax(subtype), ChainPosition::first())?.build()?;
        // A note names an earlier invoice by its number.
        let original = invoice.clone().sign(&device().signer)?;
        for kind in [
            InvoiceType::CreditNote(subtype),
            InvoiceType::DebitNote(subtype),
        ] {
            samples.push(note(kind, ChainPosition::first(), &original)?.build()?);
        }
        samples.push(invoice);
    }
    Ok(samples)
}

/// The answers of ZATCA to a whole onboarding with `samples` compliance checks.
fn onboarding(samples: usize, last_check: Answer) -> Gateway {
    let csr = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = csr.clone();
    type Handler = Box<dyn FnOnce(&Request) -> Answer + Send>;
    let mut answers: Vec<Handler> = vec![Box::new(move |request| {
        *kept.lock().unwrap() = csr_in(request);
        answer(200, credentials_for(&csr_in(request), 1234, "ISSUED"))
    })];
    for _ in 1..samples {
        answers.push(Box::new(|_| {
            answer(200, json!({"validationResults": {"status": "PASS"}}))
        }));
    }
    answers.push(Box::new(|_| last_check));
    answers.push(Box::new(move |_| {
        answer(200, credentials_for(&csr.lock().unwrap(), 5678, "ISSUED"))
    }));
    Gateway::start_with(answers.into_iter())
}

#[tokio::test]
async fn a_new_device_can_issue_invoices() -> Result<()> {
    let key = SigningKey::generate();
    let csr = new_device(&key)?;
    let samples = samples()?;
    // A sample with warnings passes too.
    let warning = answer(
        202,
        json!({"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]}}),
    );
    let gateway = onboarding(samples.len(), warning);

    let credentials =
        guide::onboard(&gateway.client(), &csr, &key, "123456", samples.clone()).await?;

    let requests = gateway.requests();
    assert_eq!(requests.first().unwrap().path, "/compliance");
    assert_eq!(requests.first().unwrap().header("otp"), Some("123456"));
    assert!(requests[1..=6].iter().all(|r| r.path == COMPLIANCE));
    let last = requests.last().unwrap();
    assert_eq!(last.path, "/production/csids");
    assert_eq!(last.json(), json!({"compliance_request_id": "1234"}));
    assert_eq!(credentials.request_id(), Some("5678"));

    // The credentials are all that a device needs, besides its key, to issue an invoice.
    let signer = guide::signer(&credentials, SigningKey::from_pem(&key.to_pem()?)?)?;
    let position = ChainPosition::first();
    let signed = sale(SIMPLIFIED, position.clone())?.build()?.sign(&signer)?;
    let now = Timestamp::now();
    let validated = Validator::new().validate_for_issuance(&signed, &position, now)?;
    assert_eq!(validated.warnings().count(), 0);
    Ok(())
}

#[tokio::test]
async fn a_refused_sample_stops_the_onboarding() -> Result<()> {
    let key = SigningKey::generate();
    let refused = answer(
        400,
        json!({"validationResults": {"status": "ERROR", "errorMessages": [
            {"code": "BR-KSA-37", "message": "The seller address is not complete"}
        ]}}),
    );
    let gateway = onboarding(1, refused);
    let sample = samples()?.remove(0);

    let error = guide::onboard(
        &gateway.client(),
        &new_device(&key)?,
        &key,
        "123456",
        vec![sample],
    )
    .await
    .unwrap_err();

    // The reason is ZATCA's own message, and no production credentials were requested.
    let fatoora_core::Error::Api(ZatcaError::Response(response)) = error else {
        panic!("{error}")
    };
    let results = response.validation_response().unwrap().validation_results();
    assert_eq!(results.error_messages()[0].code(), Some("BR-KSA-37"));
    assert_eq!(gateway.paths(), ["/compliance", COMPLIANCE]);
    Ok(())
}
