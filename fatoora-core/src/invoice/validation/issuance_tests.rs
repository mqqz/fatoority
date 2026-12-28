//! Cases that need a synthetic certificate or an incomplete report.
use super::*;
use crate::certificate::tests::certificate_with_san;
use crate::invoice::sign::InvoiceSigner;
use crate::invoice::validation::ZatcaStageStatus;
use crate::invoice::{FinalizedInvoice, SignedInvoice};

const STANDARD: &str =
    include_str!("../../../tests/fixtures/sdk-parity/cases/standard-invoice/input.xml");
const SIMPLIFIED: &str =
    include_str!("../../../tests/fixtures/sdk-parity/cases/simplified-invoice/sdk-signed.xml");

/// The device's first invoice, signed with a synthetic certificate.
fn signed(xml: &str, san: &str) -> SignedInvoice {
    let (certificate, key) = certificate_with_san(san);
    let signer = InvoiceSigner::new(certificate, key).unwrap();
    let counter = FinalizedInvoice::from_xml(xml)
        .unwrap()
        .data()
        .invoice_counter();
    let first = xml.replacen(
        &format!("<cbc:UUID>{counter}</cbc:UUID>"),
        "<cbc:UUID>1</cbc:UUID>",
        1,
    );
    let first = FinalizedInvoice::from_xml(&first).unwrap();
    first.sign(&signer).unwrap()
}

fn validate_now(
    invoice: &SignedInvoice,
) -> Result<LocallyValidatedInvoice, IssuanceValidationError> {
    let now = chrono::Utc::now().fixed_offset();
    Validator::new().validate_for_issuance(invoice, &ChainPosition::first(), now)
}

fn certificate_codes<'a>(
    findings: impl Iterator<Item = &'a ZatcaFinding>,
) -> Vec<(&'a str, Severity)> {
    findings
        .filter(|finding| finding.finding.layer == ValidationLayer::Certificate)
        .map(|finding| (finding.finding.code.as_str(), finding.finding.severity))
        .collect()
}

#[test]
fn the_certificate_must_permit_the_type_of_the_invoice() {
    for (xml, types, permitted) in [
        (STANDARD, "1000", true),
        (STANDARD, "0100", false),
        (SIMPLIFIED, "0100", true),
        (SIMPLIFIED, "1000", false),
        (SIMPLIFIED, "0000", false),
    ] {
        let san = format!("UID=399999999900003,title={types}");
        let result = validate_now(&signed(xml, &san));
        if permitted {
            let validated = result.unwrap();
            assert_eq!(validated.report().outcome(), IssuanceOutcome::Passed);
            assert!(certificate_codes(validated.warnings()).is_empty());
        } else {
            let error = result.unwrap_err();
            assert_eq!(
                certificate_codes(error.findings()),
                [("CERTIFICATE_INVOICE_TYPE_MISMATCH", Severity::Error)]
            );
            // Only the report of the run says so: the profile has no such rule.
            assert_eq!(error.report().outcome(), IssuanceOutcome::Rejected);
            assert!(error.report().profile_report().is_valid());
        }
    }
}

#[test]
fn missing_certificate_metadata_is_a_warning_and_not_a_mismatch() {
    let vat = ("CERTIFICATE_VAT_UNKNOWN", Severity::Warning);
    let types = ("CERTIFICATE_INVOICE_TYPES_UNKNOWN", Severity::Warning);
    for (san, expected) in [
        ("", &[vat, types][..]),
        ("title=1100", &[vat]),
        ("UID=399999999900003", &[types]),
        // Ambiguous or malformed metadata is not a mismatch either.
        ("UID=399999999900003+UID=1,title=11", &[vat, types]),
    ] {
        let validated = validate_now(&signed(SIMPLIFIED, san)).unwrap();
        assert_eq!(certificate_codes(validated.warnings()), expected, "{san}");
        let additional = validated.report().additional_findings();
        assert_eq!(certificate_codes(additional.iter()), expected, "{san}");
    }
    // Next to a real mismatch, the warning stays a warning.
    let error = validate_now(&signed(SIMPLIFIED, "UID=310122393500003")).unwrap_err();
    assert_eq!(
        certificate_codes(error.findings()),
        [("CERTIFICATE_VAT_MISMATCH", Severity::Error), types]
    );
    assert_eq!(
        error.to_string(),
        "local validation found errors: CERTIFICATE_VAT_MISMATCH"
    );
}

#[test]
fn an_incomplete_report_without_errors_is_not_enough() {
    let invoice = SignedInvoice::from_xml(SIMPLIFIED).unwrap();
    let options = ZatcaValidationOptions {
        evaluated_at: Some("2026-09-23T12:00:00+03:00".parse().unwrap()),
        previous_invoice_hash: None,
    };
    let report = Validator::new()
        .validate_zatca(invoice.xml(), &options)
        .unwrap();
    assert!(!report.has_errors());
    assert_eq!(report.stages[5].status, ZatcaStageStatus::ContextRequired);
    let error = conclude(&invoice, report, Vec::new()).unwrap_err();
    assert_eq!(error.to_string(), "local validation is incomplete");
    assert_eq!(error.kind(), crate::ErrorKind::Validation);
    assert_eq!(error.report().outcome(), IssuanceOutcome::Incomplete);
    let stored = serde_json::to_value(error.report()).unwrap();
    assert_eq!(stored["outcome"], "incomplete");
    assert_eq!(stored["profile_report"]["is_complete"], false);
}

#[test]
fn an_interrupted_validation_keeps_its_error_and_partial_report() {
    // Reading a signed invoice already refuses what usually stops a validation, so this error
    // comes from text that never was one.
    let options = ZatcaValidationOptions {
        evaluated_at: Some("2026-09-23T12:00:00+03:00".parse().unwrap()),
        previous_invoice_hash: None,
    };
    let interrupted = || {
        Validator::new()
            .validate_zatca("<Invoice", &options)
            .unwrap_err()
    };
    let error = IssuanceValidationError::from(interrupted());
    let source = interrupted();
    assert_eq!(error.to_string(), source.to_string());
    assert_eq!(error.kind(), source.kind());
    assert_eq!(error.report().outcome(), IssuanceOutcome::Incomplete);
    assert_eq!(error.report().profile_report(), source.report.as_ref());
    assert!(!error.report().profile_report().is_complete());
    assert_eq!(error.findings().count(), 0);
    assert_eq!(
        std::error::Error::source(&error).unwrap().to_string(),
        source.to_string()
    );
    // The bindings get the details of the ordinary validation.
    assert_eq!(
        crate::Error::from(error).details_json(),
        crate::Error::from(source).details_json()
    );
}

/// A rejected run, with the wrong counter and previous hash.
fn rejected() -> Box<IssuanceReport> {
    let invoice = signed(SIMPLIFIED, "UID=399999999900003,title=0100");
    let now = chrono::Utc::now().fixed_offset();
    let position = ChainPosition::after_invoice(&invoice).unwrap();
    match Validator::new().validate_for_issuance(&invoice, &position, now) {
        Err(IssuanceValidationError::Invalid(report)) => report,
        other => panic!("{other:?}"),
    }
}

#[test]
fn debug_output_of_a_stopped_check_says_where_it_stopped() {
    let mut report = rejected();
    let mut finding = report.additional_findings[0].clone();
    for location in [
        ValidationLocation::XPath("/Invoice[1]".into()),
        ValidationLocation::Xml {
            line: 3,
            column: Some(4),
        },
        ValidationLocation::Xml {
            line: 5,
            column: None,
        },
        ValidationLocation::XPath("/made[1]/*[local-name()='up".into()),
    ] {
        finding.finding.location = Some(location);
        report.profile_report.stages[0]
            .findings
            .push(finding.clone());
    }
    let error = IssuanceValidationError::from(ZatcaValidationError {
        kind: crate::invoice::validation::ZatcaFailureKind::RuleEvaluation,
        stage: Some(crate::invoice::validation::ZatcaStage::Ksa),
        assertion_site: Some("ksa:017:BR-KSA-80".into()),
        location: Some(ValidationLocation::XPath(
            "/*[local-name()='Invoice' and namespace-uri()='urn:made-up'][1]".into(),
        )),
        message: "stopped at a customer's name".into(),
        report: Box::new(report.profile_report.clone()),
    });
    let text = format!("{error:?}");
    assert!(
        text.starts_with(
            "Execution { kind: RuleEvaluation, stage: Some(Ksa), \
             assertion_site: Some(\"ksa:017:BR-KSA-80\"), location: Some(/Invoice[1]), \
             outcome: Incomplete, findings: [\
             ICV_MISMATCH (error) at /Invoice[1], ICV_MISMATCH (error) at line 3, column 4, \
             ICV_MISMATCH (error) at line 5, ICV_MISMATCH (error) at /made[1]/up, "
        ),
        "{text}"
    );
    assert!(text.ends_with("PIH_MISMATCH (error)], .. }"), "{text}");
    assert!(!text.contains("customer"), "{text}");
    // The findings before the stop are no verdict.
    assert_eq!(error.report().outcome(), IssuanceOutcome::Incomplete);
    assert!(error.report().additional_findings().is_empty());
}

#[test]
fn the_message_names_a_repeated_error_once() {
    // One rule can fail in several places, for example on two lines.
    let mut report = rejected();
    let counter = report.additional_findings[0].clone();
    report.additional_findings.push(counter);
    let error = IssuanceValidationError::Invalid(report);
    let errors: Vec<_> = error
        .findings()
        .filter(is_error)
        .map(|f| f.code())
        .collect();
    assert_eq!(errors, ["PIH_MISMATCH", "ICV_MISMATCH", "ICV_MISMATCH"]);
    assert_eq!(
        error.to_string(),
        "local validation found errors: PIH_MISMATCH, ICV_MISMATCH"
    );
}
