use super::*;
const SEED: &str =
    "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";
fn options() -> ZatcaValidationOptions {
    ZatcaValidationOptions {
        evaluated_at: Some("2026-09-23T12:00:00+03:00".parse().unwrap()),
        previous_invoice_hash: Some(SEED.parse().unwrap()),
    }
}
const STANDARD: &str =
    include_str!("../../../tests/fixtures/sdk-parity/cases/standard-invoice/input.xml");
const SIMPLIFIED: &str =
    include_str!("../../../tests/fixtures/sdk-parity/cases/simplified-invoice/sdk-signed.xml");
#[test]
fn complete_pipeline_returns_warnings_sources_sites_and_explicit_applicability() {
    for (xml, signature) in [
        (STANDARD, ZatcaStageStatus::NotApplicable),
        (SIMPLIFIED, ZatcaStageStatus::Completed),
    ] {
        let report = Validator::new().validate_zatca(xml, &options()).unwrap();
        assert!(report.is_valid(), "{report:#?}");
        assert_eq!(report.stages[1].evaluated_assertions.len(), 105);
        assert_eq!(report.stages[2].evaluated_assertions.len(), 152);
        assert_eq!(report.stages[3].status, signature);
        assert!(
            report.stages[2]
                .findings
                .iter()
                .any(|f| f.finding.severity == Severity::Warning)
        );
        assert!(
            report.stages[2]
                .findings
                .iter()
                .all(|f| f.assertion_site.is_some()
                    && matches!(f.finding.location, Some(ValidationLocation::XPath(_))))
        );
        assert_eq!(report.evaluated_at, options().evaluated_at.unwrap());
        assert!(
            report
                .validation_report()
                .layers_checked
                .contains(&ValidationLayer::BusinessRules)
        );
        let json = serde_json::to_string(&report).unwrap();
        assert_eq!(
            serde_json::from_str::<ZatcaValidationReport>(&json).unwrap(),
            report
        );
    }
}
#[test]
fn schema_rejection_stops_dependent_stages_but_legacy_contract_is_unchanged() {
    let report = Validator::new()
        .validate_zatca("<wrong/>", &options())
        .unwrap();
    assert!(report.has_errors());
    assert!(!report.is_complete());
    assert!(!report.is_valid());
    assert_eq!(report.stages[0].status, ZatcaStageStatus::Completed);
    assert!(
        report.stages[1..]
            .iter()
            .all(|s| s.status == ZatcaStageStatus::NotRun)
    );
    let legacy = Validator::new().validate_xml_report(STANDARD).unwrap();
    assert_eq!(legacy.layers_checked, vec![ValidationLayer::Xsd]);
    assert!(!legacy.has_errors());
}
#[test]
fn missing_chain_context_is_explicit_and_wrong_context_rejects() {
    let mut opts = options();
    opts.previous_invoice_hash = None;
    let report = Validator::new().validate_zatca(STANDARD, &opts).unwrap();
    assert!(!report.is_complete());
    assert!(!report.is_valid());
    assert!(!report.has_errors());
    assert_eq!(report.stages[5].status, ZatcaStageStatus::ContextRequired);
    opts.previous_invoice_hash = Some(
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="
            .parse()
            .unwrap(),
    );
    let report = Validator::new().validate_zatca(STANDARD, &opts).unwrap();
    assert!(report.is_complete());
    assert!(report.has_errors());
    assert!(!report.is_valid());
}
#[test]
fn malformed_unsupported_and_over_limit_xml_never_look_like_success() {
    for (xml, kind) in [
        ("<Invoice", ZatcaFailureKind::InvalidXml),
        (
            "<!DOCTYPE Invoice [<!ENTITY x SYSTEM 'file:///etc/passwd'>]><Invoice>&x;</Invoice>",
            ZatcaFailureKind::UnsupportedXml,
        ),
    ] {
        let error = Validator::new()
            .validate_zatca(xml, &options())
            .unwrap_err();
        assert_eq!(error.kind, kind);
        assert!(!error.report.is_valid());
        assert!(
            error
                .report
                .stages
                .iter()
                .all(|s| s.status == ZatcaStageStatus::NotRun)
        );
    }
    let xml = "x".repeat(8 * 1024 * 1024 + 1);
    let error = Validator::new()
        .validate_zatca(&xml, &options())
        .unwrap_err();
    assert_eq!(error.kind, ZatcaFailureKind::CapacityExceeded);
}
#[test]
fn execution_failures_keep_completed_sources_and_original_locations() {
    // The schema permits a base quantity of zero, and a KSA rule divides by it.
    let xml = STANDARD.replacen(
        "150</cbc:PriceAmount>",
        "150</cbc:PriceAmount><cbc:BaseQuantity>0</cbc:BaseQuantity>",
        1,
    );
    assert_ne!(xml, STANDARD);
    let error = Validator::new()
        .validate_zatca(&xml, &options())
        .unwrap_err();
    assert_eq!(error.kind, ZatcaFailureKind::RuleEvaluation);
    assert_eq!(error.stage, Some(ZatcaStage::Ksa));
    assert_eq!(
        error.assertion_site.as_deref(),
        Some("ksa:142:BR-KSA-EN16931-11")
    );
    assert!(matches!(error.location, Some(ValidationLocation::XPath(_))));
    assert_eq!(error.report.stages[1].status, ZatcaStageStatus::Completed);
    assert_eq!(
        error.report.stages[2].status,
        ZatcaStageStatus::EvaluationFailed
    );
    assert!(
        error.report.stages[3..]
            .iter()
            .all(|s| s.status == ZatcaStageStatus::NotRun)
    );
    assert!(
        !error
            .report
            .validation_report()
            .layers_checked
            .contains(&ValidationLayer::BusinessRules)
    );
}
#[test]
fn currency_with_a_character_of_a_regular_expression_is_a_finding() {
    let validate = |xml: &str| Validator::new().validate_zatca(xml, &options()).unwrap();
    let errors = |xml: &str| -> Vec<_> {
        let report = validate(xml);
        assert!(report.is_complete());
        report
            .stages
            .iter()
            .flat_map(|s| &s.findings)
            .filter(|f| f.finding.severity == Severity::Error)
            .filter_map(|f| f.assertion_site.clone())
            .collect()
    };
    let amount = |code: &str| {
        STANDARD.replacen(
            "<cbc:LineExtensionAmount currencyID=\"SAR\">300.00",
            &format!("<cbc:LineExtensionAmount currencyID=\"{code}\">300.00"),
            1,
        )
    };
    let exchange = |source: &str, target: &str| {
        STANDARD.replacen(
            "<cac:TaxTotal>",
            &format!(
                "<cac:TaxExchangeRate><cbc:SourceCurrencyCode>{source}</cbc:SourceCurrencyCode>\
                 <cbc:TargetCurrencyCode>{target}</cbc:TargetCurrencyCode>\
                 <cbc:CalculationRate>1</cbc:CalculationRate></cac:TaxExchangeRate><cac:TaxTotal>"
            ),
            1,
        )
    };
    assert!(validate(&amount("SAR")).is_valid());
    assert!(validate(&exchange("SAR", "SAR")).is_valid());
    assert!(validate(&exchange("S", "S")).is_valid());
    // The first two match SAR as regular expressions; the last is not a valid one.
    for code in ["USD|SAR", "S.R", "["] {
        assert_eq!(
            errors(&amount(code)),
            ["cen:099:BR-CL-03", "ksa:112:BR-KSA-CL-02"]
        );
        // These rules run on both currencies of the invoice and on the exchange rate.
        assert_eq!(errors(&exchange(code, "SAR")), ["ksa:150:BR-KSA-88"; 3]);
        assert_eq!(errors(&exchange("SAR", code)), ["ksa:151:BR-KSA-89"; 3]);
    }
}
#[test]
fn invalid_context_is_reported_before_validation() {
    let mut opts = options();
    opts.previous_invoice_hash = Some("bad".parse().unwrap());
    let error = Validator::new()
        .validate_zatca(STANDARD, &opts)
        .unwrap_err();
    assert_eq!(error.kind, ZatcaFailureKind::InvalidContext);
    assert!(
        error
            .report
            .stages
            .iter()
            .all(|s| s.status == ZatcaStageStatus::NotRun)
    );
}

#[test]
fn schema_valid_business_rejection_returns_complete_report() {
    let xml = STANDARD.replace(
        "<cbc:UUID>b2a43c49-3aab-4e3b-9d67-0da45a5e33cc</cbc:UUID>",
        "",
    );
    assert_ne!(xml, STANDARD);
    let report = Validator::new().validate_zatca(&xml, &options()).unwrap();
    assert!(report.is_complete());
    assert!(report.has_errors());
    assert!(!report.is_valid());
    assert!(report.stages[0].findings.is_empty());
    assert!(
        report.stages[2]
            .findings
            .iter()
            .any(|f| f.finding.code == "BR-KSA-03" && f.finding.severity == Severity::Error)
    );
}

/// An invoice issued in Riyadh between midnight and 03:00 is not dated in the future.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn any_clock_reads_dates_in_riyadh_time() {
    let mut xml = STANDARD.to_owned();
    let start = xml.find("<cbc:IssueDate>").unwrap() + "<cbc:IssueDate>".len();
    xml.replace_range(start..start + 10, "2026-03-01");
    let check = |evaluated_at: &str| {
        let options = ZatcaValidationOptions {
            evaluated_at: Some(evaluated_at.parse().unwrap()),
            ..options()
        };
        Validator::new().validate_zatca(&xml, &options).unwrap()
    };
    let riyadh = check("2026-03-01T00:30:00+03:00");
    assert_eq!(riyadh.evaluated_at.to_string(), "2026-03-01T00:30:00+03:00");
    for same_time in ["2026-02-28T21:30:00Z", "2026-02-28T16:30:00-05:00"] {
        assert_eq!(check(same_time), riyadh);
    }
    let future = |report: &ZatcaValidationReport| {
        let mut findings = report.stages[2].findings.iter();
        findings.any(|finding| finding.code() == "BR-KSA-04")
    };
    assert!(!future(&riyadh));
    assert!(future(&check("2026-02-28T20:59:59Z")));
}
