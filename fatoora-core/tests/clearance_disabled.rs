//! Reporting a standard invoice after ZATCA said that clearance is disabled, against a local
//! server and through the public API only.
mod common;

use fatoora_core::ErrorKind;
use fatoora_core::api::{
    ClearedInvoiceProblem, ClientStateProblem, CsidCredentials, HttpResponse, InvoiceOperation,
    InvoiceOutcome, ProductionCsid, ReportingStatus, ValidationResponse, ZatcaClient, ZatcaError,
};
use fatoora_core::config::Environment;
use fatoora_core::invoice::SignedInvoice;
use httpmock::{Method::POST, Mock, MockServer};
use serde_json::{Value, json};
use std::time::Duration;

const ENV: Environment = Environment::NonProduction;
/// The example of ZATCA's API specification.
const CLEARANCE_DISABLED: &str = include_str!("fixtures/clearance/specification-303.json");
const REPORTED: &str = r#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;

fn client(server: &MockServer) -> ZatcaClient {
    ZatcaClient::builder(ENV)
        .endpoint(server.base_url())
        .build()
        .unwrap()
}

fn credentials() -> ProductionCsid {
    CsidCredentials::new(ENV, None, "token", "secret")
}

/// Every standard invoice, credit note and debit note, or the simplified ones.
fn invoices(simplified: bool) -> Vec<(&'static str, SignedInvoice)> {
    let signer = common::fixture_signer();
    let found: Vec<_> = common::parity_invoices()
        .into_iter()
        .filter(|(_, invoice)| invoice.data().invoice_type().is_simplified() == simplified)
        .map(|(kind, invoice)| (kind, invoice.sign(&signer).unwrap()))
        .collect();
    let prefix = if simplified { "simplified" } else { "standard" };
    for kind in ["invoice", "credit", "debit"] {
        let name = format!("{prefix}-{kind}");
        assert!(found.iter().any(|(kind, _)| *kind == name), "{name}");
    }
    found
}

fn standard_invoice() -> SignedInvoice {
    invoices(false).remove(0).1
}

fn answer<'a>(server: &'a MockServer, path: &str, status: u16, body: &str) -> Mock<'a> {
    server.mock(|when, then| {
        when.method(POST).path(path);
        then.status(status)
            .header("location", "/invoices/reporting/single")
            .body(body);
    })
}

const CLEARANCE: &str = "/invoices/clearance/single";
const REPORTING: &str = "/invoices/reporting/single";

async fn clear(client: &ZatcaClient, invoice: &SignedInvoice) -> ZatcaError {
    client
        .clear_standard_invoice(invoice, &credentials(), None)
        .await
        .unwrap_err()
}

fn details(error: ZatcaError) -> Value {
    serde_json::from_str(&fatoora_core::Error::from(error).details_json()).unwrap()
}

#[tokio::test]
async fn the_same_document_is_reported_when_the_caller_asks_for_it() {
    for (kind, invoice) in invoices(false) {
        let server = MockServer::start_async().await;
        let clearance = answer(&server, CLEARANCE, 303, CLEARANCE_DISABLED);
        // Only this exact document, with the header for disabled clearance, is accepted.
        let reporting = server.mock(|when, then| {
            when.method(POST)
                .path(REPORTING)
                .header("Clearance-Status", "0")
                .header("Accept-Version", "V2")
                .header("accept-language", "ar")
                .header("Authorization", "Basic dG9rZW46c2VjcmV0")
                .body(invoice.to_submission_json());
            then.status(200).body(REPORTED);
        });
        let client = client(&server);

        let error = clear(&client, &invoice).await;
        assert!(matches!(error, ZatcaError::ClearanceDisabled(_)), "{kind}");
        clearance.assert();
        reporting.assert_calls(0);

        let response = client
            .report_standard_invoice(&invoice, &credentials(), Some("ar"))
            .await
            .unwrap();
        clearance.assert();
        reporting.assert();
        assert_eq!(response.outcome(), InvoiceOutcome::Accepted, "{kind}");
        response.ensure_accepted().unwrap();

        // Reported, not cleared: there is no invoice from ZATCA to give to the buyer.
        assert_eq!(
            response.reporting_status(),
            Some(&ReportingStatus::Reported)
        );
        assert_eq!(response.clearance_status(), None);
        assert_eq!(response.cleared_invoice_base64(), None);
        assert_eq!(response.cleared_invoice_xml().unwrap(), None);
        assert!(matches!(
            response.match_cleared_invoice(&invoice),
            Err(ZatcaError::ClearedInvoice {
                problem: ClearedInvoiceProblem::NotClearance,
                ..
            })
        ));
    }
}

#[test]
fn both_requests_have_the_same_document() {
    let server = MockServer::start();
    let client = client(&server);
    for (kind, invoice) in invoices(false) {
        let clearance = client
            .prepare_clear_standard_invoice(&invoice, &credentials(), None)
            .unwrap();
        let reporting = client
            .prepare_report_standard_invoice(&invoice, &credentials(), None)
            .unwrap();
        assert_eq!(clearance.operation(), InvoiceOperation::Clearance);
        assert_eq!(reporting.operation(), InvoiceOperation::StandardReporting);
        assert_eq!(reporting.request().url(), server.url(REPORTING));
        assert_eq!(clearance.request().body(), reporting.request().body());

        let sent = std::str::from_utf8(reporting.request().body()).unwrap();
        let sent = SignedInvoice::from_submission_json(sent).unwrap();
        assert_eq!(sent.xml(), invoice.xml(), "{kind}");
        assert_eq!(sent.uuid(), invoice.uuid(), "{kind}");
        assert_eq!(sent.invoice_hash(), invoice.invoice_hash(), "{kind}");
        let (sent, invoice) = (sent.data(), invoice.data());
        assert_eq!(sent.invoice_counter(), invoice.invoice_counter(), "{kind}");
        assert_eq!(
            sent.previous_invoice_hash(),
            invoice.previous_invoice_hash(),
            "{kind}"
        );
    }
}

#[test]
fn the_error_says_what_happened() {
    let decode = |body: &str| {
        ValidationResponse::decode_response(
            InvoiceOperation::Clearance,
            &HttpResponse::new(303, [], body.as_bytes()),
        )
        .unwrap_err()
    };
    let error = decode(CLEARANCE_DISABLED);
    assert_eq!(
        error.to_string(),
        "ZATCA did not clear the invoice: clearance is disabled (HTTP 303)"
    );
    assert_eq!(error.http_status(), Some(303));
    assert_eq!(error.kind(), ErrorKind::Api);
    // Clearing it again would give the same answer, and ZATCA did receive it.
    assert!(!error.is_transient());
    assert!(!error.is_unsent());
    assert_eq!(error.retry_after(), None);
    assert_eq!(
        details(error),
        json!({
            "type": "api_clearance_disabled", "http_status": 303, "body": CLEARANCE_DISABLED,
            "response": serde_json::from_str::<Value>(CLEARANCE_DISABLED).unwrap(),
            "transient": false, "unsent": false, "resend_to_confirm": false,
        })
    );
    // Code that handles every refusal finds the same details as for any other one.
    let mut other = details(decode(r#"{"message":"See other"}"#));
    other["type"] = "api_clearance_disabled".into();
    other["body"] = CLEARANCE_DISABLED.into();
    other["response"] = serde_json::from_str(CLEARANCE_DISABLED).unwrap();
    assert_eq!(details(decode(CLEARANCE_DISABLED)), other);
    // Without the spelling mistake, and with more fields.
    let corrected = CLEARANCE_DISABLED
        .replace("deactiviated", "deactivated")
        .replace('{', r#"{"status":303,"#);
    let ZatcaError::ClearanceDisabled(response) = decode(&corrected) else {
        panic!("{corrected}");
    };
    assert_eq!(response.body(), corrected);
}

/// The answers that the live test recorded.
#[test]
fn the_answers_of_the_sandbox_are_understood() {
    let error = ValidationResponse::decode_response(
        InvoiceOperation::Clearance,
        &HttpResponse::new(
            303,
            [],
            include_bytes!("fixtures/clearance/sandbox-303.json"),
        ),
    )
    .unwrap_err();
    assert!(matches!(error, ZatcaError::ClearanceDisabled(_)));

    let response = ValidationResponse::decode_response(
        InvoiceOperation::StandardReporting,
        &HttpResponse::new(
            202,
            [],
            include_bytes!("fixtures/clearance/sandbox-reported-202.json"),
        ),
    )
    .unwrap();
    assert_eq!(response.outcome(), InvoiceOutcome::Accepted);
    assert_eq!(
        response.reporting_status(),
        Some(&ReportingStatus::Reported)
    );
    assert_eq!(response.clearance_status(), None);
    assert_eq!(response.cleared_invoice_base64(), None);
}

#[tokio::test]
async fn the_time_to_wait_is_kept() {
    let server = MockServer::start_async().await;
    server.mock(|_, then| {
        then.status(303)
            .header("retry-after", "30")
            .body(CLEARANCE_DISABLED);
    });
    let error = clear(&client(&server), &standard_invoice()).await;
    assert!(matches!(error, ZatcaError::ClearanceDisabled(_)));
    assert_eq!(error.retry_after(), Some(Duration::from_secs(30)));
}

#[tokio::test]
async fn another_answer_never_means_that_clearance_is_disabled() {
    let invoice = standard_invoice();
    let list = format!("[{CLEARANCE_DISABLED}]");
    let wrapped = format!(r#"{{"error":{CLEARANCE_DISABLED}}}"#);
    let longer = CLEARANCE_DISABLED.replace("instead.", "instead, but not now.");
    // The mirror image, which the reporting endpoint is said to give.
    let enabled = r#"{"message":"Clearance is activated. Please use the /invoices/clearance/single endpoint instead."}"#;
    let mut answers: Vec<(u16, &str)> = [
        "",
        "<html>See other</html>",
        "{}",
        "null",
        r#"{"message":null}"#,
        r#"{"message":303}"#,
        r#"{"message":"See other"}"#,
        r#"{"message":"Clearance is deactivated."}"#,
        r#"{"message":"Please use the /invoices/reporting/single endpoint instead."}"#,
        r#"{"clearanceStatus":"NOT_CLEARED"}"#,
        "Clearance is deactivated. Please use the /invoices/reporting/single endpoint instead.",
        CLEARANCE_DISABLED.trim_end().trim_end_matches('}'),
        &list,
        &wrapped,
        &longer,
        enabled,
    ]
    .map(|body| (303, body))
    .to_vec();
    // The message with another status is not what ZATCA documents.
    answers.extend([301, 302, 307, 308, 400, 500, 503].map(|status| (status, CLEARANCE_DISABLED)));
    for (status, body) in answers {
        let server = MockServer::start_async().await;
        let clearance = answer(&server, CLEARANCE, status, body);
        let reporting = answer(&server, REPORTING, 200, REPORTED);
        let error = clear(&client(&server), &invoice).await;
        let ZatcaError::Response(response) = &error else {
            panic!("{status} {body}: {error:?}");
        };
        assert_eq!(response.http_status(), status);
        assert_eq!(response.body(), body);
        clearance.assert();
        // The redirect is not followed either.
        reporting.assert_calls(0);
    }
}

#[tokio::test]
async fn a_failure_never_reports_the_invoice() {
    let invoice = standard_invoice();
    let server = MockServer::start_async().await;
    let clearance = server.mock(|when, then| {
        when.path(CLEARANCE);
        then.status(303)
            .delay(Duration::from_secs(2))
            .body(CLEARANCE_DISABLED);
    });
    let reporting = answer(&server, REPORTING, 200, REPORTED);
    let impatient = ZatcaClient::builder(ENV)
        .endpoint(server.base_url())
        .timeout(Duration::from_millis(300))
        .build()
        .unwrap();
    let error = clear(&impatient, &invoice).await;
    assert!(matches!(error, ZatcaError::NetworkError(_)), "{error:?}");
    clearance.assert();
    reporting.assert_calls(0);
}

#[tokio::test]
async fn reporting_never_points_back_to_another_submission() {
    let invoice = standard_invoice();
    let server = MockServer::start_async().await;
    let clearance = answer(&server, CLEARANCE, 303, CLEARANCE_DISABLED);
    let reporting = answer(&server, REPORTING, 303, CLEARANCE_DISABLED);
    let client = client(&server);
    let error = client
        .report_standard_invoice(&invoice, &credentials(), None)
        .await
        .unwrap_err();
    // One request, and an ordinary error that no caller can take for the first one.
    assert!(matches!(&error, ZatcaError::Response(e) if e.http_status() == 303));
    assert!(!error.is_transient());
    clearance.assert_calls(0);
    reporting.assert_calls(1);

    for operation in [
        InvoiceOperation::Reporting,
        InvoiceOperation::StandardReporting,
        InvoiceOperation::Compliance,
    ] {
        let body = CLEARANCE_DISABLED.as_bytes();
        let error =
            ValidationResponse::decode_response(operation, &HttpResponse::new(303, [], body))
                .unwrap_err();
        assert!(matches!(error, ZatcaError::Response(_)), "{operation:?}");
    }
}

#[test]
fn a_conflict_is_not_taken_for_a_duplicate() {
    // The example of ZATCA's API specification, which describes simplified invoices.
    let body = br#"{"validationResults":{"infoMessages":[],"warningMessages":[],"errorMessages":[{"type":"ERROR","code":null,"category":null,"message":"Invoice was already Reported successfully earlier.","status":"ERROR"}],"status":"ERROR"},"reportingStatus":"NOT_REPORTED"}"#;
    let decode = |operation| {
        ValidationResponse::decode_response(operation, &HttpResponse::new(409, [], body))
    };
    let error = decode(InvoiceOperation::StandardReporting).unwrap_err();
    let ZatcaError::Response(response) = &error else {
        panic!("{error:?}");
    };
    let results = response.validation_response().unwrap().validation_results();
    assert_eq!(
        results.error_messages()[0].message(),
        Some("Invoice was already Reported successfully earlier.")
    );
    let simplified = decode(InvoiceOperation::Reporting).unwrap();
    assert_eq!(simplified.outcome(), InvoiceOutcome::Duplicate);
}

#[test]
fn each_request_only_takes_its_own_kind_of_invoice() {
    let server = MockServer::start();
    let client = client(&server);
    for (kind, simplified) in invoices(true) {
        let error = client
            .prepare_report_standard_invoice(&simplified, &credentials(), None)
            .unwrap_err();
        assert!(
            matches!(
                error,
                ZatcaError::ClientState(ClientStateProblem::InvoiceNotStandard)
            ),
            "{kind}"
        );
        assert!(error.is_unsent());
    }
    for (kind, standard) in invoices(false) {
        let error = client
            .prepare_report_simplified_invoice(&standard, &credentials(), None)
            .unwrap_err();
        assert!(
            matches!(
                error,
                ZatcaError::ClientState(ClientStateProblem::InvoiceNotSimplified)
            ),
            "{kind}"
        );
    }
    let elsewhere = CsidCredentials::new(Environment::Production, None, "token", "secret");
    let error = client
        .prepare_report_standard_invoice(&standard_invoice(), &elsewhere, None)
        .unwrap_err();
    assert!(matches!(
        error,
        ZatcaError::ClientState(ClientStateProblem::EnvironmentMismatch)
    ));
}

#[tokio::test]
async fn refused_credentials_are_an_unauthorized_error() {
    let server = MockServer::start_async().await;
    let reporting = answer(&server, REPORTING, 401, "");
    let error = client(&server)
        .report_standard_invoice(&standard_invoice(), &credentials(), None)
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unauthorized);
    reporting.assert();
}

#[test]
fn submission_checks_environment_then_scope_then_language() {
    let server = MockServer::start();
    let client = client(&server);
    let elsewhere = CsidCredentials::new(Environment::Production, None, "token", "secret");
    let simplified = &invoices(true)[0].1;
    let standard = standard_invoice();
    for (prepare, invoice, scope) in [
        (
            ZatcaClient::prepare_clear_standard_invoice
                as fn(&ZatcaClient, &SignedInvoice, &ProductionCsid, Option<&str>) -> _,
            simplified,
            ClientStateProblem::InvoiceNotStandard,
        ),
        (
            ZatcaClient::prepare_report_standard_invoice,
            simplified,
            ClientStateProblem::InvoiceNotStandard,
        ),
        (
            ZatcaClient::prepare_report_simplified_invoice,
            &standard,
            ClientStateProblem::InvoiceNotSimplified,
        ),
    ] {
        for (credentials, expected) in [
            (&elsewhere, ClientStateProblem::EnvironmentMismatch),
            (&credentials(), scope),
        ] {
            let error = prepare(&client, invoice, credentials, Some("fr")).unwrap_err();
            assert!(matches!(error, ZatcaError::ClientState(problem) if problem == expected));
        }
    }
}
