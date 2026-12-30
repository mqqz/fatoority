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
    ComplianceCsid, CsidCredentials, HttpResponse, InvoiceOperation, InvoiceOutcome,
    ProductionCsid, RenewalOutcome, ReportingStatus, ValidationResponse, ZatcaClient, ZatcaError,
};
use fatoora_core::config::{Config, Environment};
use fatoora_core::csr::{CsrProperties, SigningKey};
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
        format!(
            "{:?}",
            request.decode_response(&HttpResponse::new(status, [], body))
        ),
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
        let after = ValidationResponse::decode_response(
            row.operation,
            &HttpResponse::new(row.status, [], row.body.clone()),
        );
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
        let before = facts(ValidationResponse::decode_response(operation, &response));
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
    let response = ValidationResponse::decode_response(
        InvoiceOperation::Clearance,
        &HttpResponse::new(200, [], forged),
    )
    .unwrap();
    assert_eq!(response.http_status(), Some(200));
    assert_eq!(response.outcome(), InvoiceOutcome::Unknown);
    assert_eq!(
        response.reporting_status(),
        Some(&ReportingStatus::Reported)
    );

    let forged = br#"{"env":"Production","requestID":1,"dispositionMessage":"ISSUED","binarySecurityToken":"token","secret":"secret"}"#;
    let credentials = ProductionCsid::decode_response(
        Environment::Simulation,
        &HttpResponse::new(200, [], forged),
    );
    assert_eq!(credentials.unwrap().env(), Environment::Simulation);
    let RenewalOutcome::Renewed(credentials) = RenewalOutcome::decode_response(
        Environment::Simulation,
        &HttpResponse::new(200, [], forged),
    )
    .unwrap() else {
        panic!("expected production credentials");
    };
    assert_eq!(credentials.env(), Environment::Simulation);
}

#[test]
fn an_impossible_status_is_an_error() {
    let body = br#"{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}"#;
    for status in [0, 99, 1000, u16::MAX] {
        let error = ValidationResponse::decode_response(
            InvoiceOperation::Reporting,
            &HttpResponse::new(status, [], body),
        )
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
                let error = ValidationResponse::decode_response(operation, &cut).unwrap_err();
                let too_large =
                    ValidationResponse::decode_response(operation, &stored().too_large(5))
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
            }
        }
    }
}

/// Issue 153: the 409 of a simplified report is a duplicate only with its whole body.
#[test]
fn a_report_409_that_broke_off_asks_for_the_same_request_once_more() {
    let operation = InvoiceOperation::Reporting;
    let cut = HttpResponse::new(409, [], "{").interrupted("lost");
    let error = ValidationResponse::decode_response(operation, &cut).unwrap_err();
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

    let complete = ValidationResponse::decode_response(operation, &HttpResponse::new(409, [], ""));
    assert_eq!(complete.unwrap().outcome(), InvoiceOutcome::Duplicate);
}

/// Everything that an application stores about a response, next to its environment and which
/// credentials it asked for.
struct Answer {
    status: u16,
    body: Vec<u8>,
    is_complete: bool,
    exceeded_limit: Option<usize>,
    wait: Option<u64>,
}

impl Answer {
    fn store(response: &HttpResponse) -> Self {
        Self {
            status: response.status(),
            body: response.body().to_vec(),
            is_complete: response.is_complete(),
            exceeded_limit: response.exceeded_limit(),
            wait: response.retry_after().map(|wait| wait.as_secs()),
        }
    }

    fn load(self) -> HttpResponse {
        let wait = self
            .wait
            .map(|seconds| ("Retry-After".to_owned(), seconds.to_string()));
        let response = HttpResponse::new(self.status, wait, self.body);
        match self.exceeded_limit {
            Some(limit) => response.too_large(limit),
            None if !self.is_complete => response.interrupted("lost"),
            None => response,
        }
    }
}

/// All that a caller can learn from a decoded response, and a short form to compare by eye.
fn learned<T: std::fmt::Debug>(
    result: Result<T, ZatcaError>,
    read: impl Fn(&T) -> (String, Environment),
) -> (String, String) {
    let error = match result {
        Ok(value) => {
            return (
                format!("{value:?} {:?}", read(&value)),
                "credentials".into(),
            );
        }
        Err(error) => error,
    };
    let short = format!(
        "{} {}{}{:?}",
        error.code(),
        if error.is_transient() {
            "transient "
        } else {
            ""
        },
        if error.should_resend_to_confirm() {
            "resend "
        } else {
            ""
        },
        error.retry_after().map(|wait| wait.as_secs()),
    );
    let facts = format!(
        "{short} {:?} {:?} {} {:?} {error} {error:?}",
        error.kind(),
        error.http_status(),
        error.is_unsent(),
        error.outcome(),
    );
    let details = fatoora_core::Error::from(error).details_json();
    (format!("{facts} {details}"), short)
}

/// Reads one answer in every way there is: with the prepared request and without it, and both
/// after the application stored it.
#[test]
fn a_stored_response_with_credentials_decodes_the_same_without_its_request() {
    let env = Environment::Simulation;
    let client = ZatcaClient::new(Config::new(env)).unwrap();
    let csr = include_str!("fixtures/csr-configs/csr-config-example-AR-VAT-Group.properties")
        .parse::<CsrProperties>()
        .unwrap()
        .build(&SigningKey::generate(), env)
        .unwrap();
    let ccsid = ComplianceCsid::new(env, Some("1".into()), "old-token", "old-secret");
    let pcsid = ProductionCsid::new(env, None, "old-token", "old-secret");
    let compliance = client
        .prepare_request_compliance_csid(&csr, "123456")
        .unwrap();
    let production = client.prepare_request_production_csid(&ccsid).unwrap();
    let renewal = client
        .prepare_renew_csid(&pcsid, &csr, "123456", None)
        .unwrap();

    let decode = |response: &HttpResponse| {
        fn of<T>(csid: &CsidCredentials<T>) -> (String, Environment) {
            let values = [csid.binary_security_token(), csid.secret()].join(" ");
            (values, csid.env())
        }
        let of_renewal = |outcome: &RenewalOutcome| match outcome {
            RenewalOutcome::ComplianceRequired(csid) => of(csid),
            RenewalOutcome::Renewed(csid) => of(csid),
        };
        let prepared = [
            learned(compliance.decode_response(response), of),
            learned(production.decode_response(response), of),
            learned(renewal.decode_response(response), of_renewal),
        ];
        let alone = [
            learned(ComplianceCsid::decode_response(env, response), of),
            learned(ProductionCsid::decode_response(env, response), of),
            learned(RenewalOutcome::decode_response(env, response), of_renewal),
        ];
        assert_eq!(prepared, alone, "{response:?}");
        alone
    };

    let body = |disposition: &str| {
        format!(
            r#"{{"requestID":7,"dispositionMessage":"{disposition}","binarySecurityToken":"token","secret":"secret"}}"#
        )
    };
    let (issued, not_compliant) = (&body("ISSUED"), &body("NOT_COMPLIANT"));
    let headers = |headers: &[(&str, &str)]| {
        let owned = |(name, value): &(&str, &str)| (name.to_string(), value.to_string());
        headers.iter().map(owned).collect::<Vec<_>>()
    };
    let seconds = &headers(&[("Retry-After", "120")]);
    let date = &headers(&[
        ("Date", "Mon, 28 Dec 2026 10:00:00 GMT"),
        ("Retry-After", "Mon, 28 Dec 2026 10:01:30 GMT"),
    ]);
    let answer =
        |status, headers: &[_], body: &str| HttpResponse::new(status, headers.to_vec(), body);

    // The columns are first compliance credentials, first production credentials and a renewal.
    // The first and the last need an OTP, so those requests cannot be sent again.
    const OK: &str = "credentials";
    let rows = [
        (answer(200, &[], issued), [OK, OK, OK]),
        (
            answer(200, seconds, not_compliant),
            [
                OK,
                "api_response_decode resend None",
                "api_renewal_response None",
            ],
        ),
        (
            answer(200, seconds, "{broken"),
            [
                "api_response_decode None",
                "api_response_decode resend None",
                "api_renewal_response None",
            ],
        ),
        (
            HttpResponse::new(200, [], b"\xff"),
            [
                "api_response_encoding None",
                "api_response_encoding resend None",
                "api_response_encoding None",
            ],
        ),
        (
            answer(428, seconds, not_compliant),
            ["api_response Some(120)", "api_response Some(120)", OK],
        ),
        (
            answer(428, &[], issued),
            [
                "api_response None",
                "api_response None",
                "api_renewal_response None",
            ],
        ),
        (answer(400, &[], "bad"), ["api_response None"; 3]),
        (answer(401, seconds, "{}"), ["api_unauthorized None"; 3]),
        (answer(403, &[], "no"), ["api_response None"; 3]),
        (
            answer(429, seconds, "slow down"),
            [
                "api_response Some(120)",
                "api_response transient resend Some(120)",
                "api_response Some(120)",
            ],
        ),
        (
            answer(429, date, ""),
            [
                "api_response Some(90)",
                "api_response transient resend Some(90)",
                "api_response Some(90)",
            ],
        ),
        (
            answer(503, date, r#"{"code":"down"}"#),
            [
                "api_server Some(90)",
                "api_server transient Some(90)",
                "api_server Some(90)",
            ],
        ),
        (answer(0, seconds, issued), ["invalid_response None"; 3]),
    ];
    for (response, expected) in rows {
        let before = decode(&response);
        assert_eq!(
            before.each_ref().map(|(_, short)| short),
            expected.each_ref(),
            "{response:?}"
        );
        assert_eq!(
            decode(&Answer::store(&response).load()),
            before,
            "{response:?}"
        );
    }

    // The part that arrived looks like a whole answer, and is never taken for one.
    let lost = "api_credentials_response_lost None";
    for (status, cut, too_large) in [
        (
            200,
            [lost, "api_response_read transient resend None", lost],
            [lost, "api_response_too_large resend None", lost],
        ),
        (
            428,
            ["api_response Some(120)", "api_response Some(120)", lost],
            ["api_response Some(120)", "api_response Some(120)", lost],
        ),
        (
            400,
            ["api_response Some(120)"; 3],
            ["api_response Some(120)"; 3],
        ),
        (
            401,
            ["api_unauthorized None"; 3],
            ["api_unauthorized None"; 3],
        ),
        (
            403,
            ["api_response Some(120)"; 3],
            ["api_response Some(120)"; 3],
        ),
        (
            429,
            [
                "api_response Some(120)",
                "api_response transient resend Some(120)",
                "api_response Some(120)",
            ],
            [
                "api_response Some(120)",
                "api_response transient resend Some(120)",
                "api_response Some(120)",
            ],
        ),
        (
            503,
            [
                "api_server Some(120)",
                "api_server transient Some(120)",
                "api_server Some(120)",
            ],
            [
                "api_server Some(120)",
                "api_server transient Some(120)",
                "api_server Some(120)",
            ],
        ),
    ] {
        for body in [issued, not_compliant] {
            let response = answer(status, seconds, body);
            for (response, expected) in [
                (response.clone().interrupted("lost"), cut),
                (response.too_large(16), too_large),
            ] {
                let before = decode(&response);
                assert_eq!(
                    before.each_ref().map(|(_, short)| short),
                    expected.each_ref(),
                    "{response:?}"
                );
                assert_eq!(
                    decode(&Answer::store(&response).load()),
                    before,
                    "{response:?}"
                );
            }
        }
    }
}

/// Code for 0.8 decodes with the request, from the status and the body.
#[test]
#[allow(deprecated)]
fn a_prepared_request_still_decodes_a_status_and_a_body() {
    let env = Environment::NonProduction;
    let client = ZatcaClient::new(Config::new(env)).unwrap();
    let csr = include_str!("fixtures/csr-configs/csr-config-example-EN.properties")
        .parse::<CsrProperties>()
        .unwrap()
        .build(&SigningKey::generate(), env)
        .unwrap();
    let ccsid = ComplianceCsid::new(env, Some("1".into()), "token", "secret");
    let pcsid = ProductionCsid::new(env, None, "token", "secret");
    let invoice = common::dummy_finalized_invoice()
        .sign(&common::fixture_signer())
        .unwrap();
    let invoice = client
        .prepare_report_simplified_invoice(&invoice, &pcsid, None)
        .unwrap();
    let compliance = client.prepare_request_compliance_csid(&csr, "1").unwrap();
    let production = client.prepare_request_production_csid(&ccsid).unwrap();
    let renewal = client.prepare_renew_csid(&pcsid, &csr, "1", None).unwrap();
    let issued = br#"{"requestID":7,"dispositionMessage":"ISSUED","binarySecurityToken":"token","secret":"new"}"#;
    assert_eq!(
        invoice.decode(409, b"").unwrap().outcome(),
        InvoiceOutcome::Duplicate
    );
    assert_eq!(compliance.decode(200, issued).unwrap().secret(), "new");
    assert_eq!(production.decode(200, issued).unwrap().secret(), "new");
    let renewed = renewal.decode(200, issued).unwrap();
    assert!(matches!(renewed, RenewalOutcome::Renewed(csid) if csid.secret() == "new"));
    let error = production.decode(429, b"later").unwrap_err();
    assert_eq!(
        (error.http_status(), error.retry_after()),
        (Some(429), None)
    );
}
