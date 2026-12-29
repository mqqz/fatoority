//! Real HTTP through the blocking binding adapter. The gateway URL is installed
//! only in a child process, avoiding process-global environment races in tests.
mod support;
use base64ct::{Base64, Encoding};
use fatoora_ffi::common::ffi::Environment;
use fatoora_ffi::{
    api::ffi::*, common::ffi::BindingError, crypto::ffi::Config, invoice::ffi::SignedInvoice,
};
use httpmock::{Method::POST, MockServer};
use serde_json::json;
use support::{optional_written, written};

const SIMPLE: &[u8] =
    include_bytes!("../../fatoora-core/tests/fixtures/invoices/sample-simplified-invoice.xml");
const STANDARD: &[u8] = include_bytes!(
    "../../fatoora-core/tests/fixtures/sdk-parity/cases/standard-invoice/sdk-signed.xml"
);
fn ok<T>(value: Result<T, Box<BindingError>>) -> T {
    value.unwrap_or_else(|e| panic!("{}: {}", e.code(), written(|out| e.message(out))))
}

/// An answer that the application stored: its status and its whole body.
fn answered(status: u16, body: &[u8]) -> Box<HttpResponse> {
    ok(HttpResponse::new(status, body))
}

#[test]
fn blocking_http_contract() {
    if std::env::var_os("FATOORA_BINDING_HTTP_CHILD").is_some() {
        exercise_client();
        return;
    }
    let server = MockServer::start();
    let mut mocks = Vec::new();
    for (path, source, field, language, clearance) in [
        (
            "/invoices/reporting/single",
            SIMPLE,
            "reportingStatus",
            "ar",
            Some("0"),
        ),
        (
            "/invoices/clearance/single",
            STANDARD,
            "clearanceStatus",
            "en",
            Some("1"),
        ),
        ("/compliance/invoices", SIMPLE, "status", "en", None),
    ] {
        // Parse only to obtain fixture identity. The encoded document is checked
        // against the original bytes, independently of binding serialization.
        let invoice =
            fatoora_core::invoice::SignedInvoice::from_xml(std::str::from_utf8(source).unwrap())
                .unwrap();
        for (token, status, value) in [
            ("accepted", 202, "accepted"),
            ("rejected", 200, "rejected"),
            ("unknown", 200, "FUTURE"),
            ("http-error", 422, "rejected"),
        ] {
            let status_value = match (field, value) {
                ("reportingStatus", "accepted") => "REPORTED",
                ("reportingStatus", "rejected") => "NOT_REPORTED",
                ("clearanceStatus", "accepted") => "CLEARED",
                ("clearanceStatus", "rejected") => "NOT_CLEARED",
                ("status", "accepted") => "PASS",
                ("status", "rejected") => "ERROR",
                _ => value,
            };
            let mut body = json!({"validationResults":{"status":"PASS", "warningMessages":[{"code":"WARN", "message":"retained"}]}});
            if field == "status" {
                body["validationResults"][field] = status_value.into();
            } else {
                body[field] = status_value.into();
            }
            mocks.push(server.mock(|when, then| {
                let mut when = when.method(POST).path(path)
                    .header("Authorization", format!("Basic {}", Base64::encode_string(format!("{token}:secret").as_bytes())))
                    .header("Accept-Version", "V2").header("Accept-Language", language)
                    .json_body(json!({"uuid":invoice.uuid(), "invoiceHash":invoice.invoice_hash(), "invoice":Base64::encode_string(source)}));
                if let Some(value) = clearance { when = when.header("Clearance-Status", value); }
                let _ = when;
                then.status(status).json_body(body);
            }));
        }
    }
    let unexpected = server.mock(|_when, then| {
        then.status(500).body("unexpected request");
    });
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "blocking_http_contract", "--nocapture"])
        .env("FATOORA_BINDING_HTTP_CHILD", "1")
        .env("FATOORA_CONTRACT_ENDPOINT", server.base_url())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    for mock in mocks {
        mock.assert_calls(1);
    }
    unexpected.assert_calls(0);
}

fn exercise_client() {
    let config = ok(Config::new(Environment::NonProduction));
    let endpoint = std::env::var("FATOORA_CONTRACT_ENDPOINT").expect("parent supplies endpoint");
    let mut builder = ZatcaClientBuilder::new(&config);
    ok(builder.set_endpoint(endpoint.as_bytes()));
    let client = ok(builder.build());
    let mut simple = ok(SignedInvoice::from_xml(SIMPLE));
    let standard = ok(SignedInvoice::from_xml(STANDARD));
    // Also exercise the adapter from an already-entered Tokio runtime.
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        for token in ["accepted", "rejected", "unknown", "http-error"] {
            let production = ok(ProductionCsid::new(
                Environment::NonProduction,
                None,
                token.as_bytes(),
                b"secret",
            ));
            let compliance = ok(ComplianceCsid::new(
                Environment::NonProduction,
                None,
                token.as_bytes(),
                b"secret",
            ));
            for result in [
                client.report_simplified_invoice(&simple, &production, Some(b"ar")),
                client.clear_standard_invoice(&standard, &production, None),
                client.check_invoice_compliance(&simple, &compliance),
            ] {
                if token == "http-error" {
                    let error = result.err().expect("HTTP rejection must be an error");
                    assert_eq!(error.code(), 10);
                    let details: serde_json::Value =
                        serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
                    assert_eq!(details["http_status"], 422);
                    assert_eq!(
                        details["response"]["validationResults"]["warningMessages"][0]["code"],
                        "WARN"
                    );
                    continue;
                }
                let response = ok(result);
                assert_eq!(
                    response.http_status(),
                    Some(if token == "accepted" { 202 } else { 200 })
                );
                assert!(matches!(
                    (token, response.outcome()),
                    ("accepted", InvoiceOutcome::Accepted)
                        | ("rejected", InvoiceOutcome::Rejected)
                        | ("unknown", InvoiceOutcome::Unknown)
                ));
                assert_eq!(response.ensure_accepted().is_ok(), token == "accepted");
                let results = ok(response.validation_results());
                drop(response);
                let warning = ok(results.warning_message(0));
                drop(results);
                assert_eq!(
                    optional_written(|out| warning.message(out)).unwrap(),
                    "retained"
                );
            }
        }
    });
    let production = ok(ProductionCsid::new(
        Environment::NonProduction,
        None,
        b"accepted",
        b"secret",
    ));
    let compliance = ok(ComplianceCsid::new(
        Environment::NonProduction,
        None,
        b"accepted",
        b"secret",
    ));
    // Rejected calls must not make additional requests or consume the invoice.
    assert!(
        client
            .clear_standard_invoice(&simple, &production, None)
            .is_err()
    );
    assert!(
        client
            .report_simplified_invoice(&standard, &production, None)
            .is_err()
    );
    assert!(
        client
            .report_standard_invoice(&simple, &production, None)
            .is_err()
    );
    let wrong_env = ok(ProductionCsid::new(
        Environment::Simulation,
        None,
        b"accepted",
        b"secret",
    ));
    assert!(
        client
            .report_simplified_invoice(&simple, &wrong_env, None)
            .is_err()
    );
    assert_eq!(
        client
            .report_simplified_invoice(&simple, &production, Some(b"ar\0"))
            .err()
            .unwrap()
            .code(),
        1
    );
    assert_eq!(written(|out| ok(simple.xml(out))).as_bytes(), SIMPLE);
    written(|out| ok(simple.into_xml(out)));
    assert_eq!(
        client
            .report_simplified_invoice(&simple, &production, None)
            .err()
            .unwrap()
            .code(),
        1
    );
    assert_eq!(
        client
            .clear_standard_invoice(&simple, &production, None)
            .err()
            .unwrap()
            .code(),
        1
    );
    assert_eq!(
        client
            .check_invoice_compliance(&simple, &compliance)
            .err()
            .unwrap()
            .code(),
        1
    );
    assert!(client.request_production_csid(&compliance).is_err());
    let consumed = client.check_invoice_compliance(&simple, &compliance).err();
    assert!(consumed.unwrap().is_unsent());
}

#[test]
fn timeout_constructor_rejects_zero() {
    let config = ok(Config::new(Environment::NonProduction));
    ok(ZatcaClient::with_timeout(&config, 30_000));
    let err = ZatcaClient::with_timeout(&config, 0).err().unwrap();
    assert_eq!(err.code(), fatoora_core::ErrorKind::InvalidInput as i32);
    assert!(written(|out| err.message(out)).contains("timeout must be greater than zero"));
    let details: serde_json::Value =
        serde_json::from_str(&written(|out| err.details_json(out))).unwrap();
    assert_eq!(details["type"], "client_config");
    assert_eq!(details["reason"], "invalid_timeout");
}

#[test]
fn builder_settings_reach_the_client() {
    let config = ok(Config::new(Environment::NonProduction));
    let defaults = ok(ZatcaClientBuilder::new(&config).build());
    assert_eq!(defaults.timeout_ms(), 60_000);
    assert_eq!(defaults.connect_timeout_ms(), 10_000);
    assert_eq!(defaults.max_response_bytes(), 16 * 1024 * 1024);

    let server = MockServer::start();
    let answer = server.mock(|when, then| {
        when.method(POST).path("/zatca/production/csids");
        then.status(200)
            .json_body(json!({"requestID":1,"binarySecurityToken":"issued","secret":"issued"}));
    });
    let mut builder = ZatcaClientBuilder::new(&config);
    ok(builder.set_timeout(20_000));
    ok(builder.set_connect_timeout(5_000));
    ok(builder.set_max_response_bytes(1000));
    ok(builder.disable_proxy());
    ok(builder.set_endpoint(server.url("/zatca").as_bytes()));
    let client = ok(builder.build());
    assert_eq!(client.timeout_ms(), 20_000);
    assert_eq!(client.connect_timeout_ms(), 5_000);
    assert_eq!(client.max_response_bytes(), 1000);
    let compliance = ok(ComplianceCsid::new(
        Environment::NonProduction,
        Some(b"1"),
        b"token",
        b"secret",
    ));
    ok(client.request_production_csid(&compliance));

    // The builder can be used again, here with a limit below the size of the answer.
    ok(builder.set_max_response_bytes(10));
    let client = ok(builder.build());
    let error = client.request_production_csid(&compliance).err().unwrap();
    assert_eq!(error.code(), fatoora_core::ErrorKind::Network as i32);
    assert_eq!(
        details(&error),
        json!({"type":"api_response_too_large","http_status":200,"limit":10,"transient":false,"unsent":false,"resend_to_confirm":true})
    );

    // The mock server is the proxy here: the host itself does not exist.
    ok(builder.set_max_response_bytes(1000));
    ok(builder.set_endpoint(b"http://gateway.invalid/zatca"));
    ok(builder.set_proxy(server.base_url().as_bytes()));
    ok(ok(builder.build()).request_production_csid(&compliance));
    answer.assert_calls(3);
}

#[test]
fn builder_rejects_unusable_settings() {
    type Setting = fn(&mut ZatcaClientBuilder) -> Result<(), Box<BindingError>>;
    let settings: [(Setting, serde_json::Value); 7] = [
        (
            |b| b.set_timeout(0),
            json!({"type":"client_config","reason":"invalid_timeout"}),
        ),
        (
            |b| b.set_connect_timeout(0),
            json!({"type":"client_config","reason":"invalid_connect_timeout"}),
        ),
        (
            |b| b.set_max_response_bytes(0),
            json!({"type":"client_config","reason":"invalid_max_response_bytes"}),
        ),
        (
            |b| b.set_endpoint(b"gateway.example"),
            json!({"type":"client_config","reason":"invalid_endpoint"}),
        ),
        (
            |b| b.set_endpoint(b"http://gateway.example"),
            json!({"type":"client_config","reason":"insecure_endpoint"}),
        ),
        (
            |b| b.set_proxy(b"gateway.example"),
            json!({"type":"client_config","reason":"invalid_proxy"}),
        ),
        (
            |b| b.disable_sandbox_clearance(),
            json!({"type":"client_config","reason":"sandbox_only"}),
        ),
    ];
    let config = ok(Config::new(Environment::Production));
    for (set, mut expected) in settings {
        let mut builder = ZatcaClientBuilder::new(&config);
        ok(set(&mut builder));
        let error = builder.build().err().unwrap();
        assert_eq!(error.code(), fatoora_core::ErrorKind::InvalidInput as i32);
        expected["transient"] = false.into();
        expected["unsent"] = true.into();
        expected["resend_to_confirm"] = false.into();
        assert_eq!(details(&error), expected);
    }
    let mut builder = ZatcaClientBuilder::new(&config);
    assert!(builder.set_endpoint(b"\xff").is_err());
    assert!(builder.set_proxy(b"\xff").is_err());
}

fn details(error: &BindingError) -> serde_json::Value {
    serde_json::from_str(&written(|out| error.details_json(out))).unwrap()
}

#[test]
fn a_sent_response_is_kept_and_decoded() {
    let server = MockServer::start();
    let body = b"{\"message\":\"slow \xff\"}";
    server.mock(|when, then| {
        when.path_includes("/production/csids");
        then.status(429)
            .header("Retry-After", "30")
            .header("X-Request-Id", "abc-1")
            .body(body);
    });
    let config = ok(Config::new(Environment::NonProduction));
    let mut builder = ZatcaClientBuilder::new(&config);
    ok(builder.set_endpoint(server.base_url().as_bytes()));
    let client = ok(builder.build());
    let env = Environment::NonProduction;
    let compliance = ok(ComplianceCsid::new(env, Some(b"1"), b"token", b"secret"));
    let request = ok(client.prepare_request_production_csid(&compliance));
    let response = ok(client.send_production_request(&request));
    assert_eq!(response.status(), 429);
    assert!(response.is_complete());
    assert_eq!(ok(response.body()).as_slice(), body);
    assert_eq!(response.retry_after_seconds(), Some(30));
    let header = |name: &[u8]| optional_written(|out| response.header(name, out));
    assert_eq!(header(b"X-REQUEST-ID").as_deref(), Some("abc-1"));
    assert_eq!(header(b"missing"), None);
    assert_eq!(header(b"\xff"), None);
    let mut result = Ok(());
    let headers = written(|out| result = response.headers_json(out));
    ok(result);
    let error = request.decode_response(&response).err().unwrap();
    assert_eq!(error.http_status(), Some(429));
    assert_eq!(error.retry_after_seconds(), Some(30));
    assert!(error.is_transient() && !error.is_unsent());
    assert!(error.should_resend_to_confirm());

    // The languages with their own HTTP client build the same response.
    let rebuilt = ok(HttpResponse::received(429, headers.as_bytes(), body));
    let again = request.decode_response(&rebuilt).err().unwrap();
    assert_eq!(details(&again), details(&error));
    let limited = ok(HttpResponse::too_large(200, b"[]", b"{", 1));
    let broken = ok(HttpResponse::interrupted(200, b"[]", b"{", b"reset"));
    for (response, kind) in [
        (limited, "api_response_too_large"),
        (broken, "api_response_read"),
    ] {
        assert!(!response.is_complete());
        let error = request.decode_response(&response).err().unwrap();
        assert_eq!(details(&error)["type"], kind);
    }
    assert!(HttpResponse::received(200, b"{", b"").is_err());
    assert!(HttpResponse::interrupted(200, b"[]", b"", b"\xff").is_err());

    // Another client does not send it, nor say that it would.
    let other = ok(ZatcaClient::new(&config));
    let error = other.send_production_request(&request).err().unwrap();
    assert_eq!(details(&error)["reason"], "endpoint_mismatch");
    assert!(error.is_unsent() && error.http_status().is_none());
    assert!(!error.should_resend_to_confirm());
    assert!(other.ensure_endpoint(server.base_url().as_bytes()).is_err());
    // The endpoint has to be the same. An address below it is not enough.
    ok(client.ensure_endpoint(written(|out| ok(request.endpoint(out))).as_bytes()));
    assert!(
        client
            .ensure_endpoint(written(|out| ok(request.url(out))).as_bytes())
            .is_err()
    );
}

#[test]
fn a_wrong_input_of_a_request_is_unsent() {
    let env = Environment::NonProduction;
    let config = ok(Config::new(env));
    let mut builder = ZatcaClientBuilder::new(&config);
    ok(builder.set_endpoint(b"http://127.0.0.1:9"));
    let client = ok(builder.build());
    let compliance = ok(ComplianceCsid::new(env, Some(b"1"), b"token", b"secret"));
    let production = ok(ProductionCsid::new(env, None, b"token", b"secret"));
    let invoice = ok(SignedInvoice::from_xml(SIMPLE));
    let request = ok(client.prepare_request_production_csid(&compliance));
    for error in [
        client
            .report_simplified_invoice(&invoice, &production, Some(b"ar\0"))
            .err(),
        client
            .prepare_report_simplified_invoice(&invoice, &production, Some(b"\xff"))
            .err(),
    ] {
        let error = error.unwrap();
        assert_eq!(error.code(), fatoora_core::ErrorKind::InvalidInput as i32);
        assert!(error.is_unsent() && !error.is_transient());
        assert!(error.http_status().is_none());
        assert_eq!(
            details(&error),
            json!({"type":"binding_error","unsent":true})
        );
    }

    // These can come after a request, for example from its answer. They say nothing about it.
    for error in [
        SignedInvoice::from_xml(b"<nope/>").err(),
        SignedInvoice::from_xml(b"\0").err(),
        ProductionCsid::new(env, None, b"token\0", b"secret").err(),
        request.decode_response(&answered(0, b"")).err(),
    ] {
        let error = error.unwrap();
        assert!(!error.is_unsent());
        assert_ne!(details(&error)["unsent"], true);
    }
}

#[test]
fn every_kind_of_request_is_sent_and_decoded() {
    use fatoora_ffi::crypto::ffi::{CsrProperties, SigningKey};
    let server = MockServer::start();
    let answer = server.mock(|_when, then| {
        then.status(200).json_body(json!({
            "requestID": 1, "dispositionMessage": "ISSUED",
            "binarySecurityToken": "issued", "secret": "issued",
            "validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED",
        }));
    });
    let env = Environment::NonProduction;
    let config = ok(Config::new(env));
    let mut builder = ZatcaClientBuilder::new(&config);
    ok(builder.set_endpoint(server.base_url().as_bytes()));
    let client = ok(builder.build());
    let properties = include_bytes!(
        "../../fatoora-core/tests/fixtures/csr-configs/csr-config-example-EN.properties"
    );
    let key = ok(SigningKey::generate());
    let csr = ok(ok(CsrProperties::from_str(properties)).build(&key, env));
    let compliance = ok(ComplianceCsid::new(env, Some(b"1"), b"token", b"secret"));
    let production = ok(ProductionCsid::new(env, None, b"token", b"secret"));

    let request = ok(client.prepare_request_compliance_csid(&csr, b"123456"));
    let response = ok(client.send_compliance_request(&request));
    let issued = ok(request.decode_response(&response));
    assert_eq!(written(|out| ok(issued.secret(out))), "issued");

    let request = ok(client.prepare_request_production_csid(&compliance));
    let response = ok(client.send_production_request(&request));
    let issued = ok(request.decode_response(&response));
    assert_eq!(written(|out| ok(issued.secret(out))), "issued");

    let request = ok(client.prepare_renew_csid(&production, &csr, b"123456", None));
    let response = ok(client.send_renewal_request(&request));
    let outcome = ok(request.decode_response(&response));
    assert!(ok(outcome.production_csid()).is_some());
    // A request with an OTP cannot be sent again, which every language reads from the details.
    for (response, message) in [
        (
            ok(HttpResponse::too_large(200, b"[]", b"{", 1)),
            "the response is larger than 1 bytes",
        ),
        (
            ok(HttpResponse::interrupted(428, b"[]", b"{", b"reset")),
            "reset",
        ),
    ] {
        let error = request.decode_response(&response).err().unwrap();
        assert_eq!(
            details(&error),
            json!({"type":"api_credentials_response_lost","http_status":response.status(),"message":message,"transient":false,"unsent":false,"resend_to_confirm":false})
        );
        assert!(!error.is_transient() && !error.should_resend_to_confirm());
    }

    let invoice = ok(SignedInvoice::from_xml(SIMPLE));
    let request = ok(client.prepare_report_simplified_invoice(&invoice, &production, None));
    let response = ok(client.send_invoice_request(&request));
    let decoded = ok(request.decode_response(&response));
    assert!(matches!(decoded.outcome(), InvoiceOutcome::Accepted));
    answer.assert_calls(4);
}

#[test]
fn the_native_client_reports_a_standard_invoice_when_asked() {
    let server = MockServer::start();
    let disabled =
        include_str!("../../fatoora-core/tests/fixtures/clearance/specification-303.json");
    // Like the sandbox: this header decides the answer.
    let clearance = server.mock(|when, then| {
        when.path("/invoices/clearance/single")
            .header("Clearance-Status", "0");
        then.status(303).body(disabled);
    });
    let reporting = server.mock(|when, then| {
        when.path("/invoices/reporting/single")
            .header("Clearance-Status", "0");
        then.status(200)
            .body(r#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#);
    });
    let config = ok(Config::new(Environment::NonProduction));
    let mut builder = ZatcaClientBuilder::new(&config);
    ok(builder.set_endpoint(server.base_url().as_bytes()));
    ok(builder.disable_sandbox_clearance());
    let client = ok(builder.build());
    let env = Environment::NonProduction;
    let production = ok(ProductionCsid::new(env, None, b"token", b"secret"));
    let standard = ok(SignedInvoice::from_xml(STANDARD));
    let cleared = client.clear_standard_invoice(&standard, &production, None);
    assert!(cleared.err().unwrap().is_clearance_disabled());
    reporting.assert_calls(0);
    let response = ok(client.report_standard_invoice(&standard, &production, None));
    assert!(matches!(response.outcome(), InvoiceOutcome::Accepted));
    assert!(!response.cleared_invoice_xml_present());
    clearance.assert_calls(1);
    reporting.assert_calls(1);
}

#[test]
fn a_response_and_its_error_agree_on_sending_the_invoice_again() {
    let unclear = br#"{"validationResults":{}}"#;
    for (operation, status, expected) in [
        (InvoiceOperation::Reporting, 200, true),
        (InvoiceOperation::StandardReporting, 200, true),
        (InvoiceOperation::Clearance, 200, true),
        (InvoiceOperation::Compliance, 200, false),
        (InvoiceOperation::Reporting, 409, false),
    ] {
        let response = ok(ValidationResponse::decode_response(
            operation,
            &answered(status, unclear),
        ));
        assert_eq!(response.should_resend_to_confirm(), expected);
        let error = response.ensure_accepted().err();
        assert_eq!(
            error.is_some_and(|error| error.should_resend_to_confirm()),
            expected
        );
    }
    // Uncertain, but sending it again does not settle that.
    let conflict = ValidationResponse::decode_response(
        InvoiceOperation::StandardReporting,
        &answered(409, unclear),
    );
    let conflict = conflict.err().unwrap();
    assert!(!conflict.should_resend_to_confirm() && !conflict.is_transient());
}

#[test]
fn a_rejection_has_the_same_outcome_as_a_response_and_as_an_error() {
    let rejected = br#"{"validationResults":{"status":"ERROR"},"reportingStatus":"NOT_REPORTED"}"#;
    let operation = || InvoiceOperation::Reporting;
    let response = ok(ValidationResponse::decode_response(
        operation(),
        &answered(200, rejected),
    ));
    assert!(matches!(response.outcome(), InvoiceOutcome::Rejected));
    let error = response.ensure_accepted().err().unwrap();
    assert!(matches!(error.outcome(), Some(InvoiceOutcome::Rejected)));
    let error = ValidationResponse::decode_response(operation(), &answered(400, rejected))
        .err()
        .unwrap();
    assert!(matches!(error.outcome(), Some(InvoiceOutcome::Rejected)));
    let error = ValidationResponse::decode_response(operation(), &answered(503, rejected))
        .err()
        .unwrap();
    assert!(error.outcome().is_none());
}
