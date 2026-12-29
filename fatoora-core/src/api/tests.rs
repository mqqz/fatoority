use super::*;
use crate::{
    csr::CsrProperties,
    invoice::{
        Address, CountryCode, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, Party,
        SellerRole, VatCategory,
    },
};
use httpmock::{Method::PATCH, Method::POST, MockServer};
use std::path::Path;

const TEST_TOKEN: &str = "TUlJQ1BUQ0NBZU9nQXdJQkFnSTOKEN";
const TEST_SECRET: &str = "Dehvg1fc8GF6Jwt5bOxXwC6enSECRET";

fn assert_redacted(rendered: &str) {
    assert!(!rendered.contains(TEST_TOKEN), "token leaked: {rendered}");
    assert!(!rendered.contains(TEST_SECRET), "secret leaked: {rendered}");
    assert!(
        rendered.contains("<redacted>"),
        "missing marker: {rendered}"
    );
}

#[test]
fn csid_credentials_debug_redacts_token_and_secret() {
    let compliance = CsidCredentials::<Compliance>::new(
        Environment::Simulation,
        Some("1234567890123".into()),
        TEST_TOKEN,
        TEST_SECRET,
    );
    let production =
        CsidCredentials::<Production>::new(Environment::Production, None, TEST_TOKEN, TEST_SECRET);
    for rendered in [
        format!("{compliance:?}"),
        format!("{compliance:#?}"),
        format!("{production:?}"),
        format!("{production:#?}"),
    ] {
        assert_redacted(&rendered);
        assert!(rendered.contains("CsidCredentials"));
    }
    let rendered = format!("{compliance:?}");
    assert!(rendered.contains("Simulation"));
    assert!(rendered.contains("1234567890123"));
    // Accessors still expose the real values.
    assert_eq!(compliance.binary_security_token(), TEST_TOKEN);
    assert_eq!(compliance.secret(), TEST_SECRET);
}

#[test]
fn zatca_client_debug_contains_no_credentials() {
    let client = ZatcaClient::new(Config::default()).unwrap();
    for rendered in [format!("{client:?}"), format!("{client:#?}")] {
        assert!(!rendered.contains("Authorization"));
        assert!(!rendered.contains("secret"));
    }
}

#[test]
fn deserialize_validation_response_with_info_object() {
    let payload = r#"{
      "validationResults": {
        "infoMessages": {
          "type": "INFO",
          "code": "XSD_ZATCA_VALID",
          "category": "XSD validation",
          "message": "Complied with UBL 2.1 standards in line with ZATCA specifications",
          "status": "PASS"
        }
      },
      "warningMessages": [],
      "errorMessages": [],
      "status": "PASS",
      "reportingStatus": "REPORTED",
      "clearanceStatus": null,
      "qrSellertStatus": null,
      "qrBuyertStatus": null
    }"#;

    let parsed: ValidationResponse = serde_json::from_str(payload).expect("deserialize");
    let info = parsed.validation_results().info_messages();
    assert_eq!(info.len(), 1);
    assert_eq!(info[0].code(), Some("XSD_ZATCA_VALID"));
}

#[test]
fn deserialize_validation_response_with_info_array() {
    let payload = r#"{
      "validationResults": {
        "infoMessages": [
          {
            "type": "INFO",
            "code": "XSD_ZATCA_VALID",
            "category": "XSD validation",
            "message": "Complied with UBL 2.1 standards in line with ZATCA specifications",
            "status": "PASS"
          }
        ],
        "warningMessages": [],
        "errorMessages": [
          {
            "type": "ERROR",
            "code": "BR-KSA-37",
            "category": "KSA",
            "message": "The seller address building number must contain 4 digits.",
            "status": "ERROR"
          }
        ],
        "status": "ERROR"
      },
      "reportingStatus": "NOT_REPORTED",
      "clearanceStatus": null,
      "qrSellertStatus": null,
      "qrBuyertStatus": null
    }"#;

    let parsed: ValidationResponse = serde_json::from_str(payload).expect("deserialize");
    assert_eq!(parsed.validation_results().info_messages().len(), 1);
    assert_eq!(parsed.validation_results.error_messages.len(), 1);
}

#[test]
fn deserialize_validation_response_defaults_info_messages() {
    let payload = r#"{
      "validationResults": {
        "warningMessages": [],
        "errorMessages": [],
        "status": "PASS"
      },
      "reportingStatus": "REPORTED",
      "clearanceStatus": null,
      "qrSellertStatus": null,
      "qrBuyertStatus": null
    }"#;

    let parsed: ValidationResponse = serde_json::from_str(payload).expect("deserialize");
    assert!(parsed.validation_results().info_messages().is_empty());
}

#[test]
fn csid_credentials_new_stores_env() {
    let creds = CsidCredentials::<Compliance>::new(
        Environment::Simulation,
        Some("10".into()),
        "token",
        "secret",
    );
    assert_eq!(creds.env(), Environment::Simulation);
    assert_eq!(creds.request_id(), Some("10"));
}

#[test]
fn response_getters_expose_fields() {
    let payload = r#"{
      "validationResults": {
        "infoMessages": {
          "type": "INFO",
          "code": "INFO_CODE",
          "category": "Info",
          "message": "ok",
          "status": "PASS"
        },
        "warningMessages": [
          {
            "type": "WARN",
            "code": "WARN_CODE",
            "category": "Warn",
            "message": "warn",
            "status": "WARN"
          }
        ],
        "errorMessages": [],
        "status": "PASS"
      },
      "reportingStatus": "REPORTED",
      "clearanceStatus": "CLEARED",
      "qrSellertStatus": "OK",
      "qrBuyertStatus": "OK"
    }"#;

    let parsed: ValidationResponse = serde_json::from_str(payload).expect("deserialize");
    assert_eq!(parsed.reporting_status(), Some(&ReportingStatus::Reported));
    assert_eq!(parsed.clearance_status(), Some(&ClearanceStatus::Cleared));
    assert_eq!(parsed.qr_seller_status(), Some("OK"));
    assert_eq!(parsed.qr_buyer_status(), Some("OK"));

    let results = parsed.validation_results();
    assert_eq!(results.status(), Some(&ValidationStatus::Pass));
    assert_eq!(results.warning_messages().len(), 1);
    let warning = &results.warning_messages()[0];
    assert_eq!(
        warning.message_type(),
        Some(&MessageType::Other("WARN".into()))
    );
    assert_eq!(warning.status().map(ValidationStatus::as_str), Some("WARN"));
    assert_eq!(results.error_messages().len(), 0);

    assert_eq!(results.info_messages().len(), 1);
    let message = &results.info_messages()[0];
    assert_eq!(message.message_type(), Some(&MessageType::Info));
    assert_eq!(message.code(), Some("INFO_CODE"));
    assert_eq!(message.category(), Some("Info"));
    assert_eq!(message.message(), Some("ok"));
    assert_eq!(message.status(), Some(&ValidationStatus::Pass));
}

#[test]
fn error_response_getters_expose_fields() {
    let unauthorized = UnauthorizedResponse {
        timestamp: Some(1),
        status: Some(401),
        error: Some("Unauthorized".into()),
        message: Some("nope".into()),
    };
    assert_eq!(unauthorized.timestamp(), Some(1));
    assert_eq!(unauthorized.status(), Some(401));
    assert_eq!(unauthorized.error(), Some("Unauthorized"));
    assert_eq!(unauthorized.message(), Some("nope"));

    let server_error = ServerErrorResponse {
        http_status: Some(500),
        retry_after: None,
        had_otp: false,
        category: Some("Server".into()),
        code: Some("ERR".into()),
        message: Some("boom".into()),
    };
    assert_eq!(server_error.category(), Some("Server"));
    assert_eq!(server_error.code(), Some("ERR"));
    assert_eq!(server_error.message(), Some("boom"));
}

#[test]
fn build_endpoint_trims_leading_slash() {
    let client = ZatcaClient::new(Config::default()).expect("client");
    let with_slash = client.build_endpoint("/invoices/reporting/single");
    let without_slash = client.build_endpoint("invoices/reporting/single");
    assert_eq!(with_slash, without_slash);
}

#[test]
fn ensure_env_rejects_mismatch() {
    let client = ZatcaClient::new(Config::default()).expect("client");
    let creds =
        CsidCredentials::<Compliance>::new(Environment::Production, None, "token", "secret");
    let err = client.ensure_env(&creds).expect_err("env mismatch");
    assert!(matches!(err, ZatcaError::ClientState(_)));
}

#[tokio::test]
async fn report_rejects_standard_invoice() {
    let signed_invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));

    let creds = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
    let client = ZatcaClient::new(Config::default()).expect("client");

    let result = client
        .report_simplified_invoice(&signed_invoice, &creds, None)
        .await;
    assert!(matches!(
        result,
        Err(ZatcaError::ClientState(
            ClientStateProblem::InvoiceNotSimplified
        ))
    ));
}

#[tokio::test]
async fn clearance_rejects_simplified_invoice() {
    let signed_invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));

    let creds = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
    let client = ZatcaClient::new(Config::default()).expect("client");

    let result = client
        .clear_standard_invoice(&signed_invoice, &creds, None)
        .await;
    assert!(matches!(
        result,
        Err(ZatcaError::ClientState(
            ClientStateProblem::InvoiceNotStandard
        ))
    ));
}

#[tokio::test]
async fn compliance_rejects_env_mismatch() {
    let signed_invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
    let client = ZatcaClient::new(Config::default()).expect("client");
    let creds = CsidCredentials::new(Environment::Production, None, "token", "secret");

    let result = client
        .check_invoice_compliance(&signed_invoice, &creds)
        .await;
    assert!(matches!(
        result,
        Err(ZatcaError::ClientState(
            ClientStateProblem::EnvironmentMismatch
        ))
    ));
}

#[tokio::test]
async fn post_ccsid_requires_request_id() {
    let client = ZatcaClient::new(Config::default()).expect("client");
    let creds = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

    let result = client.request_production_csid(&creds).await;
    assert!(matches!(
        result,
        Err(ZatcaError::ClientState(
            ClientStateProblem::MissingRequestId
        ))
    ));
}

fn local_client(endpoint: String) -> ZatcaClient {
    ZatcaClient::builder(Environment::NonProduction)
        .endpoint(endpoint)
        .build()
        .expect("client")
}

#[test]
fn with_timeout_rejects_zero() {
    let err = ZatcaClient::with_timeout(Config::default(), std::time::Duration::ZERO).unwrap_err();
    assert!(
        matches!(
            err,
            ZatcaError::ClientConfig(ClientConfigProblem::InvalidTimeout)
        ),
        "{err:?}"
    );
    assert_eq!(err.kind(), crate::ErrorKind::InvalidInput);
    assert!(err.to_string().contains("greater than zero"), "{err}");
    assert!(
        ZatcaClient::with_timeout(Config::default(), std::time::Duration::from_secs(5)).is_ok()
    );
}

#[test]
fn with_timeout_fails_stalled_requests_as_network_errors() {
    use std::io::Read;
    // Accepts the connection and reads the request but never answers.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_millis(50)))
            .unwrap();
        let mut buffer = [0u8; 4096];
        while done_rx.try_recv().is_err() {
            let _ = stream.read(&mut buffer);
        }
    });
    let endpoint = format!("http://{address}/");

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let started = std::time::Instant::now();
    let err = rt.block_on(async {
        let client = ZatcaClient::builder(Environment::NonProduction)
            .endpoint(endpoint)
            .timeout(std::time::Duration::from_millis(200))
            .build()
            .expect("client");
        client
            .request_compliance_csid(&build_csr(), "123456")
            .await
            .unwrap_err()
    });
    done_tx.send(()).unwrap();
    server.join().unwrap();

    // The request has an OTP, so the same one cannot be sent again.
    let lost = matches!(
        err,
        ZatcaError::CredentialsResponseLost {
            http_status: None,
            ..
        }
    );
    assert!(lost, "{err:?}");
    assert!(!err.is_transient() && !err.should_resend_to_confirm() && !err.is_unsent());
    assert_eq!(err.kind(), crate::ErrorKind::Network);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "timeout was not applied"
    );
}

#[test]
fn interrupted_renewal_body_loses_the_credentials() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        for status in [200, 428] {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 8192];
            let _ = stream.read(&mut request).unwrap();
            write!(
                stream,
                "HTTP/1.1 {status} Test\r\nContent-Length: 500\r\nConnection: close\r\n\r\n{{\"secret\":\"{TEST_SECRET}\""
            )
            .unwrap();
        }
    });
    let endpoint = format!("http://{address}/");
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let current =
            ProductionCsid::new(Environment::NonProduction, None, TEST_TOKEN, TEST_SECRET);
        for status in [200, 428] {
            let err = client
                .renew_csid(&current, &build_csr(), "123456", None)
                .await
                .unwrap_err();
            let lost = matches!(err, ZatcaError::CredentialsResponseLost { .. });
            assert!(lost, "{err:?}");
            assert_eq!(err.http_status(), Some(status));
            assert!(!err.is_transient() && !err.should_resend_to_confirm());
            assert!(!format!("{err} {err:?}").contains(TEST_SECRET));
        }
    });
    server.join().unwrap();
}

#[test]
fn renewal_credentials_stay_in_their_environment() {
    let client = |env| ZatcaClient::new(Config::new(env)).expect("client");
    let simulation = client(Environment::Simulation);
    let sandbox = client(Environment::NonProduction);
    let current = ProductionCsid::new(Environment::Simulation, None, "token", "secret");
    let csr = build_csr();
    let mismatch = |result: Result<(), ZatcaError>| {
        assert!(matches!(result, Err(ZatcaError::ClientState(_))));
    };
    mismatch(
        sandbox
            .prepare_renew_csid(&current, &csr, "123456", None)
            .map(drop),
    );

    let body = br#"{"requestID":88,"dispositionMessage":"NOT_COMPLIANT","binarySecurityToken":"new","secret":"key"}"#;
    let outcome = simulation
        .prepare_renew_csid(&current, &csr, "123456", None)
        .unwrap()
        .decode_response(&HttpResponse::new(428, [], body))
        .unwrap();
    let provisional = ComplianceCsid::new(Environment::Simulation, Some("88".into()), "new", "key");
    assert_eq!(
        outcome,
        RenewalOutcome::ComplianceRequired(provisional.clone())
    );
    let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
    mismatch(
        sandbox
            .prepare_check_invoice_compliance(&invoice, &provisional)
            .map(drop),
    );
    mismatch(
        sandbox
            .prepare_request_production_csid(&provisional)
            .map(drop),
    );
    // In their own environment they work for both.
    assert!(
        simulation
            .prepare_check_invoice_compliance(&invoice, &provisional)
            .is_ok()
    );
    assert!(
        simulation
            .prepare_request_production_csid(&provisional)
            .is_ok()
    );
}

#[test]
fn zatca_invoice_endpoints_use_base_url() {
    let server = MockServer::start();
    let endpoint = server.base_url();
    let body = r#"{
      "validationResults": {
        "infoMessages": [],
        "warningMessages": [],
        "errorMessages": [],
        "status": "PASS"
      },
      "reportingStatus": "REPORTED",
      "clearanceStatus": null,
      "qrSellertStatus": null,
      "qrBuyertStatus": null
    }"#;

    let report_mock = server.mock(|when, then| {
        when.method(POST)
            .path("/invoices/reporting/single")
            .header("accept-language", "ar");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    });

    let clear_mock = server.mock(|when, then| {
        when.method(POST)
            .path("/invoices/clearance/single")
            .header("accept-language", "en");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    });

    let compliance_mock = server.mock(|when, then| {
        when.method(POST)
            .path("/compliance/invoices")
            .header("accept-language", "en");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let simplified = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let standard = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
        let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
        let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

        let report = client
            .report_simplified_invoice(&simplified, &pcsid, Some("ar"))
            .await;
        assert!(report.is_ok());
        let clear = client.clear_standard_invoice(&standard, &pcsid, None).await;
        assert!(clear.is_ok());
        let compliance = client.check_invoice_compliance(&simplified, &ccsid).await;
        assert!(compliance.is_ok());

        report_mock.assert();
        clear_mock.assert();
        compliance_mock.assert();
    });
}

#[test]
fn zatca_csid_endpoints_use_base_url() {
    let server = MockServer::start();
    let endpoint = server.base_url();
    let ccsid_body = r#"{
      "requestID": 42,
      "binarySecurityToken": "token",
      "secret": "secret"
    }"#;
    let pcsid_body = r#"{
      "requestID": 77,
      "binarySecurityToken": "ptoken",
      "secret": "psecret"
    }"#;
    let renew_body = r#"{
      "value": {
        "requestID": 88,
        "dispositionMessage": "NOT_COMPLIANT",
        "binarySecurityToken": "rtoken",
        "secret": "rsecret"
      }
    }"#;

    let csr_mock = server.mock(|when, then| {
        when.method(POST)
            .path("/compliance")
            .header("OTP", "123456");
        then.status(200)
            .header("content-type", "application/json")
            .body(ccsid_body);
    });
    let pcsid_mock = server.mock(|when, then| {
        when.method(POST)
            .path("/production/csids")
            .json_body(serde_json::json!({"compliance_request_id": "42"}));
        then.status(200)
            .header("content-type", "application/json")
            .body(pcsid_body);
    });
    // The renewal's own credentials authenticate the checks and the exchange.
    let renewed_auth = "Basic cnRva2VuOnJzZWNyZXQ=";
    let check_mock = server.mock(|when, then| {
        when.method(POST)
            .path("/compliance/invoices")
            .header("Authorization", renewed_auth);
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"validationResults":{"status":"PASS"}}"#);
    });
    let final_mock = server.mock(|when, then| {
        when.method(POST)
            .path("/production/csids")
            .header("Authorization", renewed_auth)
            .json_body(serde_json::json!({"compliance_request_id": "88"}));
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"requestID": 99, "binarySecurityToken": "ntoken", "secret": "nsecret"}"#);
    });
    let renew_mock = server.mock(|when, then| {
        when.method(PATCH)
            .path("/production/csids")
            .header("accept-language", "ar");
        then.status(428)
            .header("content-type", "application/json")
            .body(renew_body);
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let csr = build_csr();
        let ccsid = client
            .request_compliance_csid(&csr, "123456")
            .await
            .expect("ccsid");
        assert_eq!(ccsid.request_id(), Some("42"));

        let pcsid = client.request_production_csid(&ccsid).await.expect("pcsid");
        assert_eq!(pcsid.request_id(), Some("77"));

        let renewed = client
            .renew_csid(&pcsid, &csr, "123456", Some("ar"))
            .await
            .expect("renew");
        let compliance = ComplianceCsid::new(ccsid.env(), Some("88".into()), "rtoken", "rsecret");
        assert_eq!(
            renewed,
            RenewalOutcome::ComplianceRequired(compliance.clone())
        );

        // The checks and the final exchange take them as they are.
        let simplified = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        client
            .check_invoice_compliance(&simplified, &compliance)
            .await
            .expect("compliance check")
            .ensure_accepted()
            .expect("compliant");
        let production = client
            .request_production_csid(&compliance)
            .await
            .expect("renewed pcsid");
        assert_eq!(production.request_id(), Some("99"));

        csr_mock.assert();
        pcsid_mock.assert();
        renew_mock.assert();
        check_mock.assert();
        final_mock.assert();
    });
}

#[test]
fn report_handles_unauthorized_and_not_acceptable() {
    let server = MockServer::start();
    let endpoint = server.base_url();
    let unauthorized = r#"{"status":401,"error":"Unauthorized","message":"nope"}"#;

    let mut unauthorized_mock = server.mock(|when, then| {
        when.method(POST).path("/invoices/reporting/single");
        then.status(401)
            .header("content-type", "application/json")
            .body(unauthorized);
    });

    let not_acceptable_mock = server.mock(|when, then| {
        when.method(POST).path("/invoices/reporting/single");
        then.status(406).body("nope");
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let creds = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

        let result = client
            .report_simplified_invoice(&invoice, &creds, None)
            .await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 401));

        unauthorized_mock.delete();

        let result = client
            .report_simplified_invoice(&invoice, &creds, None)
            .await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 406));

        not_acceptable_mock.assert();
    });
}

#[test]
fn report_and_clear_handle_server_error_and_unauthorized() {
    let server = MockServer::start();
    let endpoint = server.base_url();

    let report_mock = server.mock(|when, then| {
        when.method(POST).path("/invoices/reporting/single");
        then.status(500)
            .header("content-type", "application/json")
            .body(r#"{"category":"Server","code":"ERR","message":"boom"}"#);
    });

    let clear_mock = server.mock(|when, then| {
        when.method(POST).path("/invoices/clearance/single");
        then.status(401)
            .header("content-type", "application/json")
            .body(r#"{"status":401,"error":"Unauthorized","message":"nope"}"#);
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let simplified = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let standard = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
        let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

        let result = client
            .report_simplified_invoice(&simplified, &pcsid, None)
            .await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 500));

        let result = client.clear_standard_invoice(&standard, &pcsid, None).await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 401));

        report_mock.assert();
        clear_mock.assert();
    });
}

#[test]
fn clear_and_compliance_error_paths() {
    let server = MockServer::start();
    let endpoint = server.base_url();

    let clear_mock = server.mock(|when, then| {
        when.method(POST).path("/invoices/clearance/single");
        then.status(200).body("not json");
    });

    let compliance_mock = server.mock(|when, then| {
        when.method(POST).path("/compliance/invoices");
        then.status(500)
            .header("content-type", "application/json")
            .body(r#"{"category":"Server","code":"ERR","message":"boom"}"#);
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let standard = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
        let simplified = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
        let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

        let result = client.clear_standard_invoice(&standard, &pcsid, None).await;
        assert!(matches!(result, Err(ZatcaError::ResponseDecode { .. })));

        let result = client.check_invoice_compliance(&simplified, &ccsid).await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 500));

        clear_mock.assert();
        compliance_mock.assert();
    });
}

#[test]
fn report_classifies_conflict_as_duplicate() {
    let server = MockServer::start();
    let endpoint = server.base_url();
    let body = r#"{
      "validationResults": {
        "infoMessages": [],
        "warningMessages": [],
        "errorMessages": [],
        "status": "PASS"
      },
      "reportingStatus": "REPORTED",
      "clearanceStatus": null,
      "qrSellertStatus": null,
      "qrBuyertStatus": null
    }"#;

    let report_mock = server.mock(|when, then| {
        when.method(POST).path("/invoices/reporting/single");
        then.status(409)
            .header("content-type", "application/json")
            .body(body);
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

        let result = client
            .report_simplified_invoice(&invoice, &pcsid, None)
            .await;
        let response = result.expect("duplicate is not an error");
        assert_eq!(response.http_status(), Some(409));
        assert_eq!(response.outcome(), InvoiceOutcome::Duplicate);
        response
            .ensure_accepted()
            .expect("duplicate counts as accepted");

        report_mock.assert();
    });
}

#[test]
fn clear_handles_server_error() {
    let server = MockServer::start();
    let endpoint = server.base_url();

    let clear_mock = server.mock(|when, then| {
        when.method(POST).path("/invoices/clearance/single");
        then.status(500)
            .header("content-type", "application/json")
            .body(r#"{"category":"Server","code":"ERR","message":"boom"}"#);
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Standard));
        let pcsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

        let result = client.clear_standard_invoice(&invoice, &pcsid, None).await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 500));

        clear_mock.assert();
    });
}

#[test]
fn compliance_handles_unauthorized() {
    let server = MockServer::start();
    let endpoint = server.base_url();

    let compliance_mock = server.mock(|when, then| {
        when.method(POST).path("/compliance/invoices");
        then.status(401)
            .header("content-type", "application/json")
            .body(r#"{"status":401,"error":"Unauthorized","message":"nope"}"#);
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");

        let result = client.check_invoice_compliance(&invoice, &ccsid).await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 401));

        compliance_mock.assert();
    });
}

#[test]
fn csid_requests_handle_invalid_and_unauthorized() {
    let server = MockServer::start();
    let endpoint = server.base_url();

    let csr_mock = server.mock(|when, then| {
        when.method(POST).path("/compliance");
        then.status(400).body("bad");
    });

    let pcsid_mock = server.mock(|when, then| {
        when.method(POST).path("/production/csids");
        then.status(400).body("bad");
    });

    let renew_mock = server.mock(|when, then| {
        when.method(PATCH).path("/production/csids");
        then.status(401)
            .header("content-type", "application/json")
            .body(r#"{"status":401,"error":"Unauthorized","message":"nope"}"#);
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let csr = build_csr();

        let result = client.request_compliance_csid(&csr, "123456").await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 400));

        let ccsid = CsidCredentials::new(
            Environment::NonProduction,
            Some("10".into()),
            "token",
            "secret",
        );
        let result = client.request_production_csid(&ccsid).await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 400));

        let pcsid = CsidCredentials::new(
            Environment::NonProduction,
            Some("11".into()),
            "token",
            "secret",
        );
        let result = client.renew_csid(&pcsid, &csr, "123456", None).await;
        assert!(matches!(result, Err(ZatcaError::Unauthorized(_))));

        csr_mock.assert();
        pcsid_mock.assert();
        renew_mock.assert();
    });
}

#[test]
fn compliance_and_renew_invalid_response_paths() {
    let server = MockServer::start();
    let endpoint = server.base_url();

    let compliance_mock = server.mock(|when, then| {
        when.method(POST).path("/compliance/invoices");
        then.status(200).body("not json");
    });

    let renew_mock = server.mock(|when, then| {
        when.method(PATCH).path("/production/csids");
        then.status(418).body("nope");
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let invoice = build_signed_invoice(InvoiceType::Tax(InvoiceSubType::Simplified));
        let ccsid = CsidCredentials::new(Environment::NonProduction, None, "token", "secret");
        let pcsid = CsidCredentials::new(
            Environment::NonProduction,
            Some("1".into()),
            "token",
            "secret",
        );
        let csr = build_csr();

        let result = client.check_invoice_compliance(&invoice, &ccsid).await;
        assert!(matches!(result, Err(ZatcaError::ResponseDecode { .. })));

        let result = client.renew_csid(&pcsid, &csr, "123456", None).await;
        assert!(matches!(result, Err(ZatcaError::Response(ref e)) if e.http_status() == 418));

        compliance_mock.assert();
        renew_mock.assert();
    });
}

#[test]
fn csid_requests_handle_invalid_json() {
    let server = MockServer::start();
    let endpoint = server.base_url();

    let csr_mock = server.mock(|when, then| {
        when.method(POST).path("/compliance");
        then.status(200).body("not json");
    });

    let pcsid_mock = server.mock(|when, then| {
        when.method(POST).path("/production/csids");
        then.status(200).body("not json");
    });

    let rt = tokio::runtime::Runtime::new().expect("runtime");
    rt.block_on(async {
        let client = local_client(endpoint);
        let csr = build_csr();

        let result = client.request_compliance_csid(&csr, "123456").await;
        assert!(matches!(result, Err(ZatcaError::ResponseDecode { .. })));

        let ccsid = CsidCredentials::new(
            Environment::NonProduction,
            Some("10".into()),
            "token",
            "secret",
        );
        let result = client.request_production_csid(&ccsid).await;
        assert!(matches!(result, Err(ZatcaError::ResponseDecode { .. })));

        csr_mock.assert();
        pcsid_mock.assert();
    });
}

pub(super) fn build_csr() -> Csr {
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let csr_props = std::fs::read_to_string(&config_path).expect("read csr config");
    let csr_config = csr_props.parse::<CsrProperties>().expect("csr config");
    let key = crate::csr::SigningKey::generate();
    csr_config
        .build(&key, Environment::NonProduction)
        .expect("csr build")
}

pub(super) fn build_signed_invoice(invoice_type: InvoiceType) -> SignedInvoice {
    let seller = Party::<SellerRole>::new(
        "Acme Inc",
        Address::new(
            CountryCode::parse("SAU").expect("country code"),
            "Riyadh",
            "King Fahd",
            "1234",
            "12222",
        )
        .with_additional_number("5678"),
        "301121971500003".parse().unwrap(),
        None,
    );

    let line_item = LineItem::new(
        "Item",
        crate::Decimal::from(1),
        "PCE",
        crate::Decimal::from(100),
        crate::Decimal::from(15),
        VatCategory::Standard,
    )
    .unwrap();

    let mut builder = InvoiceBuilder::new(invoice_type);
    builder = builder
        .id("INV-TEST-1")
        .uuid("uuid-test-1".parse().unwrap())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash("hash".parse().unwrap())
        .invoice_counter(0)
        .seller(seller)
        .payment_means(crate::invoice::PaymentMeans::new("10"))
        .line_item(line_item);
    let invoice = builder.build().expect("build invoice");

    let signer = crate::invoice::sign::InvoiceSigner::from_der(
        include_bytes!("../../tests/fixtures/sdk-parity/credentials/certificate.der"),
        include_bytes!("../../tests/fixtures/sdk-parity/credentials/private-key.der"),
    )
    .unwrap();
    invoice.sign(&signer).expect("sign invoice")
}
