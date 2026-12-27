//! Strict local validation of a signed invoice before it is issued.
mod common;

use base64ct::{Base64, Encoding};
use chrono::{DateTime, FixedOffset};
use fatoora_core::invoice::validation::{
    IssuanceValidationError, LocallyValidatedInvoice, Severity, ValidationLayer,
    ValidationLocation, Validator, ZatcaFailureKind, ZatcaFinding, ZatcaStage, ZatcaStageStatus,
    ZatcaValidationError, ZatcaValidationOptions,
};
use fatoora_core::invoice::{
    Buyer, ChainPosition, Delivery, InvoiceBuilder, InvoiceFlags, InvoiceHash, InvoiceSubType,
    InvoiceType, OriginalInvoiceRef, Party, PaymentMeans, SellerRole, SignedInvoice,
};
use fatoora_core::{Error, ErrorKind};
use serde_json::Value;

const HASH: &str = "2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=";
/// The VAT number in the certificate of the ZATCA SDK, which signs every invoice here.
const CERTIFICATE_VAT: &str = "399999999900003";
const OTHER_VAT: &str = "310122393500003";
/// The certificate is valid from 2024-01-11T09:19:30Z to 2029-01-09T09:19:30Z.
const NOW: &str = "2026-09-23T12:00:00+03:00";

fn at(time: &str) -> DateTime<FixedOffset> {
    time.parse().unwrap()
}

fn position() -> ChainPosition {
    ChainPosition::after(41, InvoiceHash::parse(HASH).unwrap()).unwrap()
}

/// A complete invoice at [`position`], between the given VAT numbers.
fn builder(kind: InvoiceType, seller_vat: &str, buyer_vat: Option<&str>) -> InvoiceBuilder {
    let source = common::complex_standard_invoice();
    let (seller, buyer) = (source.data().seller(), source.data().buyer().unwrap());
    let is_note = matches!(kind, InvoiceType::CreditNote(_) | InvoiceType::DebitNote(_));
    let lines = common::dummy_finalized_invoice()
        .data()
        .line_items()
        .to_vec();
    let builder = InvoiceBuilder::new(kind)
        .chain_position(position())
        .id("ISSUE-1")
        .uuid(source.data().uuid().clone())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .seller(Party::<SellerRole>::new(
            seller.name(),
            seller.address().unwrap().clone(),
            seller_vat.parse().unwrap(),
            seller.other_id().cloned(),
        ))
        .buyer(Buyer::new(
            buyer.name(),
            buyer.address().unwrap().clone(),
            buyer_vat.map(|vat| vat.parse().unwrap()),
            buyer.other_id().cloned(),
        ))
        .payment_means(PaymentMeans::new("10"))
        .vat_category(source.data().vat_category())
        .delivery(Delivery::default().with_actual_date("2024-01-01".parse().unwrap()))
        .line_items(lines);
    if is_note {
        return builder
            .billing_reference(OriginalInvoiceRef::new("ORIGINAL-1"))
            .payment_instruction("Correction");
    }
    builder
}

fn sign(builder: InvoiceBuilder) -> SignedInvoice {
    let invoice = builder.build().unwrap();
    invoice.sign(&common::fixture_signer()).unwrap()
}

fn signed(kind: InvoiceType) -> SignedInvoice {
    sign(builder(kind, CERTIFICATE_VAT, Some(OTHER_VAT)))
}

fn simplified() -> SignedInvoice {
    signed(InvoiceType::Tax(InvoiceSubType::Simplified))
}

fn standard() -> SignedInvoice {
    signed(InvoiceType::Tax(InvoiceSubType::Standard))
}

fn validate(invoice: &SignedInvoice) -> Result<LocallyValidatedInvoice, IssuanceValidationError> {
    Validator::new().validate_for_issuance(invoice, &position(), at(NOW))
}

fn errors<'a>(findings: impl Iterator<Item = &'a ZatcaFinding>) -> Vec<&'a str> {
    findings
        .filter(|finding| finding.finding.severity == Severity::Error)
        .map(|finding| finding.finding.code.as_str())
        .collect()
}

/// Change the unsigned content of a signed invoice and sign it again.
fn resign(invoice: &SignedInvoice, from: &str, to: &str) -> SignedInvoice {
    let changed = invoice.xml().replacen(from, to, 1);
    assert_ne!(changed, invoice.xml(), "{from}");
    let xml = common::fixture_signer().sign_xml(&changed).unwrap();
    SignedInvoice::from_xml(&xml).unwrap()
}

#[test]
fn every_kind_of_document_passes_with_its_evidence_and_exact_xml() {
    use InvoiceSubType::{Simplified, Standard};
    for kind in [
        InvoiceType::Tax(Standard),
        InvoiceType::Tax(Simplified),
        InvoiceType::CreditNote(Standard),
        InvoiceType::CreditNote(Simplified),
        InvoiceType::DebitNote(Standard),
        InvoiceType::DebitNote(Simplified),
        InvoiceType::Prepayment(Standard),
    ] {
        let invoice = signed(kind);
        let validated = validate(&invoice).unwrap_or_else(|error| panic!("{kind:?}: {error}"));
        assert_eq!(validated.invoice(), &invoice);
        assert_eq!(
            validated.invoice().xml().as_bytes(),
            invoice.xml().as_bytes()
        );

        let report = validated.report();
        assert!(report.is_complete() && report.is_valid());
        assert_eq!(report.evaluated_at, at(NOW));
        assert_eq!(report.profile, "zatca-sdk-238-R3.4.8");
        // The report is the one of the ordinary validation, unchanged.
        let options = ZatcaValidationOptions {
            evaluated_at: Some(at(NOW)),
            previous_invoice_hash: Some(position().previous_invoice_hash().clone()),
        };
        let ordinary = Validator::new()
            .validate_zatca(invoice.xml(), &options)
            .unwrap();
        assert_eq!(report, &ordinary);

        // An imported invoice, with its own bytes, gives the same result.
        let imported = SignedInvoice::from_xml(invoice.xml()).unwrap();
        assert_eq!(validate(&imported).unwrap().report(), &ordinary);
        assert_eq!(validated.into_invoice(), invoice);
    }
}

#[test]
fn warnings_do_not_stop_an_invoice_and_stay_readable() {
    // The signed sample of the SDK, as a device's first invoice.
    let sample = include_str!("fixtures/sdk-parity/cases/simplified-invoice/sdk-signed.xml");
    let invoice = resign(
        &SignedInvoice::from_xml(sample).unwrap(),
        "<cbc:UUID>0</cbc:UUID>",
        "<cbc:UUID>1</cbc:UUID>",
    );
    let validated = Validator::new()
        .validate_for_issuance(&invoice, &ChainPosition::first(), at(NOW))
        .unwrap();
    let warnings: Vec<_> = validated.warnings().collect();
    assert!(!warnings.is_empty());
    assert!(
        warnings
            .iter()
            .all(|warning| warning.finding.severity == Severity::Warning)
    );
    let of_report = validated.report().validation_report().issues;
    assert!(warnings.iter().map(|w| &w.finding).eq(&of_report));
}

#[test]
fn the_counter_and_the_previous_hash_must_be_those_of_the_position() {
    let invoice = simplified();
    let other_hash = InvoiceHash::parse("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=").unwrap();
    for (position, expected) in [
        (
            ChainPosition::after(42, position().previous_invoice_hash().clone()).unwrap(),
            &["ICV_MISMATCH"][..],
        ),
        (
            ChainPosition::after(41, other_hash.clone()).unwrap(),
            &["PIH_MISMATCH"],
        ),
        (
            ChainPosition::after(42, other_hash).unwrap(),
            &["PIH_MISMATCH", "ICV_MISMATCH"],
        ),
        (ChainPosition::first(), &["PIH_MISMATCH", "ICV_MISMATCH"]),
    ] {
        let error = Validator::new()
            .validate_for_issuance(&invoice, &position, at(NOW))
            .unwrap_err();
        assert_eq!(errors(error.findings()), expected);
        assert_eq!(error.kind(), ErrorKind::Validation);
        assert_eq!(
            error.to_string(),
            format!("local validation found errors: {}", expected.join(", "))
        );
        // The profile has no opinion about the counter.
        assert_eq!(
            error.report().is_valid(),
            !expected.contains(&"PIH_MISMATCH")
        );
        assert!(error.report().is_complete());
    }
}

#[test]
fn an_additional_error_is_reported_apart_from_the_profile() {
    let position = ChainPosition::after(7, InvoiceHash::parse(HASH).unwrap()).unwrap();
    let error = Validator::new()
        .validate_for_issuance(&simplified(), &position, at(NOW))
        .unwrap_err();
    let IssuanceValidationError::Invalid {
        report,
        additional_findings,
    } = &error
    else {
        panic!("{error:?}");
    };
    assert!(report.is_valid());
    let [counter] = additional_findings.as_slice() else {
        panic!("{additional_findings:?}");
    };
    assert_eq!(counter.finding.layer, ValidationLayer::InvoiceCounter);
    assert_eq!(
        counter.finding.message,
        "Invoice counter is 42, but the chain position is 8"
    );

    // The bindings read the same findings from the details.
    let error = Error::from(error);
    assert_eq!(error.kind(), ErrorKind::Validation);
    let details: Value = serde_json::from_str(&error.details_json()).unwrap();
    assert_eq!(details["type"], "issuance_validation");
    assert_eq!(details["report"]["is_valid"], true);
    let finding = details["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["severity"] == "error")
        .unwrap();
    assert_eq!(finding["code"], "ICV_MISMATCH");
    assert_eq!(finding["layer"], "invoice_counter");
    assert_eq!(finding["location"]["field"], "invoice_counter");
}

#[test]
fn business_rule_errors_are_an_error_with_the_full_report() {
    let invoice = resign(
        &standard(),
        "<cbc:InvoiceTypeCode name=\"0100000\">",
        "<cbc:InvoiceTypeCode name=\"0100101\">",
    );
    let error = validate(&invoice).unwrap_err();
    // An export invoice cannot be self-billed.
    assert!(errors(error.findings()).contains(&"BR-KSA-07"), "{error}");
    assert!(error.report().is_complete() && !error.report().is_valid());
}

#[test]
fn the_certificate_must_have_the_vat_number_of_the_issuer() {
    let standard = InvoiceType::Tax(InvoiceSubType::Standard);
    let check = |seller, buyer, flags| {
        let invoice = sign(builder(standard, seller, buyer).flags(flags));
        match validate(&invoice) {
            Ok(_) => Vec::new(),
            Err(error) => errors(error.findings())
                .into_iter()
                .map(str::to_owned)
                .collect(),
        }
    };
    let none = InvoiceFlags::empty();
    let self_billed = InvoiceFlags::SELF_BILLED;
    let mismatch = ["CERTIFICATE_VAT_MISMATCH"];
    assert!(check(CERTIFICATE_VAT, Some(OTHER_VAT), none).is_empty());
    assert_eq!(check(OTHER_VAT, Some(CERTIFICATE_VAT), none), mismatch);
    // A third party issues with a certificate of the seller.
    let third_party = InvoiceFlags::THIRD_PARTY;
    assert!(check(CERTIFICATE_VAT, Some(OTHER_VAT), third_party).is_empty());
    // The buyer issues a self-billed invoice.
    assert!(check(OTHER_VAT, Some(CERTIFICATE_VAT), self_billed).is_empty());
    assert_eq!(
        check(CERTIFICATE_VAT, Some(OTHER_VAT), self_billed),
        mismatch
    );
    assert!(
        check(CERTIFICATE_VAT, None, self_billed).contains(&"CERTIFICATE_VAT_MISMATCH".to_owned())
    );
}

#[test]
fn the_certificate_must_be_valid_at_the_evaluation_time() {
    let invoice = simplified();
    let check = |time| Validator::new().validate_for_issuance(&invoice, &position(), at(time));
    for time in ["2024-01-11T09:19:30Z", "2029-01-09T12:19:30+03:00"] {
        assert_eq!(check(time).unwrap().report().evaluated_at, at(time));
    }
    for (time, code, message) in [
        (
            "2024-01-11T09:19:29Z",
            "CERTIFICATE_NOT_YET_VALID",
            "The signing certificate is not valid before 2024-01-11T09:19:30+00:00",
        ),
        (
            "2029-01-09T09:19:31Z",
            "CERTIFICATE_EXPIRED",
            "The signing certificate expired at 2029-01-09T09:19:30+00:00",
        ),
    ] {
        let error = check(time).unwrap_err();
        assert_eq!(errors(error.findings()), [code]);
        let last = error.findings().last().unwrap();
        assert_eq!(last.finding.message, message);
        assert_eq!(last.finding.layer, ValidationLayer::Certificate);
    }
}

#[test]
fn the_same_arguments_give_the_same_result() {
    let invoice = standard();
    assert_eq!(validate(&invoice).unwrap(), validate(&invoice).unwrap());
}

#[test]
fn a_schema_error_leaves_the_later_stages_open() {
    let invoice = resign(
        &simplified(),
        "<cbc:DocumentCurrencyCode>",
        "<cbc:DocumentCurrencyCode unknown=\"1\">",
    );
    let error = validate(&invoice).unwrap_err();
    assert_eq!(errors(error.findings()), ["XSD_INVALID"]);
    assert!(!error.report().is_complete());
    assert_eq!(error.report().stages[1].status, ZatcaStageStatus::NotRun);
    assert_eq!(error.kind(), ErrorKind::Validation);
}

/// `?` in `main` prints `Debug`, which had the whole report: thousands of characters.
#[test]
fn debug_output_of_the_error_has_the_findings_and_no_content() {
    let error = Validator::new()
        .validate_for_issuance(&simplified(), &ChainPosition::first(), at(NOW))
        .unwrap_err();
    assert_eq!(
        format!("{error:?}"),
        "Invalid { findings: [BR-KSA-98 (warning) at /Invoice[1], PIH_MISMATCH (error), \
         ICV_MISMATCH (error) at invoice_counter], .. }"
    );
    let count = error.findings().count();
    let error = fatoora_core::Error::from(error);
    assert!(format!("{error:?}").starts_with("IssuanceValidation(Invalid {"));
    assert_eq!(codes_in(&format!("{error:#?}")), count);

    // The schema validator quotes the document, so its text stays out.
    let invoice = resign(
        &simplified(),
        "<cbc:DocumentCurrencyCode>",
        "<cbc:DocumentCurrencyCode customer=\"1\">",
    );
    let error = validate(&invoice).unwrap_err();
    let finding = error.findings().next().unwrap();
    assert!(finding.message().contains("customer"), "{finding:?}");
    let text = format!("{error:?}");
    assert!(text.contains("XSD_INVALID (error)"), "{text}");
    assert!(!text.contains("customer") && text.len() < 200, "{text}");
}

fn codes_in(text: &str) -> usize {
    text.lines()
        .filter(|line| line.contains("(error)") || line.contains("(warning)"))
        .count()
}

#[test]
fn debug_output_of_a_stopped_check_says_where_it_stopped() {
    let mut error = Validator::new()
        .validate_for_issuance(&simplified(), &ChainPosition::first(), at(NOW))
        .unwrap_err();
    let IssuanceValidationError::Invalid {
        report,
        additional_findings,
    } = &mut error
    else {
        unreachable!()
    };
    let mut finding = additional_findings[0].clone();
    let mut at = |location| {
        finding.finding.location = Some(location);
        report.stages[0].findings.push(finding.clone());
    };
    at(ValidationLocation::XPath("/Invoice[1]".into()));
    at(ValidationLocation::Xml {
        line: 3,
        column: Some(4),
    });
    at(ValidationLocation::Xml {
        line: 5,
        column: None,
    });
    at(ValidationLocation::XPath(
        "/made[1]/*[local-name()='up".into(),
    ));
    let error = IssuanceValidationError::from(ZatcaValidationError {
        kind: ZatcaFailureKind::RuleEvaluation,
        stage: Some(ZatcaStage::Ksa),
        assertion_site: Some("ksa:017:BR-KSA-80".into()),
        location: Some(ValidationLocation::XPath(
            "/*[local-name()='Invoice' and namespace-uri()='urn:made-up'][1]".into(),
        )),
        message: "stopped at a customer's name".into(),
        report: report.clone(),
    });
    assert_eq!(
        format!("{error:?}"),
        "Execution { kind: RuleEvaluation, stage: Some(Ksa), \
         assertion_site: Some(\"ksa:017:BR-KSA-80\"), location: Some(/Invoice[1]), findings: [\
         ICV_MISMATCH (error) at /Invoice[1], ICV_MISMATCH (error) at line 3, column 4, \
         ICV_MISMATCH (error) at line 5, ICV_MISMATCH (error) at /made[1]/up, \
         BR-KSA-98 (warning) at /Invoice[1], PIH_MISMATCH (error)], .. }"
    );
}

#[test]
fn a_finding_gives_its_parts() {
    let error = Validator::new()
        .validate_for_issuance(&simplified(), &ChainPosition::first(), at(NOW))
        .unwrap_err();
    let counter = error.findings().last().unwrap();
    assert_eq!(counter.code(), "ICV_MISMATCH");
    assert_eq!(counter.severity(), Severity::Error);
    assert_eq!(counter.layer(), ValidationLayer::InvoiceCounter);
    assert_eq!(counter.message(), counter.finding.message);
    assert_eq!(
        counter.location(),
        Some(&ValidationLocation::Field("invoice_counter".into()))
    );
    assert_eq!(counter.assertion_site(), None);
    let mut rule = counter.clone();
    rule.assertion_site = Some("M42".into());
    assert_eq!(rule.assertion_site(), Some("M42"));
}

#[test]
fn a_changed_document_does_not_even_become_a_signed_invoice() {
    // So the digest, the signature and the QR code hold for each invoice that can be validated.
    for invoice in [simplified(), standard()] {
        let hash = invoice.invoice_hash().as_str();
        assert_eq!(invoice.compute_invoice_hash().unwrap().as_str(), hash);
        for (from, to) in [
            ("ISSUE-1", "ISSUE-2"),
            (hash, HASH),
            (
                invoice.signature(),
                &simplified().signature().replace('M', "N"),
            ),
            (
                invoice.qr_code(),
                &invoice.qr_code().replacen("AQ", "Ag", 1),
            ),
        ] {
            let changed = invoice.xml().replacen(from, to, 1);
            assert_ne!(changed, invoice.xml());
            assert!(SignedInvoice::from_xml(&changed).is_err(), "{from}");
        }
    }
}

#[test]
fn a_simplified_qr_code_must_also_pass_the_stricter_profile() {
    // The digest does not cover the QR code, and an import compares its amounts as numbers.
    // The profile also wants the same text.
    let invoice = simplified();
    let (_, payable) = invoice
        .xml()
        .split_once("PayableAmount currencyID=\"SAR\">")
        .unwrap();
    let (payable, _) = payable.split_once('<').unwrap();
    let mut qr = Base64::decode_vec(invoice.qr_code()).unwrap();
    let tag = [&[4, payable.len() as u8], payable.as_bytes()].concat();
    let start = qr.windows(tag.len()).position(|w| w == tag).unwrap();
    qr[start + 1] += 1;
    qr.insert(start + 2, b'0');
    let xml = invoice
        .xml()
        .replace(invoice.qr_code(), &Base64::encode_string(&qr));
    let imported = SignedInvoice::from_xml(&xml).unwrap();
    assert_ne!(imported.qr_code(), invoice.qr_code());
    let error = validate(&imported).unwrap_err();
    assert_eq!(errors(error.findings()), ["QR_VALUE"]);
}

#[test]
fn the_message_names_a_repeated_error_once() {
    // One rule can fail in several places, for example on two lines.
    let mut error = Validator::new()
        .validate_for_issuance(&simplified(), &ChainPosition::first(), at(NOW))
        .unwrap_err();
    let IssuanceValidationError::Invalid {
        additional_findings,
        ..
    } = &mut error
    else {
        unreachable!()
    };
    additional_findings.push(additional_findings[0].clone());
    assert_eq!(
        errors(error.findings()),
        ["PIH_MISMATCH", "ICV_MISMATCH", "ICV_MISMATCH"]
    );
    assert_eq!(
        error.to_string(),
        "local validation found errors: PIH_MISMATCH, ICV_MISMATCH"
    );
}

#[test]
fn debug_output_leaves_the_invoice_out() {
    let invoice = simplified();
    let validated = validate(&invoice).unwrap();
    let text = format!("{validated:?}");
    assert!(
        text.contains(invoice.uuid().as_str()) && text.contains(invoice.invoice_hash().as_str()),
        "{text}"
    );
    assert!(
        text.contains("evaluated_at") && text.contains("warnings"),
        "{text}"
    );
    assert!(
        !text.contains("ISSUE-1") && !text.contains("<cbc:"),
        "{text}"
    );
}

/// Between midnight and 03:00 in Riyadh, the UTC date is still the day before.
#[test]
fn an_invoice_issued_after_midnight_in_riyadh_is_not_in_the_future() {
    let kind = InvoiceType::Tax(InvoiceSubType::Simplified);
    let invoice = sign(
        builder(kind, CERTIFICATE_VAT, Some(OTHER_VAT))
            .issue_datetime("2026-03-01T00:30:00".parse().unwrap()),
    );
    let check = |time| Validator::new().validate_for_issuance(&invoice, &position(), at(time));
    for now in ["2026-02-28T21:30:00Z", "2026-03-01T00:30:00+03:00"] {
        assert!(check(now).is_ok(), "{now}");
    }
    let error = check("2026-02-28T20:59:59Z").unwrap_err();
    assert!(
        error
            .findings()
            .any(|finding| finding.code() == "BR-KSA-04")
    );
}

/// The sandbox accepts an invoice with 500 lines. Validation stopped after 315.
#[test]
fn an_invoice_can_have_many_standard_rated_lines() {
    let kind = InvoiceType::Tax(InvoiceSubType::Simplified);
    let line = common::dummy_finalized_invoice().data().line_items()[0].clone();
    let invoice =
        sign(builder(kind, CERTIFICATE_VAT, Some(OTHER_VAT)).line_items(vec![line; 1000]));
    assert!(validate(&invoice).is_ok());
}
