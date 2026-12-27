//! The submission JSON: one body for every request, and restoring it after a restart.
mod common;

use base64ct::{Base64, Encoding};
use fatoora_core::ErrorKind;
use fatoora_core::api::{
    ClearanceMode, ClientStateProblem, Compliance, CsidCredentials, InvoiceOutcome, Production,
    ZatcaClient, ZatcaError,
};
use fatoora_core::config::Environment;
use fatoora_core::csr::{CsrProperties, SigningKey};
use fatoora_core::invoice::xml::parse::{ParseError, parse_signed_invoice_xml};
use fatoora_core::invoice::{SignedInvoice, SubmissionJsonProblem};
use httpmock::{Method::POST, MockServer};
use serde_json::{Value, json};
use std::collections::HashSet;

const ENV: Environment = Environment::NonProduction;
/// Written by the released command line tools; see the README next to them.
const FROM_0_5: [&str; 2] = [
    include_str!("fixtures/submissions/simplified-invoice-0.5.0.json"),
    include_str!("fixtures/submissions/standard-credit-0.5.0.json"),
];
const FROM_0_8: [&str; 2] = [
    include_str!("fixtures/submissions/simplified-invoice-0.8.0.json"),
    include_str!("fixtures/submissions/standard-credit-0.8.0.json"),
];

fn signed_invoices() -> impl Iterator<Item = (&'static str, SignedInvoice)> {
    let signer = common::fixture_signer();
    common::parity_invoices()
        .into_iter()
        .map(move |(kind, invoice)| (kind, invoice.sign(&signer).unwrap()))
}

fn value(json: &str) -> Value {
    serde_json::from_str(json).unwrap()
}

fn local_client(endpoint: &str) -> ZatcaClient {
    ZatcaClient::builder(ENV)
        .endpoint(endpoint)
        .build()
        .unwrap()
}

fn credentials<T>(secret: &str) -> CsidCredentials<T> {
    CsidCredentials::new(ENV, None, "token", secret)
}

#[test]
fn every_invoice_type_has_its_own_identifiers_and_exact_xml_in_the_json() {
    for (kind, signed) in signed_invoices() {
        let json = signed.to_submission_json();
        assert_eq!(
            value(&json),
            json!({
                "invoiceHash": signed.compute_invoice_hash().unwrap(),
                "uuid": signed.data().uuid(),
                "invoice": Base64::encode_string(signed.xml().as_bytes()),
            }),
            "{kind}"
        );

        let restored = SignedInvoice::from_submission_json(&json).unwrap();
        assert_eq!(restored.xml(), signed.xml(), "{kind}");
        assert_eq!(restored.uuid(), signed.uuid(), "{kind}");
        assert_eq!(restored.invoice_hash(), signed.invoice_hash(), "{kind}");
        assert_eq!(restored.to_submission_json(), json, "{kind}");

        let imported = parse_signed_invoice_xml(signed.xml()).unwrap();
        assert_eq!(imported.to_submission_json(), json, "{kind}");
    }
}

#[test]
fn every_request_sends_the_submission_json() {
    let client = local_client("http://127.0.0.1:9");
    let production = credentials::<Production>("secret");
    let compliance = credentials::<Compliance>("secret");
    for (kind, signed) in signed_invoices() {
        let request = if signed.data().invoice_type().is_simplified() {
            client.prepare_report_simplified_invoice(
                &signed,
                &production,
                ClearanceMode::Disabled,
                None,
            )
        } else {
            client.prepare_clear_standard_invoice(
                &signed,
                &production,
                ClearanceMode::Enabled,
                None,
            )
        };
        let check = client.prepare_check_invoice_compliance(&signed, &compliance);
        for request in [request.unwrap(), check.unwrap()] {
            let body = request.request().body();
            assert_eq!(body, signed.to_submission_json().as_bytes(), "{kind}");
        }
    }
}

#[test]
fn new_credentials_need_no_new_invoice() {
    let client = local_client("http://127.0.0.1:9");
    let stored = common::dummy_finalized_invoice()
        .sign(&common::fixture_signer())
        .unwrap()
        .to_submission_json();
    let restored = SignedInvoice::from_submission_json(&stored).unwrap();
    let [old, new] = ["old-secret", "new-secret"].map(|secret| {
        let request = client
            .prepare_report_simplified_invoice(
                &restored,
                &credentials(secret),
                ClearanceMode::Disabled,
                None,
            )
            .unwrap();
        request.request().clone()
    });
    assert_ne!(old.headers(), new.headers());
    assert_eq!(old.body(), new.body());
    assert_eq!(new.body(), stored.as_bytes());
}

#[test]
fn a_new_process_submits_the_stored_document() {
    let signed = common::dummy_finalized_invoice()
        .sign(&common::fixture_signer())
        .unwrap();
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("signed.xml"), signed.xml()).unwrap();
    std::fs::write(
        folder.path().join("submission.json"),
        signed.to_submission_json(),
    )
    .unwrap();
    for file in ["signed.xml", "submission.json"] {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/invoices/reporting/single")
                .json_body(json!({
                    "invoiceHash": signed.invoice_hash(),
                    "uuid": signed.uuid(),
                    "invoice": Base64::encode_string(signed.xml().as_bytes()),
                }));
            then.status(200).json_body(
                json!({"validationResults": {"status": "PASS"}, "reportingStatus": "REPORTED"}),
            );
        });
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "submission_worker", "--ignored"])
            .env("FATOORA_CONTRACT_ENDPOINT", server.base_url())
            .env("FATOORA_CONTRACT_FILE", folder.path().join(file))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{file}: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        mock.assert();
    }
}

#[test]
#[ignore = "invoked by a_new_process_submits_the_stored_document with a local endpoint"]
fn submission_worker() {
    let endpoint = std::env::var("FATOORA_CONTRACT_ENDPOINT").expect("parent supplies endpoint");
    let file = std::env::var("FATOORA_CONTRACT_FILE").expect("parent supplies file");
    let stored = std::fs::read_to_string(&file).unwrap();
    // No signing key here: only the stored document and the credentials of today.
    let invoice = if file.ends_with(".xml") {
        parse_signed_invoice_xml(&stored)
    } else {
        SignedInvoice::from_submission_json(&stored)
    }
    .unwrap();
    let response = tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(local_client(&endpoint).report_simplified_invoice(
            &invoice,
            &credentials("secret"),
            ClearanceMode::Disabled,
            None,
        ))
        .unwrap();
    assert_eq!(response.outcome(), InvoiceOutcome::Accepted);
}

#[test]
fn submissions_of_earlier_releases_still_read_the_same() {
    for json in FROM_0_5.into_iter().chain(FROM_0_8) {
        let stored = value(json);
        let xml = Base64::decode_vec(stored["invoice"].as_str().unwrap()).unwrap();
        let restored = SignedInvoice::from_submission_json(json).unwrap();
        assert_eq!(restored.xml().as_bytes(), xml);
        assert_eq!(restored.uuid().as_str(), stored["uuid"]);
        assert_eq!(restored.invoice_hash().as_str(), stored["invoiceHash"]);
        assert_eq!(value(&restored.to_submission_json()), stored);
    }
}

#[test]
fn other_json_spellings_of_the_same_values_are_read() {
    let stored = value(FROM_0_8[0]);
    let [invoice, hash, uuid] = ["invoice", "invoiceHash", "uuid"].map(|name| stored[name].clone());
    let respelled =
        format!(" {{ \"uuid\":{uuid},\n\"invoiceHash\":{hash},\"invoice\":{invoice}}} ")
            .replace('/', "\\/");
    let restored = SignedInvoice::from_submission_json(&respelled).unwrap();
    assert_eq!(value(&restored.to_submission_json()), stored);
}

#[test]
fn json_that_is_not_an_unchanged_submission_is_rejected_without_showing_it() {
    use SubmissionJsonProblem::{
        InvalidInvoiceEncoding, InvoiceHashMismatch, Malformed, UuidMismatch,
    };
    let stored = value(FROM_0_8[0]);
    let other = value(FROM_0_8[1]);
    let with = |field: &str, new: Value| {
        let mut changed = stored.clone();
        changed[field] = new;
        changed.to_string()
    };
    let without = |field: &str| {
        let mut changed = stored.clone();
        changed.as_object_mut().unwrap().remove(field);
        changed.to_string()
    };
    let text = stored.to_string();
    let [invoice, hash, uuid] = ["invoice", "invoiceHash", "uuid"].map(|name| &stored[name]);
    let mut cases = vec![
        (String::new(), Malformed),
        ("[]".into(), Malformed),
        // The right values without their names, in every order.
        (json!([invoice, hash, uuid]).to_string(), Malformed),
        (json!([hash, uuid, invoice]).to_string(), Malformed),
        (json!([uuid, hash, invoice]).to_string(), Malformed),
        (text[..text.len() - 1].to_owned(), Malformed),
        (format!("{text}{text}"), Malformed),
        (text.replacen('{', "{\"uuid\":\"twice\",", 1), Malformed),
        (with("uuid", Value::Null), Malformed),
        (with("secret", "SECRET-CONTENT".into()), Malformed),
        (
            with("invoice", "SECRET CONTENT".into()),
            InvalidInvoiceEncoding,
        ),
        // Base64 of bytes that are not UTF-8.
        (with("invoice", "/w==".into()), InvalidInvoiceEncoding),
        (with("uuid", other["uuid"].clone()), UuidMismatch),
        (
            with("invoiceHash", other["invoiceHash"].clone()),
            InvoiceHashMismatch,
        ),
        (with("invoiceHash", "".into()), InvoiceHashMismatch),
        (with("invoice", other["invoice"].clone()), UuidMismatch),
    ];
    cases.extend(["invoice", "invoiceHash", "uuid"].map(|field| (without(field), Malformed)));
    let mut reasons = HashSet::new();
    for (json, expected) in cases {
        reasons.insert(expected);
        let error = SignedInvoice::from_submission_json(&json).unwrap_err();
        assert!(
            matches!(error, ParseError::SubmissionJson(problem) if problem == expected),
            "{expected:?}: {error:?}"
        );
        let source = std::error::Error::source(&error)
            .and_then(|source| source.downcast_ref::<SubmissionJsonProblem>());
        assert_eq!(source, Some(&expected));
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        for rendered in [error.to_string(), format!("{error:?}")] {
            assert!(!rendered.contains("SECRET"), "{rendered}");
        }
        let reason = match expected {
            Malformed => "malformed",
            InvalidInvoiceEncoding => "invalid_invoice_encoding",
            UuidMismatch => "uuid_mismatch",
            InvoiceHashMismatch => "invoice_hash_mismatch",
            _ => unreachable!(),
        };
        assert_eq!(
            value(&fatoora_core::Error::from(error).details_json()),
            json!({"type": "submission_json", "reason": reason})
        );
    }
    assert_eq!(reasons.len(), 4);
}

#[test]
fn a_changed_document_inside_the_json_is_rejected() {
    let stored = value(FROM_0_8[0]);
    let restored = SignedInvoice::from_submission_json(FROM_0_8[0]).unwrap();
    let signed = restored.xml();
    let uuid = restored.uuid().as_str();
    let new_uuid = "11111111-1111-4111-8111-111111111111";
    let id = restored.data().id().to_owned();
    for (from, to) in [
        (uuid, new_uuid),
        (id.as_str(), "INV-CHANGED"),
        ("<ds:SignatureValue>", "<ds:SignatureValue>AAAA"),
    ] {
        let changed = signed.replace(from, to);
        assert_ne!(changed, signed, "{from}");
        // The outer values agree with the changed document, but the signature does not.
        let json = json!({
            "invoiceHash": stored["invoiceHash"],
            "uuid": if from == uuid { new_uuid } else { uuid },
            "invoice": Base64::encode_string(changed.as_bytes()),
        });
        let error = SignedInvoice::from_submission_json(&json.to_string()).unwrap_err();
        assert!(
            !matches!(error, ParseError::SubmissionJson(_)),
            "{from}: {error:?}"
        );
    }
}

/// The documentation says that these changes are not noticed. Both ways of reading keep and
/// submit the document as it was given.
#[test]
fn changes_that_the_hash_leaves_out_are_read_and_kept() {
    let stored = value(FROM_0_8[0]);
    let restored = SignedInvoice::from_submission_json(FROM_0_8[0]).unwrap();
    let signed = restored.xml();
    for (change, changed) in [
        ("line endings", signed.replace('\n', "\r\n")),
        ("final newline", format!("{signed}\n\n")),
        ("comment", format!("{signed}<!-- stored -->")),
        (
            "signature reference",
            signed.replace(
                "urn:oasis:names:specification:ubl:signature:Invoice</cbc:ID>",
                "urn:changed</cbc:ID>",
            ),
        ),
    ] {
        assert_ne!(changed, signed, "{change}");
        let json = json!({
            "invoiceHash": stored["invoiceHash"],
            "uuid": stored["uuid"],
            "invoice": Base64::encode_string(changed.as_bytes()),
        });
        for invoice in [
            SignedInvoice::from_submission_json(&json.to_string()).unwrap(),
            parse_signed_invoice_xml(&changed).unwrap(),
        ] {
            assert_eq!(invoice.xml(), changed, "{change}");
            assert_eq!(value(&invoice.to_submission_json()), json, "{change}");
        }
    }
}

#[test]
fn debug_output_leaves_the_invoice_out() {
    let signed = SignedInvoice::from_submission_json(FROM_0_8[0]).unwrap();
    let rendered = format!("{signed:?} {signed:#?}");
    assert!(rendered.contains(signed.uuid().as_str()));
    assert!(rendered.contains(signed.invoice_hash().as_str()));
    for private in [
        signed.data().seller().name(),
        signed.data().id(),
        signed.qr_code(),
        "<Invoice",
    ] {
        assert!(!rendered.contains(private), "{private}: {rendered}");
    }
    let request = local_client("http://127.0.0.1:9")
        .prepare_report_simplified_invoice(
            &signed,
            &credentials("secret"),
            ClearanceMode::Disabled,
            None,
        )
        .unwrap();
    let rendered = format!("{request:?}");
    assert!(!rendered.contains("invoiceHash"), "{rendered}");
}

#[test]
fn a_language_is_understood_or_refused() {
    let client = local_client("http://127.0.0.1:9");
    let credentials = credentials("secret");
    let properties = include_str!("fixtures/csr-configs/csr-config-example-EN.properties");
    let properties: CsrProperties = properties.parse().unwrap();
    let csr = properties
        .build(&SigningKey::generate(), Environment::NonProduction)
        .unwrap();
    let mode = ClearanceMode::Disabled;
    let simplified = SignedInvoice::from_submission_json(FROM_0_8[0]).unwrap();
    let standard = signed_invoices()
        .find(|(_, invoice)| !invoice.data().invoice_type().is_simplified())
        .unwrap()
        .1;
    let prepare = |language| {
        [
            client
                .prepare_report_simplified_invoice(&simplified, &credentials, mode, language)
                .map(|request| request.request().clone()),
            client
                .prepare_clear_standard_invoice(&standard, &credentials, mode, language)
                .map(|request| request.request().clone()),
            client
                .prepare_report_standard_invoice(&standard, &credentials, language)
                .map(|request| request.request().clone()),
            client
                .prepare_renew_csid(&credentials, &csr, "123456", language)
                .map(|request| request.request().clone()),
        ]
    };
    for (language, sent) in [
        (None, "en"),
        (Some("en"), "en"),
        (Some("EN"), "en"),
        (Some("en-US"), "en"),
        (Some("ar"), "ar"),
        (Some("AR"), "ar"),
        (Some("Ar-SA"), "ar"),
    ] {
        for request in prepare(language) {
            let request = request.unwrap();
            let headers: Vec<_> = request
                .headers()
                .iter()
                .filter(|(name, _)| name.eq_ignore_ascii_case("accept-language"))
                .map(|(_, value)| value.as_str())
                .collect();
            assert_eq!(headers, [sent], "{language:?}");
        }
    }
    // Another language, a list, and text that is no language at all.
    for language in [
        "fr",
        "",
        " ar",
        "arabic",
        "ara",
        "ar_SA",
        "ar-",
        "ar,en",
        "ar-SA,en;q=0.5",
        "ar\r\n",
    ] {
        for request in prepare(Some(language)) {
            let error = request.unwrap_err();
            assert!(error.is_unsent(), "{language:?}");
            assert!(
                matches!(
                    error,
                    ZatcaError::ClientState(ClientStateProblem::UnsupportedLanguage)
                ),
                "{language:?}: {error}"
            );
        }
    }
}
