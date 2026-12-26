//! Responses kept by an application and decoded later, through the public API only.
mod common;
mod recovery {
    include!("../../docs/assets/examples/rust/recovery.rs");

    pub fn run() -> Result<Option<ValidationResponse>, Box<dyn Error>> {
        let stored = Path::new("response.json").exists();
        main()?;
        stored.then(load).transpose()
    }
}

use fatoora_core::ErrorKind;
use fatoora_core::api::{
    ClearanceMode, CsidCredentials, InvoiceOperation, InvoiceOutcome, ProductionCsid,
    RenewalOutcome, ReportingStatus, ValidationResponse, ZatcaClient, ZatcaError,
};
use fatoora_core::config::{Config, Environment};
use serde::{Deserialize, Serialize};

/// A row of an application's own storage.
#[derive(Serialize, Deserialize)]
struct StoredResponse {
    operation: InvoiceOperation,
    status: u16,
    body: Vec<u8>,
}

/// Everything the application had before it stopped, dropped when this returns.
fn before_the_restart(status: u16, body: &[u8]) -> (Vec<u8>, String) {
    let client = ZatcaClient::new(Config::default()).unwrap();
    let invoice = common::dummy_finalized_invoice()
        .sign(&common::fixture_signer())
        .unwrap();
    let credentials = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
    let request = client
        .prepare_report_simplified_invoice(&invoice, &credentials, ClearanceMode::Disabled, None)
        .unwrap();
    // The application sent `request.request()` itself and got this response.
    let row = StoredResponse {
        operation: InvoiceOperation::Reporting,
        status,
        body: body.to_vec(),
    };
    (
        serde_json::to_vec(&row).unwrap(),
        format!("{:?}", request.decode(status, body)),
    )
}

#[test]
fn a_stored_response_decodes_the_same_after_a_restart() {
    for (status, body, outcome) in [
        (
            200,
            &br#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#[..],
            Some(InvoiceOutcome::Accepted),
        ),
        (409, b"", Some(InvoiceOutcome::Duplicate)),
        (503, b"\xffdown", None),
    ] {
        let (row, before) = before_the_restart(status, body);
        let row: StoredResponse = serde_json::from_slice(&row).unwrap();
        let after = ValidationResponse::decode_response(row.operation, row.status, &row.body);
        assert_eq!(format!("{after:?}"), before);
        assert_eq!(after.ok().map(|response| response.outcome()), outcome);
    }
}

#[test]
fn the_documented_example_reads_its_response_in_a_second_run() {
    let folder = std::env::temp_dir().join(format!("fatoora-recovery-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    std::env::set_current_dir(&folder).unwrap();
    assert!(recovery::run().unwrap().is_none());
    let response = recovery::run().unwrap().unwrap();
    assert_eq!(response.outcome(), InvoiceOutcome::Accepted);
    std::env::set_current_dir(std::env::temp_dir()).unwrap();
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_response_cannot_choose_its_own_context() {
    // A clearance answer that claims to be an accepted report.
    let forged = br#"{"http_status":409,"operation":"Reporting","validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;
    let response =
        ValidationResponse::decode_response(InvoiceOperation::Clearance, 200, forged).unwrap();
    assert_eq!(response.http_status(), Some(200));
    assert_eq!(response.outcome(), InvoiceOutcome::Unknown);
    assert_eq!(
        response.reporting_status(),
        Some(&ReportingStatus::Reported)
    );

    let forged = br#"{"env":"Production","requestID":1,"dispositionMessage":"ISSUED","binarySecurityToken":"token","secret":"secret"}"#;
    let credentials = ProductionCsid::decode_response(Environment::Simulation, 200, forged);
    assert_eq!(credentials.unwrap().env(), Environment::Simulation);
    let RenewalOutcome::Renewed(credentials) =
        RenewalOutcome::decode_response(Environment::Simulation, 200, forged).unwrap()
    else {
        panic!("expected production credentials");
    };
    assert_eq!(credentials.env(), Environment::Simulation);
}

#[test]
fn an_impossible_status_is_an_error() {
    let body = br#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;
    for status in [0, 99, 1000, u16::MAX] {
        let error = ValidationResponse::decode_response(InvoiceOperation::Reporting, status, body)
            .unwrap_err();
        assert!(matches!(error, ZatcaError::InvalidResponse(_)));
        assert_eq!(error.kind(), ErrorKind::Parse);
    }
}

#[test]
fn stored_operation_names_are_stable() {
    for (operation, name) in [
        (InvoiceOperation::Reporting, "\"Reporting\""),
        (InvoiceOperation::Clearance, "\"Clearance\""),
        (InvoiceOperation::Compliance, "\"Compliance\""),
        (InvoiceOperation::StandardReporting, "\"StandardReporting\""),
    ] {
        assert_eq!(serde_json::to_string(&operation).unwrap(), name);
        assert_eq!(
            serde_json::from_str::<InvoiceOperation>(name).unwrap(),
            operation
        );
    }
    assert!(serde_json::from_str::<InvoiceOperation>("\"Unknown\"").is_err());
}
