use super::*;
use base64ct::Encoding;
use httpmock::{Method::GET, MockServer};

async fn receive(
    status: u16,
    body: &str,
    operation: InvoiceOperation,
) -> Result<ValidationResponse, ZatcaError> {
    let server = MockServer::start_async().await;
    let mock = server
        .mock_async(|when, then| {
            when.method(GET).path("/");
            then.status(status).body(body);
        })
        .await;
    let response = reqwest::get(server.url("/")).await.unwrap();
    let result = read_validation_response(response, operation).await;
    mock.assert_async().await;
    result
}

#[tokio::test]
async fn response_contract_preserves_rejections_and_status() {
    let body = r#"{"validationResults":{"status":"ERROR","errorMessages":[{"code":"BR-KSA-37","message":"invalid address"}]},"reportingStatus":"NOT_REPORTED"}"#;
    for status in [400, 401, 403, 406, 429, 500, 503] {
        let err = receive(status, body, InvoiceOperation::Reporting)
            .await
            .unwrap_err();
        assert_eq!(err.http_status(), Some(status));
        let ZatcaError::Response(response) = &err else {
            panic!("{err:?}")
        };
        assert_eq!(response.body(), body);
        assert_eq!(
            response
                .validation_response()
                .unwrap()
                .validation_results()
                .error_messages()[0]
                .code(),
            Some("BR-KSA-37")
        );
        let details: serde_json::Value =
            serde_json::from_str(&crate::Error::from(err).details_json()).unwrap();
        assert_eq!(details["http_status"], status);
        assert_eq!(details["transient"], status == 429 || status >= 500);
        assert_eq!(
            details["response"]["validationResults"]["errorMessages"][0]["code"],
            "BR-KSA-37"
        );
    }
}

#[tokio::test]
async fn duplicate_submissions_are_classified_from_the_endpoint_status() {
    // Live 409 bodies are empty, lack `validationResults`, or report stale statuses.
    for body in [
        "",
        "not json",
        r#"{"errorMessages":[{"category":"Duplicate-Invoice","message":"Invoice Hash Previously Submitted"}],"reportingStatus":"REPORTED_SUCCESSFULLY_EARLIER"}"#,
        r#"{"validationResults":{"status":"ERROR","errorMessages":[{"code":"Invoice-Errors"}]},"reportingStatus":"NOT_REPORTED"}"#,
    ] {
        let response = receive(409, body, InvoiceOperation::Reporting)
            .await
            .unwrap();
        assert_eq!(response.http_status(), Some(409));
        assert_eq!(response.outcome(), InvoiceOutcome::Duplicate);
        response.ensure_accepted().unwrap();
    }
    let stale = r#"{"validationResults":{"status":"ERROR"},"clearanceStatus":"NOT_CLEARED"}"#;
    let response = receive(208, stale, InvoiceOperation::Clearance)
        .await
        .unwrap();
    assert_eq!(response.outcome(), InvoiceOutcome::Duplicate);
    // A partial body keeps the fields it has, notably the earlier cleared invoice.
    for body in [
        r#"{"clearanceStatus":"CLEARED","clearedInvoice":"PEludm9pY2UvPg=="}"#,
        r#"{"validationResults":null,"clearedInvoice":"PEludm9pY2UvPg=="}"#,
    ] {
        let response = receive(208, body, InvoiceOperation::Clearance)
            .await
            .unwrap();
        assert_eq!(response.outcome(), InvoiceOutcome::Duplicate);
        assert_eq!(
            response.cleared_invoice_xml().unwrap().as_deref(),
            Some("<Invoice/>")
        );
    }
    for body in ["[]", r#"{"clearedInvoice":7}"#] {
        let response = receive(208, body, InvoiceOperation::Clearance)
            .await
            .unwrap();
        assert_eq!(response.outcome(), InvoiceOutcome::Duplicate);
        assert_eq!(response.cleared_invoice_base64(), None);
    }
    let response = receive(208, "", InvoiceOperation::Clearance).await.unwrap();
    assert_eq!(response.outcome(), InvoiceOutcome::Duplicate);
    assert_eq!(response.cleared_invoice_xml().unwrap(), None);

    // Only the endpoint's own duplicate status counts.
    for operation in [InvoiceOperation::Clearance, InvoiceOperation::Compliance] {
        let err = receive(409, stale, operation).await.unwrap_err();
        assert!(matches!(err, ZatcaError::Response(_)), "{err:?}");
        assert!(!err.is_transient());
    }
    let reported = r#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;
    for operation in [InvoiceOperation::Reporting, InvoiceOperation::Compliance] {
        let response = receive(208, reported, operation).await.unwrap();
        assert_ne!(response.outcome(), InvoiceOutcome::Duplicate);
    }
    assert!(matches!(
        receive(208, "", InvoiceOperation::Reporting).await,
        Err(ZatcaError::ResponseDecode { .. })
    ));
}

/// The rows of "Sending an invoice again" in docs/sdk/reference/api-client.md, in its order.
#[test]
fn sending_the_same_xml_again_confirms_only_what_the_resubmission_table_says() {
    use InvoiceOperation::{Clearance, Compliance, Reporting, StandardReporting};
    const PASS: &str = r#""validationResults":{"status":"PASS"}"#;
    let body = |status: &str| format!("{{{PASS},{status}}}");
    let error = |operation, status, body: &str| {
        ValidationResponse::decode_response(
            operation,
            &HttpResponse::new(status, [], body.as_bytes()),
        )
        .unwrap_err()
    };
    let submissions = [Reporting, Clearance, StandardReporting];

    // Responses.
    let reported = body(r#""reportingStatus":"REPORTED""#);
    let cleared = body(r#""clearanceStatus":"CLEARED""#);
    let refused = body(r#""reportingStatus":"NOT_REPORTED","clearanceStatus":"NOT_CLEARED""#);
    let unclear = body(r#""reportingStatus":"PENDING","clearanceStatus":"PENDING""#);
    let contradiction = r#"{"validationResults":{"status":"ERROR"},"reportingStatus":"REPORTED","clearanceStatus":"CLEARED"}"#;
    for (operation, status, body, expected) in [
        (Reporting, 200, &*reported, false),
        (StandardReporting, 202, &reported, false),
        (Clearance, 200, &cleared, false),
        (Reporting, 409, "", false),
        (Clearance, 208, "", false),
        (Reporting, 200, &refused, false),
        (StandardReporting, 200, &refused, false),
        (Clearance, 200, &refused, false),
        (Reporting, 200, &unclear, true),
        (StandardReporting, 200, &unclear, true),
        (Clearance, 200, &unclear, true),
        (Reporting, 200, contradiction, true),
        (StandardReporting, 200, contradiction, true),
        (Clearance, 200, contradiction, true),
        // The other operation's status says nothing about this one.
        (Clearance, 200, &reported, true),
        // Nothing is reported or cleared by a check.
        (Compliance, 200, r#"{"validationResults":{}}"#, false),
    ] {
        let context = format!("{operation:?} {status} {body}");
        let response = ValidationResponse::decode_response(
            operation,
            &HttpResponse::new(status, [], body.as_bytes()),
        )
        .unwrap();
        assert_eq!(response.should_resend_to_confirm(), expected, "{context}");
        // The error of the same response agrees, and says so in every language.
        match response.ensure_accepted() {
            Ok(()) => assert!(!expected, "{context}"),
            Err(error) => {
                assert_eq!(error.should_resend_to_confirm(), expected, "{context}");
                let details = crate::Error::from(error).details_json();
                let details: serde_json::Value = serde_json::from_str(&details).unwrap();
                assert_eq!(details["resend_to_confirm"], expected, "{context}");
            }
        }
    }

    // HTTP errors.
    for operation in submissions {
        for status in [400, 401, 403, 303, 404, 413, 422] {
            let error = error(operation, status, "");
            assert!(!error.should_resend_to_confirm(), "{operation:?} {status}");
        }
        for status in [429, 500, 502, 503, 504, 599] {
            let error = error(operation, status, "");
            assert!(error.should_resend_to_confirm(), "{operation:?} {status}");
        }
        for body in [&b"<html>"[..], b"", b"\xff"] {
            let error =
                ValidationResponse::decode_response(operation, &HttpResponse::new(200, [], body))
                    .unwrap_err();
            assert!(error.should_resend_to_confirm(), "{operation:?} {error}");
            assert!(!error.is_transient());
        }
    }
    let disabled = r#"{"message":"Clearance is deactivated. Please use the /invoices/reporting/single endpoint instead."}"#;
    let disabled = error(Clearance, 303, disabled);
    assert!(matches!(disabled, ZatcaError::ClearanceDisabled(_)));
    assert!(!disabled.should_resend_to_confirm());
    // Uncertain too, but sending it again does not settle that.
    assert!(!error(StandardReporting, 409, &reported).should_resend_to_confirm());

    // The response that such an error keeps agrees with it, and so does its own error.
    for operation in submissions {
        for (status, expected) in [
            (303, false),
            (400, false),
            (401, false),
            (409, false),
            (413, false),
            (429, true),
            (503, true),
        ] {
            if operation == Reporting && status == 409 {
                continue; // A duplicate, not an error.
            }
            let error = error(operation, status, r#"{"validationResults":{}}"#);
            assert_eq!(error.should_resend_to_confirm(), expected, "{error:?}");
            let ZatcaError::Response(failed) = error else {
                panic!("{operation:?} {status}: {error:?}");
            };
            let response = failed.validation_response().unwrap();
            assert_eq!(response.outcome(), InvoiceOutcome::Unknown);
            assert_eq!(response.should_resend_to_confirm(), expected, "{failed:?}");
            let error = response.ensure_accepted().unwrap_err();
            assert_eq!(error.should_resend_to_confirm(), expected, "{failed:?}");
        }
    }

    // The status of an answer counts as much without its body as with it.
    let request = |operation| {
        InvoiceRequest::new(
            HttpRequest::new(
                "POST",
                "http://127.0.0.1:9/".into(),
                "http://127.0.0.1:9/".into(),
            ),
            operation,
        )
    };
    for operation in submissions {
        for (status, expected) in [
            (200, true),
            (202, true),
            (429, true),
            (503, true),
            (303, false),
            (400, false),
            (401, false),
            (409, false),
            (413, false),
        ] {
            let received = || HttpResponse::new(status, [], b"{".as_slice());
            for cut in [received().interrupted("made up"), received().too_large(1)] {
                let error = request(operation).decode_response(&cut).unwrap_err();
                assert_eq!(
                    error.should_resend_to_confirm(),
                    expected,
                    "{operation:?} {error:?}"
                );
            }
        }
    }

    // No answer, or not all of it.
    let message = String::from("made up");
    for (error, expected) in [
        (ZatcaError::NetworkError(message.clone()), true),
        (
            ZatcaError::ResponseRead {
                http_status: 200,
                message: message.clone(),
            },
            true,
        ),
        (
            ZatcaError::ResponseTooLarge {
                http_status: 200,
                limit: 1,
            },
            true,
        ),
        // Unsent.
        (ZatcaError::ConnectFailed(message.clone()), false),
        (ZatcaError::Http(message.clone()), false),
        (
            ZatcaError::ClientState(ClientStateProblem::InvoiceNotStandard),
            false,
        ),
        (
            ZatcaError::ClientConfig(ClientConfigProblem::InvalidTimeout),
            false,
        ),
        // Not about an invoice that ZATCA may have.
        (ZatcaError::InvalidResponse(message), false),
        (
            ZatcaError::ClearedInvoice {
                http_status: Some(200),
                problem: ClearedInvoiceProblem::InvalidXml,
            },
            false,
        ),
        (
            ZatcaError::ServerError(serde_json::from_str("{}").unwrap()),
            false,
        ),
    ] {
        assert_eq!(error.should_resend_to_confirm(), expected, "{error:?}");
        // Every error of a submission after which the same XML is sent again is one or the other.
        if error.is_transient() && !matches!(error, ZatcaError::ServerError(_)) {
            assert!(error.is_unsent() != expected, "{error:?}");
        }
    }
}

/// A stored response is decoded again. Read as plain JSON it has lost what it answers.
#[test]
fn a_detached_response_gives_no_reason_to_send_again() {
    let json = r#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;
    let response: ValidationResponse = serde_json::from_str(json).unwrap();
    assert_eq!(response.outcome(), InvoiceOutcome::Unknown);
    assert!(!response.should_resend_to_confirm());
}

#[test]
fn transient_errors_are_the_ones_worth_resending() {
    let response = |status| {
        ValidationResponse::decode_response(
            InvoiceOperation::Compliance,
            &HttpResponse::new(status, [], b""),
        )
        .unwrap_err()
    };
    for status in [429, 500, 502, 503, 504, 599] {
        assert!(response(status).is_transient(), "{status}");
    }
    for status in [400, 401, 403, 404, 422, 600] {
        assert!(!response(status).is_transient(), "{status}");
    }
    assert!(ZatcaError::NetworkError("reset".into()).is_transient());
    assert!(
        ZatcaError::ResponseRead {
            http_status: 200,
            message: "eof".into()
        }
        .is_transient()
    );
    let server: ServerErrorResponse = serde_json::from_str("{}").unwrap();
    assert!(ZatcaError::ServerError(server).is_transient());
    for error in [
        ZatcaError::Http("bad header".into()),
        ZatcaError::InvalidResponse("bad".into()),
        ZatcaError::ClientState(ClientStateProblem::EnvironmentMismatch),
        ZatcaError::ClientConfig(ClientConfigProblem::InvalidTimeout),
    ] {
        assert!(!error.is_transient(), "{error:?}");
        let details: serde_json::Value =
            serde_json::from_str(&crate::Error::from(error).details_json()).unwrap();
        assert_eq!(details["transient"], false);
    }
    let details: serde_json::Value = serde_json::from_str(
        &crate::Error::from(ZatcaError::NetworkError("reset".into())).details_json(),
    )
    .unwrap();
    assert_eq!(details["transient"], true);
}

#[tokio::test]
async fn response_contract_http_success_is_separate_from_acceptance() {
    for (operation, status_field, accepted, rejected) in [
        (
            InvoiceOperation::Reporting,
            "reportingStatus",
            "REPORTED",
            "NOT_REPORTED",
        ),
        (
            InvoiceOperation::Clearance,
            "clearanceStatus",
            "CLEARED",
            "NOT_CLEARED",
        ),
        (InvoiceOperation::Compliance, "status", "PASS", "ERROR"),
    ] {
        for (value, expected) in [
            (accepted, InvoiceOutcome::Accepted),
            (rejected, InvoiceOutcome::Rejected),
            ("FUTURE", InvoiceOutcome::Unknown),
        ] {
            let mut body = serde_json::json!({"validationResults":{"status":"WARNING", "warningMessages":[{"code":"WARNING"}]}});
            if operation == InvoiceOperation::Compliance {
                body["validationResults"][status_field] = value.into();
            } else {
                body[status_field] = value.into();
            }
            let response = receive(202, &body.to_string(), operation).await.unwrap();
            assert_eq!(response.http_status(), Some(202));
            assert_eq!(response.outcome(), expected);
            assert_eq!(
                response.ensure_accepted().is_ok(),
                expected == InvoiceOutcome::Accepted
            );
        }
    }
    let response = receive(
        200,
        r#"{"validationResults":{"status":"PASS"},"clearanceStatus":"CLEARED"}"#,
        InvoiceOperation::Reporting,
    )
    .await
    .unwrap();
    assert_eq!(response.outcome(), InvoiceOutcome::Unknown);
    let detached: ValidationResponse = serde_json::from_str(
        r#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#,
    )
    .unwrap();
    assert_eq!(detached.http_status(), None);
    assert_eq!(detached.outcome(), InvoiceOutcome::Unknown);
}

#[tokio::test]
async fn response_contract_preserves_cleared_xml_and_decode_failures() {
    let xml = "<Invoice>\n  exact content\n</Invoice>\n";
    let encoded = base64ct::Base64::encode_string(xml.as_bytes());
    for value in [
        Some(encoded.as_str()),
        None,
        Some("%%%"),
        Some("/w=="),
        Some("AA=="),
        Some(""),
    ] {
        let body = serde_json::json!({"validationResults":{},"clearanceStatus":"CLEARED","clearedInvoice":value});
        let response = receive(200, &body.to_string(), InvoiceOperation::Clearance)
            .await
            .unwrap();
        assert_eq!(response.cleared_invoice_base64(), value);
        assert_eq!(response.outcome(), InvoiceOutcome::Accepted);
        match value {
            Some(v) if v == encoded => assert_eq!(
                response.cleared_invoice_xml().unwrap().as_deref(),
                Some(xml)
            ),
            None => assert_eq!(response.cleared_invoice_xml().unwrap(), None),
            _ => {
                let err = response.cleared_invoice_xml().unwrap_err();
                assert_eq!(err.kind(), crate::ErrorKind::Parse);
                assert_eq!(err.http_status(), Some(200));
            }
        }
    }
}

#[tokio::test]
async fn response_contract_keeps_malformed_bodies() {
    for status in [200, 204, 400, 502] {
        for body in ["", "<html>gateway failure</html>", "{broken"] {
            if status == 204 && !body.is_empty() {
                continue;
            }
            let err = receive(status, body, InvoiceOperation::Reporting)
                .await
                .unwrap_err();
            assert_eq!(err.http_status(), Some(status));
            let details: serde_json::Value =
                serde_json::from_str(&crate::Error::from(err).details_json()).unwrap();
            assert_eq!(details["body"], body);
        }
    }
}

#[tokio::test]
async fn response_contract_redirect_is_not_followed() {
    let server = MockServer::start_async().await;
    let target = server
        .mock_async(|when, then| {
            when.path("/target");
            then.status(200);
        })
        .await;
    let redirect = server
        .mock_async(|when, then| {
            when.path("/redirect");
            then.status(303)
                .header("Location", server.url("/target"))
                .body(r#"{"message":"See other"}"#);
        })
        .await;
    let client = ZatcaClient::new(Config::default()).unwrap();
    let response = client
        ._client
        .get(server.url("/redirect"))
        .send()
        .await
        .unwrap();
    let err = read_validation_response(response, InvoiceOperation::Clearance)
        .await
        .unwrap_err();
    assert!(matches!(&err, ZatcaError::Response(e) if e.http_status() == 303));
    redirect.assert_async().await;
    target.assert_calls_async(0).await;
}

#[tokio::test]
async fn response_contract_duplicate_clearance_and_contradictions() {
    let body = r#"{"validationResults":{"status":"WARNING","warningMessages":[{"code":"warning"}]},"clearanceStatus":"CLEARED","clearedInvoice":"PEludm9pY2UvPg=="}"#;
    let response = receive(208, body, InvoiceOperation::Clearance)
        .await
        .unwrap();
    assert_eq!(response.http_status(), Some(208));
    response.ensure_accepted().unwrap();
    assert_eq!(
        response.cleared_invoice_xml().unwrap().as_deref(),
        Some("<Invoice/>")
    );
    for body in [
        r#"{"validationResults":{"status":"ERROR"},"reportingStatus":"REPORTED"}"#,
        r#"{"validationResults":{"status":"PASS","errorMessages":[{"code":"error"}]},"reportingStatus":"REPORTED"}"#,
    ] {
        let response = receive(200, body, InvoiceOperation::Reporting)
            .await
            .unwrap();
        assert_eq!(response.outcome(), InvoiceOutcome::Unknown);
        let err = response.ensure_accepted().unwrap_err();
        assert_eq!(err.http_status(), Some(200));
    }
    let response = receive(
        200,
        r#"{"validationResults":{"status":"WARNING"}}"#,
        InvoiceOperation::Compliance,
    )
    .await
    .unwrap();
    response.ensure_accepted().unwrap();
    let detached: ValidationResponse = serde_json::from_str(r#"{"validationResults":{},"http_status":200,"operation":"Reporting","reportingStatus":"REPORTED"}"#).unwrap();
    assert_eq!(detached.http_status(), None);
    assert_eq!(detached.outcome(), InvoiceOutcome::Unknown);
}

#[tokio::test]
async fn response_contract_body_read_failure_keeps_status() {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut request = BufReader::new(&mut stream);
        let mut line = String::new();
        loop {
            line.clear();
            assert!(request.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
        }
        stream
            .write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 10000\r\nConnection: close\r\n\r\n{partial",
            )
            .unwrap();
    });
    let response = reqwest::get(format!("http://{address}")).await.unwrap();
    let err = read_validation_response(response, InvoiceOperation::Reporting)
        .await
        .unwrap_err();
    server.join().unwrap();
    assert!(matches!(
        err,
        ZatcaError::ResponseRead {
            http_status: 200,
            ..
        }
    ));
    assert_eq!(err.kind(), crate::ErrorKind::Network);
}

#[tokio::test]
async fn response_contract_all_invoice_endpoints_reject_http_400() {
    let server = MockServer::start_async().await;
    let mut client = ZatcaClient::new(Config::default()).unwrap();
    client.base_url = format!("{}/", server.base_url());
    let body = r#"{"validationResults":{"status":"ERROR","errorMessages":[{"code":"REJECTED"}]}}"#;
    let mock = server
        .mock_async(|when, then| {
            when.method(httpmock::Method::POST);
            then.status(400).body(body);
        })
        .await;
    let simplified = super::tests::build_signed_invoice(crate::invoice::InvoiceType::Tax(
        crate::invoice::InvoiceSubType::Simplified,
    ));
    let standard = super::tests::build_signed_invoice(crate::invoice::InvoiceType::Tax(
        crate::invoice::InvoiceSubType::Standard,
    ));
    let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
    let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
    assert_eq!(
        client
            .report_simplified_invoice(&simplified, &pcsid, None)
            .await
            .unwrap_err()
            .http_status(),
        Some(400)
    );
    assert_eq!(
        client
            .clear_standard_invoice(&standard, &pcsid, None)
            .await
            .unwrap_err()
            .http_status(),
        Some(400)
    );
    assert_eq!(
        client
            .check_invoice_compliance(&simplified, &ccsid)
            .await
            .unwrap_err()
            .http_status(),
        Some(400)
    );
    mock.assert_calls_async(3).await;
}

#[tokio::test]
async fn unbuildable_requests_are_not_transient() {
    let mut client = ZatcaClient::new(Config::default()).unwrap();
    client.base_url = "localhost:8080/".into();
    let request = client.new_request("POST", "invoices");
    let err = client.send(&request).await.unwrap_err();
    assert!(matches!(err, ZatcaError::Http(_)), "{err:?}");
    assert!(!err.is_transient());
    assert!(err.is_unsent());
}

fn all_messages(results: &ValidationResults) -> Vec<&ValidationMessage> {
    results
        .info_messages()
        .iter()
        .chain(results.warning_messages())
        .chain(results.error_messages())
        .collect()
}

#[test]
fn status_enums_parse_every_value_in_the_live_capture() {
    let capture: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/qr-correctness/development-api.json"
    ))
    .unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for (name, case) in capture["cases"].as_object().unwrap() {
        let response: ValidationResponse =
            serde_json::from_value(case["response"].clone()).unwrap();
        let reporting = response.reporting_status();
        let clearance = response.clearance_status();
        assert!(
            reporting.is_some() != clearance.is_some(),
            "{name}: exactly one of reporting/clearance status"
        );
        if let Some(status) = reporting {
            assert!(!matches!(status, ReportingStatus::Other(_)), "{name}");
            seen.insert(status.to_string());
        }
        if let Some(status) = clearance {
            assert!(!matches!(status, ClearanceStatus::Other(_)), "{name}");
            seen.insert(status.to_string());
        }
        let results = response.validation_results();
        let status = results.status().expect("validation status");
        assert!(!matches!(status, ValidationStatus::Other(_)), "{name}");
        seen.insert(format!("results:{status}"));
        for message in all_messages(results) {
            let kind = message.message_type().expect("message type");
            let status = message.status().expect("message status");
            assert!(!matches!(kind, MessageType::Other(_)), "{name}: {kind}");
            assert!(!matches!(status, ValidationStatus::Other(_)), "{name}");
            seen.insert(format!("type:{kind}/status:{status}"));
        }
        // Serializing reproduces the captured wire values.
        let reserialized = serde_json::to_value(&response).unwrap();
        for field in ["reportingStatus", "clearanceStatus"] {
            if let Some(value) = case["response"].get(field) {
                assert_eq!(&reserialized[field], value, "{name}: {field}");
            }
        }
        assert_eq!(
            reserialized["validationResults"]["status"],
            case["response"]["validationResults"]["status"]
        );
    }
    for expected in [
        "REPORTED",
        "NOT_REPORTED",
        "CLEARED",
        "results:PASS",
        "results:WARNING",
        "results:ERROR",
        "type:INFO/status:PASS",
        "type:WARNING/status:WARNING",
        "type:ERROR/status:ERROR",
    ] {
        assert!(seen.contains(expected), "capture lacks {expected}");
    }
}

#[test]
fn status_enums_map_known_wire_values() {
    for (wire, status) in [
        ("REPORTED", ReportingStatus::Reported),
        ("NOT_REPORTED", ReportingStatus::NotReported),
    ] {
        assert_eq!(ReportingStatus::from(wire), status);
        assert_eq!(status.as_str(), wire);
    }
    for (wire, status) in [
        ("CLEARED", ClearanceStatus::Cleared),
        ("NOT_CLEARED", ClearanceStatus::NotCleared),
    ] {
        assert_eq!(ClearanceStatus::from(wire.to_owned()), status);
        assert_eq!(status.to_string(), wire);
    }
    for (wire, status) in [
        ("PASS", ValidationStatus::Pass),
        ("WARNING", ValidationStatus::Warning),
        ("ERROR", ValidationStatus::Error),
    ] {
        assert_eq!(ValidationStatus::from(wire), status);
        assert_eq!(status.as_str(), wire);
    }
    for (wire, kind) in [
        ("INFO", MessageType::Info),
        ("WARNING", MessageType::Warning),
        ("ERROR", MessageType::Error),
    ] {
        assert_eq!(wire.parse::<MessageType>(), Ok(kind.clone()));
        assert_eq!(kind.to_string(), wire);
    }
}

#[test]
fn status_enums_preserve_unknown_values() {
    for raw in ["WARN", "reported", "", " CLEARED", "NEW_STATUS"] {
        let reporting = ReportingStatus::from(raw);
        let clearance = ClearanceStatus::from(raw.to_owned());
        let validation: ValidationStatus = raw.parse().unwrap();
        let kind = MessageType::from(raw);
        assert_eq!(reporting, ReportingStatus::Other(raw.into()));
        assert_eq!(clearance, ClearanceStatus::Other(raw.into()));
        assert_eq!(validation, ValidationStatus::Other(raw.into()));
        assert_eq!(kind, MessageType::Other(raw.into()));
        assert_eq!(reporting.as_str(), raw);
        assert_eq!(clearance.to_string(), raw);
        assert_eq!(validation.as_str(), raw);
        assert_eq!(kind.to_string(), raw);
    }
}

#[test]
fn status_enums_serde_round_trip_as_plain_strings() {
    let body = r#"{"clearedInvoice":null,"validationResults":{"infoMessages":{"type":"NOTICE","code":"c","category":null,"message":null,"status":"PASS"},"warningMessages":[{"type":"WARNING","code":null,"category":null,"message":null,"status":"WARN"}],"errorMessages":[],"status":"PARTIAL"},"reportingStatus":"QUEUED","clearanceStatus":"NOT_CLEARED","qrSellertStatus":null,"qrBuyertStatus":null}"#;
    let response: ValidationResponse = serde_json::from_str(body).unwrap();
    assert_eq!(
        response.reporting_status(),
        Some(&ReportingStatus::Other("QUEUED".into()))
    );
    assert_eq!(
        response.clearance_status(),
        Some(&ClearanceStatus::NotCleared)
    );
    let results = response.validation_results();
    assert_eq!(
        results.status(),
        Some(&ValidationStatus::Other("PARTIAL".into()))
    );
    let [info] = results.info_messages() else {
        panic!("expected one info message");
    };
    assert_eq!(
        info.message_type(),
        Some(&MessageType::Other("NOTICE".into()))
    );
    assert_eq!(info.status(), Some(&ValidationStatus::Pass));
    let warning = &results.warning_messages()[0];
    assert_eq!(warning.message_type(), Some(&MessageType::Warning));
    assert_eq!(
        warning.status(),
        Some(&ValidationStatus::Other("WARN".into()))
    );
    assert_eq!(serde_json::to_string(&response).unwrap(), body);

    for status in [ValidationStatus::Error, ValidationStatus::Other("x".into())] {
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, format!("\"{}\"", status.as_str()));
        assert_eq!(
            serde_json::from_str::<ValidationStatus>(&json).unwrap(),
            status
        );
    }
    assert!(serde_json::from_str::<ReportingStatus>("1").is_err());
}

/// Checks that the native client, the prepared request and the standalone decoder
/// read one response in the same way, down to the text of an error.
fn agreed<T: std::fmt::Debug + PartialEq>(
    [native, prepared, standalone]: [Result<T, ZatcaError>; 3],
    context: &str,
) -> Result<T, ZatcaError> {
    let details = |result: &Result<T, ZatcaError>| match result {
        Err(
            ZatcaError::Response(response)
            | ZatcaError::ClearanceDisabled(response)
            | ZatcaError::ResponseEncoding(response),
        ) => Some(response.body().to_owned()),
        Err(ZatcaError::ResponseDecode { response, .. }) => Some(response.body().to_owned()),
        _ => None,
    };
    for other in [native, prepared] {
        assert_eq!(format!("{other:?}"), format!("{standalone:?}"), "{context}");
        // `Debug` leaves out the body of an error.
        assert_eq!(details(&other), details(&standalone), "{context}");
        // `Debug` redacts credentials, so compare those as values too.
        assert_eq!(other.as_ref().ok(), standalone.as_ref().ok(), "{context}");
    }
    standalone
}

/// A client whose requests all get this response.
async fn client_answering(status: u16, body: &str) -> (ZatcaClient, MockServer) {
    let server = MockServer::start_async().await;
    server
        .mock_async(|_, then| {
            then.status(status).body(body);
        })
        .await;
    let mut client = ZatcaClient::new(Config::default()).unwrap();
    client.base_url = server.url("/");
    (client, server)
}

#[tokio::test]
async fn invoice_decoders_agree_on_every_kind_of_response() {
    use crate::invoice::{InvoiceSubType, InvoiceType};
    use InvoiceOperation::{Clearance, Compliance, Reporting, StandardReporting};
    use InvoiceOutcome::{Accepted, Duplicate, Rejected, Unknown};

    let accepted = r#"{"validationResults":{"infoMessages":{"code":"XSD_ZATCA_VALID"},"status":"PASS"},"reportingStatus":"REPORTED","clearanceStatus":"CLEARED","clearedInvoice":"PEludm9pY2UvPg=="}"#;
    let warning = r#"{"validationResults":{"warningMessages":[{"type":"WARNING","code":"BR-KSA-98"}],"status":"WARNING"},"reportingStatus":"REPORTED","clearanceStatus":"CLEARED"}"#;
    let rejected = r#"{"validationResults":{"errorMessages":[{"type":"ERROR","code":"BR-KSA-37"}],"status":"ERROR"},"reportingStatus":"NOT_REPORTED","clearanceStatus":"NOT_CLEARED"}"#;
    let unfamiliar = r#"{"validationResults":{"status":"PARTIAL"},"reportingStatus":"QUEUED","clearanceStatus":"QUEUED","added":1}"#;
    // Only the caller knows the status and the operation.
    let forged = r#"{"http_status":409,"httpStatus":208,"status":200,"operation":"Reporting","validationResults":{"http_status":208,"operation":"Clearance"}}"#;

    const CLEARANCE_DISABLED: &str =
        include_str!("../../tests/fixtures/clearance/specification-303.json");

    let simplified =
        super::tests::build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
    let standard = super::tests::build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
    let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
    let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
    for operation in [Reporting, Clearance, Compliance, StandardReporting] {
        let duplicate = |status| {
            (operation, status) == (Reporting, 409) || (operation, status) == (Clearance, 208)
        };
        for (status, body, expected) in [
            (200, accepted, Some(Accepted)),
            (202, warning, Some(Accepted)),
            (200, rejected, Some(Rejected)),
            (200, unfamiliar, Some(Unknown)),
            (200, forged, Some(Unknown)),
            (208, rejected, Some(Rejected)),
            (208, accepted, Some(Accepted)),
            (208, "", None),
            (409, "", None),
            (409, forged, None),
            (409, r#"{"reportingStatus":"REPORTED"}"#, None),
            (400, rejected, None),
            (303, CLEARANCE_DISABLED, None),
            (303, "", None),
            (400, forged, None),
            (401, "", None),
            (429, "slow down", None),
            (500, "<html>", None),
            (200, "", None),
            (200, "{broken", None),
            (200, "[]", None),
            (
                200,
                r#"{"reportingStatus":"REPORTED","clearanceStatus":"CLEARED"}"#,
                None,
            ),
        ] {
            let context = format!("{operation:?} {status} {body}");
            let (client, _server) = client_answering(status, body).await;
            let (native, prepared) = match operation {
                Reporting => (
                    client
                        .report_simplified_invoice(&simplified, &pcsid, None)
                        .await,
                    client.prepare_report_simplified_invoice(&simplified, &pcsid, None),
                ),
                Clearance => (
                    client.clear_standard_invoice(&standard, &pcsid, None).await,
                    client.prepare_clear_standard_invoice(&standard, &pcsid, None),
                ),
                StandardReporting => (
                    client
                        .report_standard_invoice(&standard, &pcsid, None)
                        .await,
                    client.prepare_report_standard_invoice(&standard, &pcsid, None),
                ),
                Compliance => (
                    client.check_invoice_compliance(&simplified, &ccsid).await,
                    client.prepare_check_invoice_compliance(&simplified, &ccsid),
                ),
            };
            let results = [
                native,
                prepared
                    .unwrap()
                    .decode_response(&HttpResponse::new(status, [], body.as_bytes())),
                ValidationResponse::decode_response(
                    operation,
                    &HttpResponse::new(status, [], body.as_bytes()),
                ),
            ];
            let expected = if duplicate(status) {
                Some(Duplicate)
            } else {
                expected
            };
            match agreed(results, &context) {
                Ok(response) => {
                    assert_eq!(Some(response.outcome()), expected, "{context}");
                    assert_eq!(response.http_status(), Some(status), "{context}");
                }
                Err(error) => {
                    assert_eq!(expected, None, "{context}: {error}");
                    assert_eq!(error.http_status(), Some(status), "{context}");
                }
            }
        }
    }
}

#[tokio::test]
async fn credential_decoders_agree_on_every_kind_of_response() {
    let body = |disposition: &str| {
        serde_json::json!({
            "requestID": 123, "dispositionMessage": disposition,
            "binarySecurityToken": "token", "secret": "secret",
            // Neither the environment nor the status comes from the body.
            "env": "Production", "environment": "production", "http_status": 500,
        })
        .to_string()
    };
    let (issued, not_compliant) = (body("ISSUED"), body("NOT_COMPLIANT"));
    let csr = super::tests::build_csr();
    let env = Environment::NonProduction;
    let ccsid = CsidCredentials::new(env, Some("1".into()), "token", "secret");
    let pcsid = CsidCredentials::new(env, None, "token", "secret");
    // Which of the three requests the response has credentials for.
    for (status, body, [compliance, production, renewal]) in [
        (200, issued.as_str(), [true, true, true]),
        (200, &not_compliant, [true, false, false]),
        (428, &not_compliant, [false, false, true]),
        (428, &issued, [false, false, false]),
        (200, "", [false; 3]),
        (200, "{broken", [false; 3]),
        (
            200,
            r#"{"requestID":123,"dispositionMessage":"ISSUED"}"#,
            [false; 3],
        ),
        (400, "bad", [false; 3]),
        (401, "", [false; 3]),
        (429, "slow down", [false; 3]),
        (503, r#"{"code":"down"}"#, [false; 3]),
    ] {
        let (client, _server) = client_answering(status, body).await;
        let bytes = body.as_bytes();

        let context = format!("compliance {status} {body}");
        let prepared = client.prepare_request_compliance_csid(&csr, "1").unwrap();
        let results = [
            client.request_compliance_csid(&csr, "1").await,
            prepared.decode_response(&HttpResponse::new(status, [], bytes)),
            ComplianceCsid::decode_response(env, &HttpResponse::new(status, [], bytes)),
        ];
        assert_eq!(agreed(results, &context).is_ok(), compliance, "{context}");

        let context = format!("production {status} {body}");
        let prepared = client.prepare_request_production_csid(&ccsid).unwrap();
        let results = [
            client.request_production_csid(&ccsid).await,
            prepared.decode_response(&HttpResponse::new(status, [], bytes)),
            ProductionCsid::decode_response(env, &HttpResponse::new(status, [], bytes)),
        ];
        assert_eq!(agreed(results, &context).is_ok(), production, "{context}");

        let context = format!("renewal {status} {body}");
        let prepared = client.prepare_renew_csid(&pcsid, &csr, "1", None).unwrap();
        let results = [
            client.renew_csid(&pcsid, &csr, "1", None).await,
            prepared.decode_response(&HttpResponse::new(status, [], bytes)),
            RenewalOutcome::decode_response(env, &HttpResponse::new(status, [], bytes)),
        ];
        let outcome = agreed(results, &context);
        assert_eq!(outcome.is_ok(), renewal, "{context}");
        if let Ok(outcome) = outcome {
            let (env, required) = match &outcome {
                RenewalOutcome::ComplianceRequired(credentials) => (credentials.env(), true),
                RenewalOutcome::Renewed(credentials) => (credentials.env(), false),
            };
            assert_eq!((env, required), (Environment::NonProduction, status == 428));
        }
    }
}
