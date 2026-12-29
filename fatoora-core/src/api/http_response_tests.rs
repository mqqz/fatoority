//! What a caller learns from a response, and from an error, about one request.
use super::*;
use crate::api::test_support::build_csr;
use crate::api::{
    ClientStateProblem, ComplianceCsid, HttpResponse, InvoiceOperation, InvoiceOutcome,
    RenewalOutcome,
};

use base64ct::{Base64, Encoding};

const TOKEN: &str = "new-token-value";
const SECRET: &str = "new-secret-value";
const INVOICE: &str = "PEludm9pY2UvPg==";

/// Answers every request with these bytes, then closes the connection. The answer says so:
/// otherwise the client may send its next request over a connection that is about to close.
fn answering(response: impl Into<Vec<u8>>) -> Server {
    let mut response = response.into();
    let headers = response.windows(2).position(|end| end == b"\r\n").unwrap() + 2;
    response.splice(headers..headers, *b"Connection: close\r\n");
    Server::start(move |_, stream| {
        let _ = stream.write_all(&response);
        false
    })
}

fn prepared(client: &ZatcaClient) -> crate::api::InvoiceRequest {
    client
        .prepare_clear_standard_invoice(&invoice(), &production(), None)
        .unwrap()
}

/// The errors of the three requests for credentials.
async fn credential_errors(client: &ZatcaClient) -> [ZatcaError; 3] {
    let csr = build_csr();
    let env = Environment::NonProduction;
    let compliance = ComplianceCsid::new(env, Some("1".into()), "token", "secret");
    [
        client
            .request_compliance_csid(&csr, "123456")
            .await
            .unwrap_err(),
        client
            .request_production_csid(&compliance)
            .await
            .unwrap_err(),
        client
            .renew_csid(&production(), &csr, "123456", None)
            .await
            .unwrap_err(),
    ]
}

#[tokio::test]
async fn a_response_is_kept_exactly_as_it_arrived() {
    // The body is not UTF-8, and a header has a byte outside ASCII.
    let server = answering(
        b"HTTP/1.1 503 Test\r\nX-Request-Id: abc-1\r\nX-Name: caf\xe9\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\nRetry-After: 30\r\nContent-Length: 6\r\n\r\n\xff\x00down"
            .to_vec(),
    );
    let client = server.client().build().unwrap();
    let request = prepared(&client);
    let response = client.send(&request).await.unwrap();
    assert_eq!(response.status(), 503);
    assert_eq!(response.body(), b"\xff\x00down");
    assert!(response.is_complete());
    assert_eq!(response.header("x-request-id"), Some("abc-1"));
    assert_eq!(response.header("X-REQUEST-ID"), Some("abc-1"));
    assert_eq!(response.header("x-name"), Some("caf\u{e9}"));
    assert_eq!(response.header("missing"), None);
    let cookies = response.headers().iter().filter(|(n, _)| n == "set-cookie");
    assert_eq!(cookies.count(), 2);
    assert_eq!(response.retry_after(), Some(Duration::from_secs(30)));

    let error = request.decode_response(&response).unwrap_err();
    assert_eq!(error.http_status(), Some(503));
    assert_eq!(error.retry_after(), Some(Duration::from_secs(30)));
    let details = details(error);
    assert_eq!(details["retry_after_seconds"], 30);
    assert_eq!(details["unsent"], false);
}

#[tokio::test]
async fn sending_and_decoding_is_the_same_as_the_call() {
    let body = r#"{"validationResults":{"status":"PASS"},"clearanceStatus":"CLEARED","clearedInvoice":"PEludm9pY2UvPg==","added":{"later":1}}"#;
    let server = Server::start(move |_, stream| respond(stream, 200, body));
    let client = server.client().build().unwrap();
    let request = prepared(&client);
    let response = client.send(&request).await.unwrap();
    let decoded = request.decode_response(&response).unwrap();
    assert_eq!(decoded, clear(&client).await.unwrap());
    // What the caller stores gives the same again. A field nobody knows yet stays there.
    let stored = ValidationResponse::decode_response(
        request.operation(),
        &HttpResponse::new(response.status(), [], response.body()),
    );
    assert_eq!(decoded, stored.unwrap());
    assert_eq!(response.body(), body.as_bytes());
    assert_eq!(decoded.outcome(), InvoiceOutcome::Accepted);
    assert_eq!(server.requests(), 2);
}

#[tokio::test]
async fn an_incomplete_body_is_never_decoded() {
    let partial = br#"{"validationResults":{"status":"PASS"},"clearanceStatus":"CLEARED"}"#;
    let mut broken = b"HTTP/1.1 200 OK\r\nRetry-After: 7\r\nContent-Length: 500\r\n\r\n".to_vec();
    broken.extend(partial);
    let stalled = broken.clone();
    let large = String::from_utf8(broken.clone())
        .unwrap()
        .replace("500", &partial.len().to_string());

    let broken = answering(broken);
    let stalled = Server::start(move |_, stream| {
        stream.write_all(&stalled).unwrap();
        stall()
    });
    let large = answering(large);
    for (server, client) in [
        (&broken, broken.client()),
        (
            &stalled,
            stalled.client().timeout(Duration::from_millis(500)),
        ),
        (&large, large.client().max_response_bytes(20)),
    ] {
        let client = client.build().unwrap();
        let request = prepared(&client);
        let response = client.send(&request).await.unwrap();
        assert!(!response.is_complete());
        assert_eq!(response.status(), 200);
        assert_eq!(response.retry_after(), Some(Duration::from_secs(7)));
        // What arrived reads like a whole answer that accepts the invoice.
        assert!(partial.starts_with(response.body()));
        let error = request.decode_response(&response).unwrap_err();
        assert_eq!(error.http_status(), Some(200));
        assert_eq!(error.kind(), ErrorKind::Network);
        assert!(!error.is_unsent());
        let too_large = matches!(error, ZatcaError::ResponseTooLarge { limit: 20, .. });
        assert_eq!(too_large, server.endpoint == large.endpoint, "{error:?}");
        assert!(too_large || matches!(error, ZatcaError::ResponseRead { .. }));
        let [compliance, production, renewal] = credential_errors(&client).await;
        // An OTP is taken once, so the requests that have one cannot be sent again.
        for error in [&compliance, &renewal] {
            let lost = matches!(error, ZatcaError::CredentialsResponseLost { .. });
            assert!(lost, "{error:?}");
            assert!(!error.is_transient() && !error.should_resend_to_confirm());
            assert_eq!(error.retry_after(), None);
        }
        // The exchange for production credentials has none.
        let unread = matches!(
            production,
            ZatcaError::ResponseRead { .. } | ZatcaError::ResponseTooLarge { .. }
        );
        assert!(unread, "{production:?}");
        for error in [compliance, production, renewal] {
            assert_eq!(error.http_status(), Some(200), "{error:?}");
            assert_eq!(error.kind(), ErrorKind::Network);
            assert!(!error.is_unsent());
        }
    }
}

#[tokio::test]
async fn no_answer_to_a_request_with_an_otp_cannot_be_asked_for_again() {
    // Receives the request, then closes the connection.
    let server = Server::start(|_, _| false);
    let client = server.client().build().unwrap();
    let [compliance, production, renewal] = credential_errors(&client).await;
    for error in [compliance, renewal] {
        let lost = matches!(
            error,
            ZatcaError::CredentialsResponseLost {
                http_status: None,
                ..
            }
        );
        assert!(lost, "{error:?}");
        assert!(!error.is_transient() && !error.should_resend_to_confirm());
        assert!(!error.is_unsent());
        assert_eq!(error.kind(), ErrorKind::Network);
        let details = crate::Error::from(error).details_json();
        let details: serde_json::Value = serde_json::from_str(&details).unwrap();
        assert_eq!(details["type"], "api_credentials_response_lost");
        assert_eq!(details["http_status"], serde_json::Value::Null);
        assert_eq!(details["transient"], false);
        assert_eq!(details["resend_to_confirm"], false);
    }
    assert!(
        matches!(production, ZatcaError::NetworkError(_)),
        "{production:?}"
    );
    // A prepared request that the caller sends says the same.
    let csr = build_csr();
    let request = client
        .prepare_request_compliance_csid(&csr, "123456")
        .unwrap();
    let error = client.send(&request).await.unwrap_err();
    assert!(
        matches!(error, ZatcaError::CredentialsResponseLost { .. }),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_credential_error_status_survives_a_lost_body() {
    for status in [400, 401, 428, 429, 500, 503] {
        let server = answering(format!(
            "HTTP/1.1 {status} Test\r\nRetry-After: 9\r\nContent-Length: 500\r\n\r\n{{\"secret\":\"{SECRET}"
        ));
        let client = server.client().build().unwrap();
        let [compliance, production, renewal] = credential_errors(&client).await;
        // HTTP 428 has the credentials of a renewal, so there the body matters.
        let lost = matches!(renewal, ZatcaError::CredentialsResponseLost { .. });
        assert_eq!(lost, status == 428, "{renewal:?}");
        for error in [compliance, production, renewal] {
            assert_eq!(error.http_status(), Some(status));
            assert!(!format!("{error} {error:?}").contains(SECRET));
            assert_eq!(
                error.kind() == ErrorKind::Unauthorized,
                status == 401,
                "{error:?}"
            );
            if !matches!(status, 401 | 428) {
                assert_eq!(error.retry_after(), Some(Duration::from_secs(9)));
            }
        }
    }
}

#[tokio::test]
async fn an_invoice_error_status_survives_a_lost_body() {
    for (status, kind, transient) in [
        (302, ErrorKind::Api, false),
        // Its message says whether clearance is disabled.
        (303, ErrorKind::Network, true),
        (400, ErrorKind::Network, true),
        (401, ErrorKind::Unauthorized, false),
        (403, ErrorKind::Api, false),
        (409, ErrorKind::Network, true),
        (413, ErrorKind::Api, false),
        (429, ErrorKind::Api, true),
        (503, ErrorKind::Api, true),
    ] {
        let answer = format!(
            "HTTP/1.1 {status} Test\r\nRetry-After: 9\r\nContent-Length: 500\r\n\r\n{{\"a\":"
        );
        let server = answering(answer);
        let broken = server.client().build().unwrap();
        let limited = server.client().max_response_bytes(1).build().unwrap();
        for (client, is_limited) in [(broken, false), (limited, true)] {
            let error = clear(&client).await.unwrap_err();
            assert_eq!(error.http_status(), Some(status));
            assert_eq!(error.kind(), kind, "{error:?}");
            // The messages of a 303, 400 or 409 are lost. A higher limit would show them.
            let lost = kind == ErrorKind::Network;
            assert_eq!(error.is_transient(), transient && !(lost && is_limited));
            let wait = (!lost).then_some(Duration::from_secs(9));
            assert_eq!(error.retry_after(), wait);
        }
    }
}

#[tokio::test]
async fn a_lost_redirect_is_only_unclear_for_a_clearance() {
    let answer = "HTTP/1.1 303 Test\r\nContent-Length: 500\r\n\r\n{\"message\":";
    let server = answering(answer.to_owned());
    let client = server.client().build().unwrap();
    let request = prepared(&client);
    let response = client.send(&request).await.unwrap();
    assert!(!response.is_complete());
    for operation in [
        InvoiceOperation::Clearance,
        InvoiceOperation::Reporting,
        InvoiceOperation::StandardReporting,
        InvoiceOperation::Compliance,
    ] {
        let request = crate::api::InvoiceRequest::new(request.request().clone(), operation);
        let error = request.decode_response(&response).unwrap_err();
        // For the others it is an answer, which sending again does not change.
        let unclear = operation == InvoiceOperation::Clearance;
        assert_eq!(matches!(error, ZatcaError::ResponseRead { .. }), unclear);
        assert_eq!(matches!(error, ZatcaError::Response(_)), !unclear);
        assert_eq!(error.is_transient(), unclear, "{operation:?}");
        assert_eq!(error.http_status(), Some(303));
    }
}

#[tokio::test]
async fn every_request_classifies_an_error_status_alike() {
    for (status, kind, transient) in [
        (400, ErrorKind::Api, false),
        (401, ErrorKind::Unauthorized, false),
        (403, ErrorKind::Api, false),
        (409, ErrorKind::Api, false),
        (429, ErrorKind::Api, true),
        (500, ErrorKind::Api, true),
        (502, ErrorKind::Api, true),
        (503, ErrorKind::Api, true),
        (504, ErrorKind::Api, true),
    ] {
        for body in ["", "<html>gateway</html>", r#"{"message":"why","new":[1]}"#] {
            let server = Server::start(move |_, stream| respond(stream, status, body));
            let client = server.client().build().unwrap();
            let [compliance, production, renewal] = credential_errors(&client).await;
            let clearance = clear(&client).await.unwrap_err();
            for (error, has_otp) in [
                (compliance, true),
                (production, false),
                (renewal, true),
                (clearance, false),
            ] {
                let context = format!("{status} {body}: {error:?}");
                assert_eq!(error.http_status(), Some(status), "{context}");
                assert_eq!(error.kind(), kind, "{context}");
                // An OTP is taken once, also by a request that ZATCA answered with an error.
                let transient = transient && !has_otp;
                assert_eq!(error.is_transient(), transient, "{context}");
                assert!(!has_otp || !error.should_resend_to_confirm(), "{context}");
                assert!(!error.is_unsent(), "{context}");
                assert_eq!(error.retry_after(), None);
                // The conversion to the shared error and the binding details keep them.
                let error = crate::Error::from(error);
                assert_eq!(error.kind(), kind);
                let details: serde_json::Value =
                    serde_json::from_str(&error.details_json()).unwrap();
                assert_eq!(details["http_status"], status, "{context}");
                assert_eq!(details["transient"], transient, "{context}");
                assert_eq!(details["unsent"], false, "{context}");
                assert!(details.get("retry_after_seconds").is_none());
            }
        }
    }
}

/// The stored answer says the same as the call: only the kind of request matters.
#[test]
fn no_answer_to_a_request_with_an_otp_asks_to_send_it_again() {
    let env = Environment::Simulation;
    // 200 with `{}` has no credentials, so they are lost.
    for status in [200, 400, 401, 403, 429, 500, 503] {
        let compliance =
            ComplianceCsid::decode_response(env, &HttpResponse::new(status, [], b"{}"))
                .unwrap_err();
        let renewal = RenewalOutcome::decode_response(env, &HttpResponse::new(status, [], b"{}"))
            .unwrap_err();
        for error in [compliance, renewal] {
            assert_eq!(error.http_status(), Some(status));
            assert!(!error.is_transient(), "{error:?}");
            assert!(!error.should_resend_to_confirm(), "{error:?}");
        }
        // The exchange for production credentials has no OTP.
        let production =
            ProductionCsid::decode_response(env, &HttpResponse::new(status, [], b"{}"))
                .unwrap_err();
        assert_eq!(production.is_transient(), status >= 429, "{production:?}");
    }
}

#[test]
fn text_that_is_not_utf8_is_never_repaired() {
    let mut body = format!(
        r#"{{"requestID":1,"dispositionMessage":"ISSUED","binarySecurityToken":"{TOKEN}","secret":"{SECRET}?"}}"#
    )
    .into_bytes();
    let position = body.iter().position(|byte| *byte == b'?').unwrap();
    body[position] = 0xff;
    let env = Environment::Simulation;
    let mut accepted = CLEARED.as_bytes().to_vec();
    accepted.insert(2, 0xff);
    for (error, credentials, has_otp) in [
        (
            ComplianceCsid::decode_response(env, &HttpResponse::new(200, [], body.clone()))
                .unwrap_err(),
            true,
            true,
        ),
        (
            ProductionCsid::decode_response(env, &HttpResponse::new(200, [], body.clone()))
                .unwrap_err(),
            true,
            false,
        ),
        (
            RenewalOutcome::decode_response(env, &HttpResponse::new(200, [], body.clone()))
                .unwrap_err(),
            true,
            true,
        ),
        (
            ValidationResponse::decode_response(
                InvoiceOperation::Clearance,
                &HttpResponse::new(200, [], accepted),
            )
            .unwrap_err(),
            false,
            false,
        ),
    ] {
        let ZatcaError::ResponseEncoding(response) = &error else {
            panic!("{error:?}");
        };
        assert_eq!(response.body().contains("<redacted>"), credentials);
        assert_eq!(error.http_status(), Some(200));
        assert_eq!(error.kind(), ErrorKind::Parse);
        assert!(!format!("{error} {error:?} {}", response.body()).contains(SECRET));
        assert_eq!(
            details(error),
            serde_json::json!({
                "type": "api_response_encoding", "http_status": 200,
                "transient": false, "unsent": false, "resend_to_confirm": !has_otp,
            })
        );
    }
    // A duplicate only needs the status.
    for (operation, status) in [
        (InvoiceOperation::Reporting, 409),
        (InvoiceOperation::Clearance, 208),
    ] {
        let duplicate =
            ValidationResponse::decode_response(operation, &HttpResponse::new(status, [], b"\xff"))
                .unwrap();
        assert_eq!(duplicate.outcome(), InvoiceOutcome::Duplicate);
    }
}

#[test]
fn retry_after_takes_seconds_or_a_date() {
    let date = ("Date", "Tue, 06 Oct 2026 08:49:00 GMT");
    let nested = "(".repeat(1_000_000);
    for (value, date, expected) in [
        ("120", None, Some(120)),
        (" 0 ", None, Some(0)),
        ("Tue, 06 Oct 2026 08:49:37 GMT", Some(date), Some(37)),
        // Already over.
        ("Tue, 06 Oct 2026 08:00:00 GMT", Some(date), Some(0)),
        // Without `Date` there is nothing to compare with.
        ("Tue, 06 Oct 2026 08:49:37 GMT", None, None),
        ("", None, None),
        ("-5", None, None),
        ("1.5", Some(date), None),
        // Every binding can represent the longest wait.
        ("99999999999999", None, Some(u32::MAX.into())),
        ("99999999999999999999999", None, Some(u32::MAX.into())),
        (
            "Tue, 06 Oct 8426 08:49:00 GMT",
            Some(date),
            Some(u32::MAX.into()),
        ),
        ("soon", Some(date), None),
        // Not the zone or the day of the week that HTTP asks for, but clear.
        ("Tue, 06 Oct 2026 11:49:37 +0300", Some(date), Some(37)),
        ("Mon, 06 Oct 2026 08:49:37 GMT", Some(date), Some(37)),
        // This format can have comments in comments, and a header comes from the network.
        (&nested, Some(date), None),
    ] {
        let headers = [("RETRY-AFTER", value)].into_iter().chain(date);
        let headers = headers.map(|(name, value)| (name.to_owned(), value.to_owned()));
        let response = HttpResponse::new(429, headers, "slow down");
        assert_eq!(
            response.retry_after(),
            expected.map(Duration::from_secs),
            "{value:?}"
        );
    }
    assert_eq!(HttpResponse::new(429, [], "").retry_after(), None);
}

#[test]
fn nothing_that_reaches_a_log_has_the_invoice_or_credentials() {
    let body = serde_json::json!({
        "validationResults": {"status": "ERROR", "errorMessages": [{"code": "BR-KSA-37"}]},
        "clearanceStatus": "CLEARED", "clearedInvoice": INVOICE, "echo": {"invoice": INVOICE},
    })
    .to_string();
    let headers = [("set-cookie".to_owned(), "session=1".to_owned())];
    let response = HttpResponse::new(200, headers, body.as_str());
    let shown = format!("{response:?}");
    assert!(
        shown.contains("200") && shown.contains(&body.len().to_string()),
        "{shown}"
    );
    assert!(
        !shown.contains(INVOICE) && !shown.contains("session"),
        "{shown}"
    );

    let clearance = InvoiceOperation::Clearance;
    let decode = |status, body: &str| {
        ValidationResponse::decode_response(clearance, &HttpResponse::new(status, [], body))
    };
    let decoded = decode(200, &body).unwrap();
    let shown = format!("{decoded:?}");
    assert!(
        shown.contains("BR-KSA-37") && shown.contains("<redacted>"),
        "{shown}"
    );
    let cut_off = &body[..body.len() - 2];
    let text = format!("\"{INVOICE}\"");
    for error in [
        // Contradictory, so not accepted.
        decoded.ensure_accepted().unwrap_err(),
        decode(400, &body).unwrap_err(),
        decode(400, cut_off).unwrap_err(),
        decode(200, cut_off).unwrap_err(),
        // serde repeats text it did not expect.
        decode(200, &text).unwrap_err(),
    ] {
        let shown = format!("{error} {error:?} {error:#?}");
        assert!(!shown.contains(INVOICE), "{shown}");
        if let ZatcaError::Response(response) = &error {
            // Reading it is a choice.
            assert!(response.body().contains(INVOICE));
        }
        let details = details(error).to_string();
        assert!(!details.contains(INVOICE), "{details}");
        assert!(details.contains("<redacted>"), "{details}");
    }
    // Neither the word alone nor a page of a gateway is an invoice.
    for body in [
        "invoice not received",
        "Invoice &lt;1&gt; not received",
        "<html><b>Invoice</b> PENDINGAPPROVAL</html>",
        r#"{"message":"wrong secret"}"#,
        r#""Invalid Request""#,
    ] {
        let error = decode(400, body).unwrap_err();
        assert_eq!(details(error)["body"], body);
    }

    let body = format!(r#"{{"binarySecurityToken":"{TOKEN}","secret":"{SECRET}"}}"#);
    let response = HttpResponse::new(200, [], body);
    let shown = format!("{response:?} {response:#?}");
    assert!(!shown.contains(TOKEN) && !shown.contains(SECRET), "{shown}");
}

#[test]
fn a_wrapped_invoice_or_credential_stays_out_of_the_details() {
    let xml = r#"<?xml version="1.0"?><Invoice xmlns="urn:x">secret-inv</Invoice>"#;
    let encoded = Base64::encode_string(xml.as_bytes());
    let with_bom = Base64::encode_string(format!("\u{feff}{xml}").as_bytes());
    let token = Base64::encode_string(b"MIICPTCCAeOgAwIBAgIG");
    // What the client sends: a gateway can repeat it.
    let basic = Base64::encode_string(format!("{token}:{SECRET}").as_bytes());
    let credentials = format!(r#"{{"binarySecurityToken":"{token}","secret":"{SECRET}"}}"#);
    let cleared = format!(r#"{{"clearedInvoice":"{encoded}"}}"#);
    let quoted = |text: &str| serde_json::json!(text).to_string();
    let nested = |text: &str| serde_json::json!({"data": [text], "why": "kept"}).to_string();
    let mut bodies = vec![
        xml.to_owned(),
        r#"<ubl:Invoice xmlns:ubl="urn:x">secret-inv</ubl:Invoice>"#.to_owned(),
        "<soap>&lt;Invoice&gt;secret-inv".to_owned(),
        format!("<soap>{encoded}</soap>"),
        encoded.clone(),
        with_bom,
        token.clone(),
        format!("bad header Authorization: Basic {basic}"),
        format!("secret={SECRET}"),
        cleared.clone(),
        credentials.clone(),
    ];
    for text in bodies.clone() {
        bodies.extend([quoted(&text), nested(&text), nested(&nested(&text))]);
    }
    let is_leaked = |text: &str| {
        ["secret-inv", &encoded[..20], &token, &basic, SECRET]
            .iter()
            .any(|needle| text.contains(needle))
    };
    for body in bodies {
        for status in [200, 400, 401, 500] {
            let decoded = ValidationResponse::decode_response(
                InvoiceOperation::Clearance,
                &HttpResponse::new(status, [], body.as_bytes()),
            );
            let error = decoded.unwrap_err();
            assert!(!is_leaked(&format!("{error} {error:?}")), "{error:?}");
            let details = details(error);
            assert!(!is_leaked(&details.to_string()), "{details}");
            let shown = details["body"].as_str().unwrap();
            assert!(shown.contains("<redacted>"), "{details}");
            assert_eq!(shown.contains("kept"), body.contains("kept"), "{shown}");
        }
        let env = Environment::Simulation;
        for status in [200, 400, 401, 428, 500] {
            for error in [
                ComplianceCsid::decode_response(
                    env,
                    &HttpResponse::new(status, [], body.as_bytes()),
                )
                .err(),
                ProductionCsid::decode_response(
                    env,
                    &HttpResponse::new(status, [], body.as_bytes()),
                )
                .err(),
                RenewalOutcome::decode_response(
                    env,
                    &HttpResponse::new(status, [], body.as_bytes()),
                )
                .err(),
            ] {
                let error = error.unwrap();
                if let ZatcaError::Response(response)
                | ZatcaError::ResponseDecode { response, .. } = &error
                {
                    assert!(!is_leaked(response.body()), "{}", response.body());
                }
                assert!(!is_leaked(&format!("{error} {error:?}")), "{error:?}");
                let details = details(error);
                assert!(!is_leaked(&details.to_string()), "{details}");
            }
        }
    }

    // A message can repeat the invoice in an answer that is otherwise fine.
    let body = serde_json::json!({
        "validationResults": {"status": "ERROR", "errorMessages": [{"message": encoded}]},
        "clearanceStatus": "NOT_CLEARED",
    });
    let decoded = ValidationResponse::decode_response(
        InvoiceOperation::Clearance,
        &HttpResponse::new(200, [], body.to_string().as_bytes()),
    );
    let error = decoded.unwrap().ensure_accepted().unwrap_err();
    assert!(!is_leaked(&details(error).to_string()));
}

#[test]
fn a_successful_answer_for_credentials_is_never_in_the_error() {
    // Nothing marks the values here, so the whole body stays out.
    let body = format!(r#"{{"token":"{TOKEN}","key":["{SECRET}"]}}"#);
    let env = Environment::Simulation;
    for error in [
        ComplianceCsid::decode_response(env, &HttpResponse::new(200, [], body.as_bytes()))
            .unwrap_err(),
        ProductionCsid::decode_response(env, &HttpResponse::new(200, [], body.as_bytes()))
            .unwrap_err(),
        ProductionCsid::decode_response(env, &HttpResponse::new(428, [], body.as_bytes()))
            .unwrap_err(),
    ] {
        assert_eq!(details(error)["body"], "<redacted>");
    }
}

#[tokio::test]
async fn a_request_only_goes_where_it_was_prepared_for() {
    let own = Server::start(|_, stream| respond(stream, 200, CLEARED));
    let other = Server::start(|_, stream| respond(stream, 200, CLEARED));
    let request = prepared(&own.client().build().unwrap());
    let error = other
        .client()
        .build()
        .unwrap()
        .send(&request)
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        ZatcaError::ClientState(ClientStateProblem::EndpointMismatch)
    ));
    assert!(error.is_unsent() && !error.is_transient());
    assert_eq!((own.requests(), other.requests()), (0, 0));
}

#[tokio::test]
async fn a_request_does_not_go_to_a_nested_or_enclosing_endpoint() {
    let server = Server::start(|_, stream| respond(stream, 200, CLEARED));
    let clients = ["", "/", "/api", "/api/simulation/", "/api/compliance"].map(|path| {
        ZatcaClient::builder(Environment::NonProduction)
            .endpoint(format!("{}{path}", server.endpoint))
            .no_proxy()
            .build()
            .unwrap()
    });
    for (from, own) in clients.iter().enumerate() {
        let request = prepared(own);
        for (to, client) in clients.iter().enumerate() {
            // The first two are the same address, with and without the last slash.
            let same = from.max(1) == to.max(1);
            let sent = client.send(&request).await;
            assert_eq!(sent.is_ok(), same, "{from} {to}");
            if let Err(error) = sent {
                assert!(matches!(
                    error,
                    ZatcaError::ClientState(ClientStateProblem::EndpointMismatch)
                ));
            }
        }
    }
    assert_eq!(server.requests(), 7);
}

#[test]
fn a_request_that_does_not_fit_says_why() {
    for (problem, reason) in [
        (
            ClientStateProblem::EnvironmentMismatch,
            "environment_mismatch",
        ),
        (ClientStateProblem::EndpointMismatch, "endpoint_mismatch"),
        (ClientStateProblem::MissingRequestId, "missing_request_id"),
        (
            ClientStateProblem::InvoiceNotSimplified,
            "invoice_not_simplified",
        ),
        (
            ClientStateProblem::InvoiceNotStandard,
            "invoice_not_standard",
        ),
        (
            ClientStateProblem::UnsupportedLanguage,
            "unsupported_language",
        ),
    ] {
        let error = ZatcaError::ClientState(problem);
        let source = std::error::Error::source(&error).unwrap();
        assert_eq!(source.to_string(), problem.to_string());
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert_eq!(
            details(error),
            serde_json::json!({
                "type": "client_state", "reason": reason,
                "diagnostics": [{"message": problem.to_string()}],
                "transient": false, "unsent": true, "resend_to_confirm": false,
            })
        );
    }
}

#[tokio::test]
async fn only_a_failed_connection_is_known_to_be_unsent() {
    // Reads the request and hangs up: ZATCA could have processed it.
    let hangs_up = Server::start(|_, _| false);
    let error = clear(&hangs_up.client().build().unwrap())
        .await
        .unwrap_err();
    assert!(matches!(error, ZatcaError::NetworkError(_)), "{error:?}");
    assert!(error.is_transient() && !error.is_unsent());
    assert_eq!(details(error)["unsent"], false);
    assert_eq!(hangs_up.requests(), 1);

    // The proxy refuses the tunnel, so the request stays here.
    let proxy = answering("HTTP/1.1 407 Test\r\nContent-Length: 0\r\n\r\n");
    let client = builder()
        .endpoint("https://zatca.invalid")
        .proxy(proxy.endpoint.replace("//", "//user:pass-word@"))
        .build()
        .unwrap();
    let error = clear(&client).await.unwrap_err();
    assert!(matches!(error, ZatcaError::ConnectFailed(_)), "{error:?}");
    assert!(!format!("{error} {error:?}").contains("pass-word"));
    let details = details(error);
    assert_eq!(details["type"], "network");
    assert_eq!(details["unsent"], true);
    assert_eq!(details["transient"], true);
}

#[test]
fn the_causes_of_an_error_are_not_repeated() {
    #[derive(Debug)]
    struct Failed(&'static str, Option<Box<Failed>>);
    impl std::fmt::Display for Failed {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(self.0)
        }
    }
    impl std::error::Error for Failed {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            self.1.as_deref().map(|cause| cause as _)
        }
    }
    let refused = || Some(Box::new(Failed("connection refused", None)));
    let repeated = Failed("connect: connection refused", refused());
    assert_eq!(
        crate::api::with_causes(&Failed("cannot send", Some(Box::new(repeated)))),
        "cannot send: connect: connection refused"
    );
}

#[tokio::test]
async fn a_request_that_cannot_be_built_is_an_error() {
    let server = Server::start(|_, stream| respond(stream, 200, CLEARED));
    let client = server.client().build().unwrap();
    let request = client.new_request("NOT A METHOD", "");
    let error = client.send(&request).await.unwrap_err();
    assert!(matches!(error, ZatcaError::Http(_)), "{error:?}");
    assert!(error.is_unsent());
    assert_eq!(server.requests(), 0);
}
