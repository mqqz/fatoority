//! Responses kept by an application and decoded later, through the public API only.
mod common;
mod recovery {
    include!("../../docs/assets/examples/rust/recovery.rs");

    pub fn run() -> Result<Option<ValidationResponse>, Box<dyn Error>> {
        let stored = Path::new("response.json").exists();
        main()?;
        stored.then(load).transpose()
    }

    /// What the example reads after it stored `response`.
    pub fn restart(
        operation: InvoiceOperation,
        response: &HttpResponse,
    ) -> Result<ValidationResponse, Box<dyn Error>> {
        store(operation, response)?;
        load()
    }
}

use fatoora_core::ErrorKind;
use fatoora_core::api::{
    CsidCredentials, HttpResponse, InvoiceOperation, InvoiceOutcome, ProductionCsid,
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
        .prepare_report_simplified_invoice(&invoice, &credentials, None)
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
    // The same body, but it is not known to be the whole answer.
    let details = std::fs::read_to_string("response.json").unwrap();
    assert_eq!(details, r#"["Reporting",200,true,null,null]"#);
    std::fs::write("response.json", details.replace("true", "false")).unwrap();
    assert!(recovery::run().unwrap_err().to_string().contains("200"));

    // What the application does with an error, before and after it stored the response.
    let facts = |result: Result<ValidationResponse, ZatcaError>| match result {
        Ok(response) => format!("{:?}", response.outcome()),
        Err(error) => {
            let limit = match &error {
                ZatcaError::ResponseTooLarge { limit, .. } => Some(*limit),
                _ => None,
            };
            format!(
                "{} {limit:?} {:?} {} {} {:?}",
                error.code(),
                error.outcome(),
                error.is_transient(),
                error.should_resend_to_confirm(),
                error.retry_after(),
            )
        }
    };
    let wait = || [("Retry-After".to_owned(), "120".to_owned())];
    let dated = [
        ("Date", "Mon, 28 Dec 2026 10:00:00 GMT"),
        ("Retry-After", "Mon, 28 Dec 2026 10:01:30 GMT"),
    ]
    .map(|(name, value)| (name.to_owned(), value.to_owned()));
    let accepted = r#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;
    use InvoiceOperation::{Clearance, Reporting};
    for (operation, response, expected) in [
        (
            Reporting,
            HttpResponse::new(200, [], accepted).too_large(16),
            "api_response_too_large Some(16) None false true None",
        ),
        (
            Clearance,
            HttpResponse::new(208, [], "{").interrupted("the connection was lost"),
            "api_response_read None None true true None",
        ),
        (
            Reporting,
            HttpResponse::new(429, wait(), "slow down"),
            "api_response None None true true Some(120s)",
        ),
        (
            Reporting,
            HttpResponse::new(429, dated, "").too_large(16),
            "api_response None None true true Some(90s)",
        ),
        (
            Reporting,
            HttpResponse::new(409, wait(), "{").too_large(16),
            "api_response_too_large Some(16) None false false None",
        ),
        (Reporting, HttpResponse::new(409, [], ""), "Duplicate"),
    ] {
        let before = facts(ValidationResponse::decode_http_response(
            operation, &response,
        ));
        assert_eq!(before, expected, "{response:?}");
        let after = facts(
            recovery::restart(operation, &response)
                .map_err(|error| *error.downcast::<ZatcaError>().unwrap()),
        );
        assert_eq!(after, before, "{response:?}");
    }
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

/// The body of an incomplete response can look like a whole answer, or be empty.
#[test]
fn a_stored_incomplete_response_never_gives_an_outcome() {
    use InvoiceOperation::*;
    let accepted = r#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED","clearanceStatus":"CLEARED"}"#;
    for operation in [Reporting, Clearance, Compliance, StandardReporting] {
        for body in ["", "{", accepted] {
            for (status, body_matters) in [
                (200, true),
                (202, true),
                (208, true),
                (303, operation == Clearance),
                (400, true),
                (401, false),
                (409, true),
                (429, false),
                (503, false),
            ] {
                let context = format!("{operation:?} {status} {body:?}");
                let headers = || [("retry-after".to_owned(), "7".to_owned())];
                let stored = || HttpResponse::new(status, headers(), body);

                let cut = stored().interrupted("lost");
                assert!(!cut.is_complete());
                let error = ValidationResponse::decode_http_response(operation, &cut).unwrap_err();
                let too_large =
                    ValidationResponse::decode_http_response(operation, &stored().too_large(5))
                        .unwrap_err();
                if body_matters {
                    assert!(
                        matches!(&error, ZatcaError::ResponseRead { http_status, message }
                            if *http_status == status && message == "lost"),
                        "{context}: {error:?}"
                    );
                    assert!(
                        matches!(too_large, ZatcaError::ResponseTooLarge { http_status, limit: 5 }
                            if http_status == status),
                        "{context}: {too_large:?}"
                    );
                } else {
                    // The status says enough, and the partial body is left out.
                    let ZatcaError::Response(response) = &error else {
                        panic!("{context}: {error:?}");
                    };
                    assert_eq!((response.http_status(), response.body()), (status, ""));
                    assert_eq!(error.retry_after(), Some(std::time::Duration::from_secs(7)));
                    assert_eq!(format!("{error:?}"), format!("{too_large:?}"));
                }

                // A complete response gives the same as its status and body.
                let whole = ValidationResponse::decode_http_response(operation, &stored());
                let plain = ValidationResponse::decode_response(operation, status, body.as_bytes());
                assert_eq!(whole.is_ok(), plain.is_ok(), "{context}");
                if let (Ok(whole), Ok(plain)) = (whole, plain) {
                    assert_eq!(format!("{whole:?}"), format!("{plain:?}"));
                }
            }
        }
    }
}

/// Issue 153: the 409 of a simplified report is a duplicate only with its whole body.
#[test]
fn a_report_409_that_broke_off_asks_for_the_same_request_once_more() {
    let operation = InvoiceOperation::Reporting;
    let cut = HttpResponse::new(409, [], "{").interrupted("lost");
    let error = ValidationResponse::decode_http_response(operation, &cut).unwrap_err();
    assert!(matches!(
        error,
        ZatcaError::ResponseRead {
            http_status: 409,
            ..
        }
    ));
    // Nothing is left to find out about the invoice, but the same request gets the answer.
    assert!(!error.should_resend_to_confirm());
    assert!(error.is_transient());

    let complete =
        ValidationResponse::decode_http_response(operation, &HttpResponse::new(409, [], ""));
    assert_eq!(complete.unwrap().outcome(), InvoiceOutcome::Duplicate);
}
