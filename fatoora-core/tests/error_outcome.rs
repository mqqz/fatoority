//! Issue 168: a rejection is found in one way, whether it is a response or an error.

use fatoora_core::Error;
use fatoora_core::api::{
    HttpResponse, InvoiceOperation, InvoiceOutcome, ValidationResponse, ZatcaError,
};

const REJECTED: &[u8] =
    br#"{"validationResults":{"status":"ERROR"},"reportingStatus":"NOT_REPORTED"}"#;

fn details(error: ZatcaError) -> serde_json::Value {
    serde_json::from_str(&Error::from(error).details_json()).unwrap()
}

#[test]
fn a_rejection_has_the_same_outcome_with_http_200_and_400() {
    let operation = InvoiceOperation::Reporting;
    let response =
        ValidationResponse::decode_response(operation, &HttpResponse::new(200, [], REJECTED))
            .unwrap();
    assert_eq!(response.outcome(), InvoiceOutcome::Rejected);
    let not_accepted = response.ensure_accepted().unwrap_err();
    assert_eq!(not_accepted.outcome(), Some(InvoiceOutcome::Rejected));
    assert_eq!(details(not_accepted)["outcome"], "rejected");

    let refused =
        ValidationResponse::decode_response(operation, &HttpResponse::new(400, [], REJECTED))
            .unwrap_err();
    assert!(matches!(refused, ZatcaError::Response(_)));
    assert_eq!(refused.outcome(), Some(InvoiceOutcome::Rejected));
    assert!(!refused.should_resend_to_confirm());
    let details = details(refused);
    assert_eq!(details["type"], "api_response");
    assert_eq!(details["outcome"], "rejected");
}

#[test]
fn an_answer_without_a_clear_verdict_is_unknown() {
    let operation = InvoiceOperation::Reporting;
    let unclear = br#"{"validationResults":{}}"#;
    let refused =
        ValidationResponse::decode_response(operation, &HttpResponse::new(400, [], unclear))
            .unwrap_err();
    assert_eq!(refused.outcome(), Some(InvoiceOutcome::Unknown));

    // An HTTP 400 that says that the invoice is reported contradicts itself.
    let accepted = br#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;
    let refused =
        ValidationResponse::decode_response(operation, &HttpResponse::new(400, [], accepted))
            .unwrap_err();
    assert_eq!(refused.outcome(), Some(InvoiceOutcome::Unknown));
    assert!(!refused.should_resend_to_confirm());

    let response =
        ValidationResponse::decode_response(operation, &HttpResponse::new(200, [], unclear))
            .unwrap();
    let not_accepted = response.ensure_accepted().unwrap_err();
    assert_eq!(not_accepted.outcome(), Some(InvoiceOutcome::Unknown));
    assert!(not_accepted.should_resend_to_confirm());
}

#[test]
fn an_error_that_is_no_readable_answer_has_no_outcome() {
    let operation = InvoiceOperation::Reporting;
    // The body of an HTTP 429 or 5xx does not count: ZATCA may have the invoice. Nor does that
    // of an HTTP 401, which is about the credentials.
    for status in [401, 403, 404, 429, 500, 503] {
        let error = ValidationResponse::decode_response(
            operation,
            &HttpResponse::new(status, [], REJECTED),
        )
        .unwrap_err();
        assert_eq!(error.outcome(), None, "{status}");
        assert!(details(error).get("outcome").is_none(), "{status}");
    }
    // Not JSON.
    let error =
        ValidationResponse::decode_response(operation, &HttpResponse::new(400, [], b"<html>"))
            .unwrap_err();
    assert_eq!(error.outcome(), None);
    let error =
        ValidationResponse::decode_response(operation, &HttpResponse::new(200, [], b"<html>"))
            .unwrap_err();
    assert_eq!(error.outcome(), None);

    let network = ZatcaError::NetworkError("timed out".into());
    assert_eq!(network.outcome(), None);
    assert!(details(network).get("outcome").is_none());
}

/// `ensure_accepted` makes no such error, but the variant is public.
#[test]
fn an_error_that_is_made_from_an_accepted_answer_says_so() {
    let accepted = br#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;
    for (status, outcome, name) in [
        (200, InvoiceOutcome::Accepted, "accepted"),
        (409, InvoiceOutcome::Duplicate, "duplicate"),
    ] {
        let response = ValidationResponse::decode_response(
            InvoiceOperation::Reporting,
            &HttpResponse::new(status, [], accepted),
        )
        .unwrap();
        assert_eq!(response.outcome(), outcome);
        let error = ZatcaError::NotAccepted(Box::new(response));
        assert_eq!(error.outcome(), Some(outcome));
        assert_eq!(details(error)["outcome"], name);
    }
}
