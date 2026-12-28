//! Issue 167: a client error has a stable name, the same as in the details of the bindings.

use fatoora_core::api::{
    ClientStateProblem, HttpResponse, InvoiceOperation, ValidationResponse, ZatcaError,
};
use fatoora_core::{Error, ErrorKind};

fn checked(error: ZatcaError, code: &str) {
    assert_eq!(error.code(), code);
    let details: serde_json::Value =
        serde_json::from_str(&Error::from(error).details_json()).unwrap();
    assert_eq!(details["type"], code);
}

#[test]
fn the_code_is_the_type_of_the_details() {
    let operation = InvoiceOperation::Reporting;
    let decode = |status: u16, body: &[u8]| {
        ValidationResponse::decode_response(operation, &HttpResponse::new(status, [], body))
            .unwrap_err()
    };
    checked(decode(400, b"{}"), "api_response");
    checked(decode(200, b"<html>"), "api_response_decode");
    checked(decode(200, &[0xff]), "api_response_encoding");
    let cut = HttpResponse::new(200, [], "{").interrupted("lost");
    checked(
        ValidationResponse::decode_response(operation, &cut).unwrap_err(),
        "api_response_read",
    );
    let unclear = br#"{"validationResults":{}}"#;
    let unclear =
        ValidationResponse::decode_response(operation, &HttpResponse::new(200, [], unclear))
            .unwrap();
    checked(unclear.ensure_accepted().unwrap_err(), "api_not_accepted");
    let disabled = include_bytes!("fixtures/clearance/specification-303.json");
    let disabled = ValidationResponse::decode_response(
        InvoiceOperation::Clearance,
        &HttpResponse::new(303, [], disabled),
    );
    checked(disabled.unwrap_err(), "api_clearance_disabled");

    checked(ZatcaError::NetworkError("timed out".into()), "network");
    checked(ZatcaError::ConnectFailed("refused".into()), "network");
    checked(ZatcaError::InvalidResponse("no".into()), "invalid_response");
    checked(ZatcaError::Http("no".into()), "http");
    checked(
        ZatcaError::ClientState(ClientStateProblem::MissingRequestId),
        "client_state",
    );
    checked(
        ZatcaError::ResponseTooLarge {
            http_status: 200,
            limit: 1,
        },
        "api_response_too_large",
    );
    checked(
        ZatcaError::CredentialsResponseLost {
            http_status: None,
            message: "lost".into(),
        },
        "api_credentials_response_lost",
    );
}

#[test]
fn the_code_is_finer_than_the_kind() {
    let lost = ZatcaError::NetworkError("timed out".into());
    let refused = ZatcaError::ResponseTooLarge {
        http_status: 200,
        limit: 1,
    };
    assert_eq!(lost.kind(), ErrorKind::Network);
    assert_eq!(refused.kind(), ErrorKind::Network);
    assert_ne!(lost.code(), refused.code());
}
