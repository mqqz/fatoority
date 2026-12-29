//! The response that an error keeps has the same decision as the error: never accepted.

use fatoora_core::api::{
    HttpResponse, InvoiceOperation, InvoiceOutcome, ValidationResponse, ZatcaError,
};
use {InvoiceOperation::*, InvoiceOutcome::*};

const ACCEPTED: &str = r#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED","clearanceStatus":"CLEARED"}"#;
const REJECTED: &str = r#"{"validationResults":{"status":"ERROR"},"reportingStatus":"NOT_REPORTED","clearanceStatus":"NOT_CLEARED"}"#;

/// The outcome of the error, then that of the response it keeps and whether to send it again.
fn refusal(
    operation: InvoiceOperation,
    status: u16,
    body: &str,
) -> (Option<InvoiceOutcome>, InvoiceOutcome, bool) {
    let error = ValidationResponse::decode_response(
        operation,
        &HttpResponse::new(status, [], body.as_bytes()),
    )
    .expect_err("an error status");
    let (outcome, resend) = (error.outcome(), error.should_resend_to_confirm());
    let ZatcaError::Response(http) = error else {
        panic!("{operation:?} {status}: {error:?}")
    };
    let nested = http.validation_response().unwrap();
    let not_accepted = nested
        .ensure_accepted()
        .expect_err("a refusal is not accepted");
    assert_eq!(not_accepted.outcome(), Some(nested.outcome()));
    // The error does not know its operation: a compliance check never asks to send again.
    let resend = resend && operation != Compliance;
    assert_eq!(
        nested.should_resend_to_confirm(),
        resend,
        "{operation:?} {status}"
    );
    assert_eq!(not_accepted.should_resend_to_confirm(), resend);
    (outcome, nested.outcome(), resend)
}

#[test]
fn a_refusal_cannot_look_accepted_through_the_nested_response() {
    for operation in [Reporting, StandardReporting, Clearance, Compliance] {
        let submitted = operation != Compliance;
        // HTTP 400 is about the invoice: a rejection if the body says so, and else unclear.
        assert_eq!(
            refusal(operation, 400, ACCEPTED),
            (Some(Unknown), Unknown, false)
        );
        assert_eq!(
            refusal(operation, 400, REJECTED),
            (Some(Rejected), Rejected, false)
        );
        // Another error status is no decision about the invoice, whatever the body says.
        for body in [ACCEPTED, REJECTED] {
            for status in [401, 403, 404] {
                assert_eq!(refusal(operation, status, body), (None, Unknown, false));
            }
            for status in [429, 500, 503] {
                assert_eq!(refusal(operation, status, body), (None, Unknown, submitted));
            }
        }
    }
}

#[test]
fn only_the_duplicate_status_of_the_operation_is_a_duplicate() {
    for body in [ACCEPTED, REJECTED, ""] {
        for (operation, status) in [(Reporting, 409), (Clearance, 208)] {
            let response = ValidationResponse::decode_response(
                operation,
                &HttpResponse::new(status, [], body.as_bytes()),
            )
            .unwrap();
            assert_eq!(response.outcome(), Duplicate, "{operation:?} {body}");
            response.ensure_accepted().unwrap();
        }
    }
    // ZATCA does not describe HTTP 409 as a duplicate for a standard invoice or a compliance
    // check, so a body that says that the invoice is accepted does not make it one.
    for operation in [StandardReporting, Clearance, Compliance] {
        for body in [ACCEPTED, REJECTED] {
            assert_eq!(refusal(operation, 409, body), (None, Unknown, false));
        }
    }
}

#[test]
fn a_success_status_is_what_the_body_says() {
    for operation in [Reporting, StandardReporting, Clearance, Compliance] {
        for status in [200, 202] {
            let decode = |body: &str| {
                ValidationResponse::decode_response(
                    operation,
                    &HttpResponse::new(status, [], body.as_bytes()),
                )
                .unwrap()
            };
            assert_eq!(decode(ACCEPTED).outcome(), Accepted);
            assert_eq!(decode(REJECTED).outcome(), Rejected);
            assert_eq!(decode(r#"{"validationResults":{}}"#).outcome(), Unknown);
        }
    }
}
