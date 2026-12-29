//! Portable binding contracts run natively so LLVM coverage includes the JS API.
mod support;
use base64ct::{Base64, Encoding};
use fatoora_ffi::common::ffi::Environment;
use fatoora_ffi::{
    api::ffi::*,
    common::ffi::BindingError,
    crypto::ffi::{Config, Csr, CsrProperties, SigningKey},
    invoice::ffi::SignedInvoice,
};
use serde_json::{Value, json};
use support::{optional_written, written};

const SIMPLE: &[u8] =
    include_bytes!("../../fatoora-core/tests/fixtures/invoices/sample-simplified-invoice.xml");
const STANDARD: &[u8] = include_bytes!(
    "../../fatoora-core/tests/fixtures/sdk-parity/cases/standard-invoice/sdk-signed.xml"
);
const CREDENTIALS: &[u8] =
    br#"{"requestID":123,"dispositionMessage":"ISSUED","binarySecurityToken":"new-token","secret":"new-secret"}"#;
fn ok<T>(result: Result<T, Box<BindingError>>) -> T {
    result.unwrap_or_else(|e| panic!("{}: {}", e.code(), written(|out| e.message(out))))
}
fn csr() -> Box<Csr> {
    let props = ok(CsrProperties::from_str(include_bytes!(
        "../../fatoora-core/tests/fixtures/csr-configs/csr-config-example-EN.properties"
    )));
    let key = ok(SigningKey::from_der(include_bytes!(
        "../../fatoora-core/tests/fixtures/sdk-parity/credentials/private-key.der"
    )));
    ok(props.build(&key, Environment::Simulation))
}
fn headers(value: String) -> Vec<(String, String)> {
    serde_json::from_str(&value).unwrap()
}
fn header(values: &[(String, String)], name: &str, expected: &str) {
    assert_eq!(
        values
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str()),
        Some(expected)
    );
}

/// An answer that the application stored: its status and its whole body.
fn answered(status: u16, body: &[u8]) -> Box<HttpResponse> {
    ok(HttpResponse::new(status, body))
}

#[test]
fn prepared_invoices_own_wire_data_and_decode_operation_specific_outcomes() {
    let config = ok(Config::new(Environment::NonProduction));
    let client = ok(ZatcaClient::new(&config));
    let production = ok(ProductionCsid::new(
        Environment::NonProduction,
        None,
        b"token",
        b"secret",
    ));
    let compliance = ok(ComplianceCsid::new(
        Environment::NonProduction,
        None,
        b"token",
        b"secret",
    ));
    let simple = ok(SignedInvoice::from_xml(SIMPLE));
    let standard = ok(SignedInvoice::from_xml(STANDARD));
    let requests = [
        (
            ok(client.prepare_report_simplified_invoice(&simple, &production, Some(b"ar"))),
            SIMPLE,
            "/invoices/reporting/single",
            "ar",
            Some("0"),
            "reportingStatus",
            "REPORTED",
            "NOT_REPORTED",
        ),
        (
            ok(client.prepare_clear_standard_invoice(&standard, &production, None)),
            STANDARD,
            "/invoices/clearance/single",
            "en",
            Some("1"),
            "clearanceStatus",
            "CLEARED",
            "NOT_CLEARED",
        ),
        (
            ok(client.prepare_check_invoice_compliance(&simple, &compliance)),
            SIMPLE,
            "/compliance/invoices",
            "en",
            None,
            "status",
            "PASS",
            "ERROR",
        ),
    ];
    drop((client, production, compliance, simple, standard));
    for (request, xml, path, language, clearance, field, accepted, rejected) in requests {
        assert_eq!(written(|out| ok(request.method(out))), "POST");
        assert!(written(|out| ok(request.url(out))).ends_with(path));
        let operation = ok(request.operation());
        let expected = match field {
            "reportingStatus" => InvoiceOperation::Reporting,
            "clearanceStatus" => InvoiceOperation::Clearance,
            _ => InvoiceOperation::Compliance,
        };
        assert_eq!(operation, expected);
        let values = headers(written(|out| ok(request.headers_json(out))));
        header(&values, "Authorization", "Basic dG9rZW46c2VjcmV0");
        header(&values, "Accept-Version", "V2");
        header(&values, "Content-Type", "application/json");
        header(&values, "Accept-Language", language);
        if let Some(clearance) = clearance {
            header(&values, "Clearance-Status", clearance);
        } else {
            assert!(
                !values
                    .iter()
                    .any(|(key, _)| key.eq_ignore_ascii_case("Clearance-Status"))
            );
        }
        let owned_body = ok(request.body());
        let body: Value = serde_json::from_slice(owned_body.as_slice()).unwrap();
        let source =
            fatoora_core::invoice::SignedInvoice::from_xml(std::str::from_utf8(xml).unwrap())
                .unwrap();
        assert_eq!(
            body,
            json!({"uuid":source.uuid(), "invoiceHash":source.invoice_hash(), "invoice":Base64::encode_string(xml)})
        );
        for (value, outcome) in [(accepted, 1), (rejected, 2), ("FUTURE", 0)] {
            // Conflicting unrelated statuses must not determine this request's outcome.
            let mut body = json!({"validationResults":{"status":"PASS"}, "reportingStatus":"REPORTED", "clearanceStatus":"CLEARED"});
            if field == "status" {
                body["validationResults"][field] = value.into();
            } else {
                body[field] = value.into();
            }
            let bytes = serde_json::to_vec(&body).unwrap();
            let response = ok(request.decode_response(&answered(202, &bytes)));
            assert_eq!(response.http_status(), Some(202));
            assert_eq!(response.outcome() as u8, outcome);
            assert_eq!(response.ensure_accepted().is_ok(), outcome == 1);
            let error = request
                .decode_response(&answered(422, &bytes))
                .err()
                .unwrap();
            assert_eq!(error.code(), 10);
            let details: Value =
                serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
            assert_eq!(details["http_status"], 422);
            assert_eq!(details["response"], body);
        }
        // Duplicates are keyed on the endpoint's status, even with an empty or stale body.
        let duplicate = match field {
            "reportingStatus" => Some(409),
            "clearanceStatus" => Some(208),
            _ => None,
        };
        for status in [208, 409] {
            let stale = br#"{"validationResults":{"status":"ERROR"},"reportingStatus":"NOT_REPORTED","clearanceStatus":"NOT_CLEARED"}"#;
            for body in [&b""[..], &stale[..]] {
                match request.decode_response(&answered(status, body)) {
                    Ok(response) if duplicate == Some(status) => {
                        assert_eq!(response.outcome() as u8, 3);
                        assert!(response.ensure_accepted().is_ok());
                    }
                    // A 208 elsewhere is an ordinary 2xx: the body decides.
                    Ok(response) => assert_ne!(response.outcome() as u8, 3),
                    Err(_) => assert_ne!(duplicate, Some(status)),
                }
            }
        }
        assert!(
            request
                .decode_response(&answered(200, b"not json"))
                .is_err()
        );
        assert!(request.decode_response(&answered(0, b"{}")).is_err());
        drop(request);
        assert_eq!(
            serde_json::from_slice::<Value>(owned_body.as_slice()).unwrap(),
            body
        );
    }
}

#[test]
fn prepared_credentials_retain_environment_payload_and_renewal_semantics() {
    for environment in [
        Environment::NonProduction,
        Environment::Simulation,
        Environment::Production,
    ] {
        let config = ok(Config::new(environment));
        let client = ok(ZatcaClient::new(&config));
        let csr = csr();
        let expected_csr = Base64::encode_string(written(|out| ok(csr.to_pem(out))).as_bytes());
        let compliance = ok(ComplianceCsid::new(
            environment,
            Some(b"456"),
            b"token",
            b"secret",
        ));
        let production = ok(ProductionCsid::new(environment, None, b"token", b"secret"));
        let issuance = ok(client.prepare_request_compliance_csid(&csr, b"123456"));
        let promotion = ok(client.prepare_request_production_csid(&compliance));
        let renewal = ok(client.prepare_renew_csid(&production, &csr, b"654321", Some(b"ar")));
        drop((client, csr, compliance, production));
        assert_eq!(written(|out| ok(issuance.method(out))), "POST");
        assert!(written(|out| ok(issuance.url(out))).ends_with("/compliance"));
        assert_eq!(ok(issuance.env()), environment);
        let values = headers(written(|out| ok(issuance.headers_json(out))));
        header(&values, "OTP", "123456");
        header(&values, "Accept-Version", "V2");
        assert!(
            !values
                .iter()
                .any(|(key, _)| key.eq_ignore_ascii_case("Authorization"))
        );
        assert_eq!(
            serde_json::from_slice::<Value>(ok(issuance.body()).as_slice()).unwrap(),
            json!({"csr":expected_csr})
        );
        let decoded = ok(issuance.decode_response(&answered(201, CREDENTIALS)));
        assert_eq!(decoded.env().ok(), Some(environment));
        assert_eq!(
            optional_written(|out| decoded.request_id(out)).unwrap(),
            "123"
        );
        assert_eq!(
            written(|out| ok(decoded.binary_security_token(out))),
            "new-token"
        );
        assert_eq!(written(|out| ok(decoded.secret(out))), "new-secret");
        macro_rules! check_request {
            ($request:expr, $method:expr, $otp:expr, $credentials:expr) => {{
                let (request, method, otp): (_, &str, Option<&str>) = ($request, $method, $otp);
                assert_eq!(written(|out| ok(request.method(out))), method);
                assert!(written(|out| ok(request.url(out))).ends_with("/production/csids"));
                assert_eq!(ok(request.env()), environment);
                let values = headers(written(|out| ok(request.headers_json(out))));
                header(&values, "Authorization", "Basic dG9rZW46c2VjcmV0");
                header(&values, "Accept-Version", "V2");
                let expected = if let Some(otp) = otp {
                    header(&values, "OTP", otp);
                    header(&values, "Accept-Language", "ar");
                    json!({"csr":expected_csr})
                } else {
                    json!({"compliance_request_id":"456"})
                };
                assert_eq!(
                    serde_json::from_slice::<Value>(ok(request.body()).as_slice()).unwrap(),
                    expected
                );
                let decoded = $credentials(ok(request.decode_response(&answered(200, CREDENTIALS))));
                assert_eq!(decoded.env().ok(), Some(environment));
                assert_eq!(
                    optional_written(|out| decoded.request_id(out)).unwrap(),
                    "123"
                );
                assert_eq!(
                    written(|out| ok(decoded.binary_security_token(out))),
                    "new-token"
                );
                assert_eq!(written(|out| ok(decoded.secret(out))), "new-secret");
                for (status, body) in [
                    (0, CREDENTIALS),
                    (200, b"bad".as_slice()),
                    (401, b"bad"),
                    (500, b"bad"),
                    (400, b"{}"),
                    (200, b"{}"),
                ] {
                    assert!(request.decode_response(&answered(status, body)).is_err());
                    assert!(issuance.decode_response(&answered(status, body)).is_err());
                }
            }};
        }
        check_request!(&promotion, "POST", None, |credentials| credentials);
        check_request!(&renewal, "PATCH", Some("654321"), |outcome: Box<
            RenewalOutcome,
        >| {
            assert!(ok(outcome.compliance_csid()).is_none());
            ok(outcome.production_csid()).unwrap()
        });
        let mut provisional: Value = serde_json::from_slice(CREDENTIALS).unwrap();
        provisional["dispositionMessage"] = "NOT_COMPLIANT".into();
        let wrapped = serde_json::to_vec(&json!({ "value": provisional })).unwrap();
        assert!(renewal.decode_response(&answered(200, &wrapped)).is_err());
        assert!(
            renewal
                .decode_response(&answered(428, CREDENTIALS))
                .is_err()
        );
        let outcome = ok(renewal.decode_response(&answered(428, &wrapped)));
        assert!(ok(outcome.production_csid()).is_none());
        let required = ok(outcome.compliance_csid()).unwrap();
        assert_eq!(required.env().ok(), Some(environment));
        assert!(promotion.decode_response(&answered(428, &wrapped)).is_err());
        assert!(issuance.decode_response(&answered(428, &wrapped)).is_err());
    }
}

#[test]
fn prepare_rejects_bad_inputs_and_consumed_owners_without_transport() {
    let config = ok(Config::new(Environment::NonProduction));
    let client = ok(ZatcaClient::new(&config));
    let csr = csr();
    let mut simple = ok(SignedInvoice::from_xml(SIMPLE));
    let standard = ok(SignedInvoice::from_xml(STANDARD));
    let compliance = ok(ComplianceCsid::new(
        Environment::NonProduction,
        None,
        b"token",
        b"secret",
    ));
    let production = ok(ProductionCsid::new(
        Environment::NonProduction,
        None,
        b"token",
        b"secret",
    ));
    assert!(client.prepare_request_production_csid(&compliance).is_err());
    for invalid in [b"\xff".as_slice(), b"a\0b", b"a\r\nb"] {
        assert!(
            client
                .prepare_request_compliance_csid(&csr, invalid)
                .is_err()
        );
        assert!(
            client
                .prepare_renew_csid(&production, &csr, invalid, None)
                .is_err()
        );
    }
    for invalid in [b"\xff".as_slice(), b"a\0b"] {
        assert!(
            client
                .prepare_report_simplified_invoice(&simple, &production, Some(invalid))
                .is_err()
        );
        assert!(
            client
                .prepare_clear_standard_invoice(&standard, &production, Some(invalid))
                .is_err()
        );
        assert!(
            client
                .prepare_renew_csid(&production, &csr, b"123", Some(invalid))
                .is_err()
        );
    }
    assert!(
        client
            .prepare_report_simplified_invoice(&standard, &production, None)
            .is_err()
    );
    assert!(
        client
            .prepare_clear_standard_invoice(&simple, &production, None)
            .is_err()
    );
    let foreign = ok(ProductionCsid::new(
        Environment::Simulation,
        None,
        b"token",
        b"secret",
    ));
    let foreign_compliance = ok(ComplianceCsid::new(
        Environment::Simulation,
        Some(b"id"),
        b"token",
        b"secret",
    ));
    assert!(
        client
            .prepare_report_simplified_invoice(&simple, &foreign, None)
            .is_err()
    );
    assert!(
        client
            .prepare_clear_standard_invoice(&standard, &foreign, None)
            .is_err()
    );
    assert!(
        client
            .prepare_renew_csid(&foreign, &csr, b"123", None)
            .is_err()
    );
    assert!(
        client
            .prepare_check_invoice_compliance(&simple, &foreign_compliance)
            .is_err()
    );
    assert!(
        client
            .prepare_request_production_csid(&foreign_compliance)
            .is_err()
    );
    let prepared = ok(client.prepare_report_simplified_invoice(&simple, &production, None));
    written(|out| ok(simple.into_xml(out)));
    assert!(
        client
            .prepare_check_invoice_compliance(&simple, &compliance)
            .is_err()
    );
    assert!(
        client
            .prepare_report_simplified_invoice(&simple, &production, None)
            .is_err()
    );
    assert!(
        client
            .prepare_clear_standard_invoice(&simple, &production, None)
            .is_err()
    );
    assert!(!ok(prepared.body()).as_slice().is_empty());
}

#[test]
fn stored_responses_decode_without_the_request() {
    let reported = br#"{"http_status":409,"operation":"Clearance","validationResults":{"status":"PASS"},"reportingStatus":"REPORTED","clearanceStatus":"NOT_CLEARED"}"#;
    for (operation, status, body, outcome) in [
        (InvoiceOperation::Reporting, 200, &reported[..], 1),
        (InvoiceOperation::Clearance, 200, &reported[..], 2),
        (InvoiceOperation::Compliance, 200, &reported[..], 1),
        (InvoiceOperation::Reporting, 409, b"", 3),
        (InvoiceOperation::Clearance, 208, b"", 3),
        (InvoiceOperation::StandardReporting, 200, &reported[..], 1),
    ] {
        let response = ok(ValidationResponse::decode_response(
            operation,
            &answered(status, body),
        ));
        assert_eq!(response.http_status(), Some(status));
        assert_eq!(response.outcome() as u8, outcome);
    }
    for (operation, status, body, code) in [
        (InvoiceOperation::Compliance, 409, &b""[..], 10),
        (InvoiceOperation::StandardReporting, 409, b"", 10),
        (InvoiceOperation::Reporting, 200, b"", 3),
        (InvoiceOperation::Reporting, 0, reported, 3),
    ] {
        let error = ValidationResponse::decode_response(operation, &answered(status, body))
            .err()
            .unwrap();
        assert_eq!(error.code(), code);
    }

    let environment = Environment::Simulation;
    let compliance = ok(ComplianceCsid::decode_response(
        environment,
        &answered(200, CREDENTIALS),
    ));
    assert_eq!(ok(compliance.env()), environment);
    let production = ok(ProductionCsid::decode_response(
        environment,
        &answered(200, CREDENTIALS),
    ));
    assert_eq!(ok(production.env()), environment);
    let outcome = ok(RenewalOutcome::decode_response(
        environment,
        &answered(200, CREDENTIALS),
    ));
    assert!(ok(outcome.compliance_csid()).is_none());
    let renewed = ok(outcome.production_csid()).unwrap();
    assert_eq!(ok(renewed.env()), environment);
    assert_eq!(written(|out| ok(renewed.secret(out))), "new-secret");
    // HTTP 428 only has credentials for a renewal.
    for (error, code) in [
        (
            ComplianceCsid::decode_response(environment, &answered(428, CREDENTIALS)).err(),
            10,
        ),
        (
            ProductionCsid::decode_response(environment, &answered(428, CREDENTIALS)).err(),
            10,
        ),
        (
            RenewalOutcome::decode_response(environment, &answered(428, CREDENTIALS)).err(),
            3,
        ),
    ] {
        let error = error.unwrap();
        assert_eq!(error.code(), code);
        assert!(!written(|out| error.message(out)).contains("new-secret"));
    }
}

#[test]
fn a_stored_response_with_credentials_keeps_its_headers_and_what_is_missing() {
    let environment = Environment::Simulation;
    let errors = |response: &HttpResponse| {
        [
            ComplianceCsid::decode_response(environment, response).err(),
            ProductionCsid::decode_response(environment, response).err(),
            RenewalOutcome::decode_response(environment, response).err(),
        ]
        .map(Option::unwrap)
    };
    let mut slow = answered(429, b"later");
    ok(slow.add_header(b"Retry-After", b"120"));
    for error in errors(&slow) {
        assert_eq!((error.code(), error.retry_after_seconds()), (10, Some(120)));
    }
    // It looks like a whole answer, and the credentials in it are not used.
    let mut cut = answered(200, CREDENTIALS);
    ok(cut.mark_incomplete());
    let mut too_large = answered(200, CREDENTIALS);
    ok(too_large.mark_too_large(16));
    let lost = "api_credentials_response_lost";
    for (response, production, transient) in [
        (&cut, "api_response_read", true),
        (&too_large, "api_response_too_large", false),
    ] {
        let errors = errors(response);
        // Only the request for production credentials has no OTP, and can be sent again.
        assert_eq!(
            errors.each_ref().map(|error| error.is_transient()),
            [false, transient, false]
        );
        for (error, kind) in errors.iter().zip([lost, production, lost]) {
            assert_eq!((error.code(), error.http_status()), (7, Some(200)));
            let details = written(|out| error.details_json(out));
            assert!(
                details.contains(&format!(r#""type":"{kind}""#)),
                "{details}"
            );
        }
    }
}

#[test]
fn a_cleared_invoice_is_matched_with_the_submitted_one() {
    let xml = include_bytes!("../../fatoora-core/tests/fixtures/clearance/submitted.xml");
    let synthetic =
        include_bytes!("../../fatoora-core/tests/fixtures/clearance/synthetic-200.json");
    let sandbox = include_bytes!("../../fatoora-core/tests/fixtures/clearance/sandbox-202.json");
    let mut submitted = ok(SignedInvoice::from_xml(xml));
    let decode = |status, body| {
        ok(ValidationResponse::decode_response(
            InvoiceOperation::Clearance,
            &answered(status, body),
        ))
    };
    let response = decode(208, synthetic);
    let cleared = ok(response.match_cleared_invoice(&submitted)).unwrap();
    assert_eq!(
        written(|out| ok(cleared.xml(out))),
        written(|out| ok(response.cleared_invoice_xml(out)))
    );
    assert_eq!(
        written(|out| ok(cleared.uuid(out))),
        written(|out| ok(ok(submitted.data()).uuid(out)))
    );
    assert_eq!(
        written(|out| ok(cleared.invoice_hash(out))),
        written(|out| ok(submitted.invoice_hash(out)))
    );
    assert!(!written(|out| ok(cleared.qr_code(out))).is_empty());
    ok(cleared.verify_signature());
    let signer = ok(cleared.signer_certificate());
    let key = signer.public_key_spki_der();
    assert_eq!(key.as_slice().first(), Some(&0x30));
    // A P-256 key, like that of the simulation: bytes to compare, but no key to sign with.
    assert!(signer.public_key().is_err());

    let sandbox = ok(decode(202, sandbox).match_cleared_invoice(&submitted)).unwrap();
    let error = sandbox.verify_signature().err().unwrap();
    assert_eq!(error.code(), 3);
    assert!(written(|out| error.details_json(out)).contains("invalid_signature"));
    assert!(ok(decode(208, b"").match_cleared_invoice(&submitted)).is_none());

    written(|out| ok(submitted.into_xml(out)));
    let error = response.match_cleared_invoice(&submitted).err().unwrap();
    assert_eq!(error.code(), 1);
}

#[test]
fn a_standard_invoice_is_reported_after_clearance_is_disabled() {
    let config = ok(Config::new(Environment::NonProduction));
    let client = ok(ZatcaClient::new(&config));
    let production = ok(ProductionCsid::new(
        Environment::NonProduction,
        None,
        b"token",
        b"secret",
    ));
    let simple = ok(SignedInvoice::from_xml(SIMPLE));
    let standard = ok(SignedInvoice::from_xml(STANDARD));
    let clearance = ok(client.prepare_clear_standard_invoice(&standard, &production, None));

    let disabled =
        include_bytes!("../../fatoora-core/tests/fixtures/clearance/specification-303.json");
    let error = clearance
        .decode_response(&answered(303, disabled))
        .err()
        .unwrap();
    assert!(error.is_clearance_disabled());
    assert_eq!((error.code(), error.http_status()), (10, Some(303)));
    assert!(!error.is_transient() && !error.is_unsent());
    let details: Value = serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
    assert_eq!(details["type"], "api_clearance_disabled");
    let message = details["response"]["message"].as_str().unwrap();
    assert!(message.contains("/invoices/reporting/single"));
    for (status, body) in [(303, &b"{}"[..]), (400, disabled), (503, b"")] {
        let error = clearance
            .decode_response(&answered(status, body))
            .err()
            .unwrap();
        assert!(!error.is_clearance_disabled(), "{status}");
        assert_eq!((error.code(), error.http_status()), (10, Some(status)));
    }

    let report = ok(client.prepare_report_standard_invoice(&standard, &production, Some(b"ar")));
    assert_eq!(ok(report.operation()), InvoiceOperation::StandardReporting);
    assert!(written(|out| ok(report.url(out))).ends_with("/invoices/reporting/single"));
    let values = headers(written(|out| ok(report.headers_json(out))));
    header(&values, "Clearance-Status", "0");
    header(&values, "Accept-Language", "ar");
    assert_eq!(
        ok(report.body()).as_slice(),
        ok(clearance.body()).as_slice()
    );
    // Reporting cannot send the caller on to a third request.
    let error = report
        .decode_response(&answered(303, disabled))
        .err()
        .unwrap();
    assert!(!error.is_clearance_disabled());

    let refused = client.prepare_report_standard_invoice(&simple, &production, None);
    let error = refused.err().unwrap();
    assert!(error.code() == 1 && error.is_unsent());
    let wrong = client.prepare_report_standard_invoice(&standard, &production, Some(b"\xff"));
    assert!(wrong.err().unwrap().is_unsent());
}

#[test]
fn a_response_from_another_http_client_keeps_its_headers() {
    let config = ok(Config::new(Environment::NonProduction));
    let client = ok(ZatcaClient::new(&config));
    let (env, token) = (Environment::NonProduction, &b"token"[..]);
    let credentials = ok(ComplianceCsid::new(env, Some(b"1"), token, b"secret"));
    let request = ok(client.prepare_request_production_csid(&credentials));

    let mut response = ok(HttpResponse::new(429, b"later"));
    assert_eq!(response.retry_after_seconds(), None);
    ok(response.add_header(b"Retry-After", b"120"));
    ok(response.add_header(b"X-Request-Id", b"abc-1"));
    assert_eq!((response.status(), response.is_complete()), (429, true));
    assert_eq!(response.retry_after_seconds(), Some(120));
    assert_eq!(ok(response.body()).as_slice(), b"later");
    assert_eq!(
        headers(written(|out| ok(response.headers_json(out)))),
        [
            ("Retry-After".to_owned(), "120".to_owned()),
            ("X-Request-Id".to_owned(), "abc-1".to_owned())
        ]
    );
    let error = request.decode_response(&response).err().unwrap();
    assert_eq!(error.retry_after_seconds(), Some(120));

    for (name, value) in [(&b"\xff"[..], &b"1"[..]), (b"Retry-After", b"\xff")] {
        assert_eq!(response.add_header(name, value).err().unwrap().code(), 1);
    }
    assert_eq!(ok(HttpResponse::received(200, b"[]", b"{}")).status(), 200);
}

#[test]
fn a_stored_incomplete_response_is_decoded_without_its_request() {
    let decode = ValidationResponse::decode_response;
    let mut response = ok(HttpResponse::new(208, b""));
    let whole = ok(decode(InvoiceOperation::Clearance, &response));
    assert!(matches!(whole.outcome(), InvoiceOutcome::Duplicate));
    ok(response.mark_incomplete());
    assert!(!response.is_complete());
    let error = decode(InvoiceOperation::Clearance, &response)
        .err()
        .unwrap();
    assert_eq!((error.code(), error.http_status()), (7, Some(208)));
    assert!(error.should_resend_to_confirm());
    // Broken off: the same request can get the whole answer.
    assert!(error.is_transient() && response.exceeded_limit().is_none());

    // Too large is another error, which a stored response has to keep.
    let mut too_large = ok(HttpResponse::new(208, b""));
    assert!(too_large.exceeded_limit().is_none());
    ok(too_large.mark_too_large(16));
    assert!(!too_large.is_complete());
    assert_eq!(too_large.exceeded_limit(), Some(16));
    let received = ok(HttpResponse::too_large(208, b"[]", b"", 16));
    assert_eq!(received.exceeded_limit(), Some(16));
    for stored in [&too_large, &received] {
        let error = decode(InvoiceOperation::Clearance, stored).err().unwrap();
        assert_eq!(error.http_status(), Some(208));
        assert!(!error.is_transient() && error.should_resend_to_confirm());
        let details = written(|out| error.details_json(out));
        assert!(
            details.contains(r#""type":"api_response_too_large""#)
                && details.contains(r#""limit":16"#)
        );
    }
}

#[test]
fn a_language_is_understood_or_refused() {
    let config = ok(Config::new(Environment::NonProduction));
    let client = ok(ZatcaClient::new(&config));
    let credentials = ok(ProductionCsid::new(
        Environment::NonProduction,
        None,
        b"token",
        b"secret",
    ));
    let invoice = ok(SignedInvoice::from_xml(SIMPLE));
    let prepare = |language: &'static [u8]| {
        client.prepare_report_simplified_invoice(&invoice, &credentials, Some(language))
    };
    let request = ok(prepare(b"AR"));
    let values = headers(written(|out| ok(request.headers_json(out))));
    header(&values, "Accept-Language", "ar");
    let error = prepare(b"fr").err().unwrap();
    assert!(error.code() == 1 && error.is_unsent());
    let details: Value = serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
    assert_eq!(details["reason"], "unsupported_language");
}

/// Code for 0.8 passes only these two, which do not say how long to wait.
#[test]
fn a_prepared_request_still_decodes_a_status_and_a_body() {
    let env = Environment::NonProduction;
    let config = ok(Config::new(env));
    let client = ok(ZatcaClient::new(&config));
    let compliance = ok(ComplianceCsid::new(env, Some(b"1"), b"token", b"secret"));
    let production = ok(ProductionCsid::new(env, None, b"token", b"secret"));
    let simple = ok(SignedInvoice::from_xml(SIMPLE));
    let report = ok(client.prepare_report_simplified_invoice(&simple, &production, None));
    let issuance = ok(client.prepare_request_compliance_csid(&csr(), b"123456"));
    let promotion = ok(client.prepare_request_production_csid(&compliance));
    let renewal = ok(client.prepare_renew_csid(&production, &csr(), b"654321", None));

    assert_eq!(ok(report.decode(409, b"")).outcome() as u8, 3);
    let issued = ok(issuance.decode(200, CREDENTIALS));
    assert_eq!(written(|out| ok(issued.secret(out))), "new-secret");
    let promoted = ok(promotion.decode(200, CREDENTIALS));
    assert_eq!(written(|out| ok(promoted.secret(out))), "new-secret");
    let renewed = ok(renewal.decode(200, CREDENTIALS));
    assert!(ok(renewed.production_csid()).is_some());
    let error = promotion.decode(429, b"later").err().unwrap();
    assert_eq!((error.code(), error.retry_after_seconds()), (10, None));
}
