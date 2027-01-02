mod support;
use fatoora_ffi::common::ffi::BindingError;
use fatoora_ffi::invoice::ffi::AdjustmentKind;
use fatoora_ffi::invoice::ffi::InvoiceSubType;
use fatoora_ffi::invoice::ffi::InvoiceTypeKind;
use fatoora_ffi::invoice::ffi::VatCategory;
use fatoora_ffi::invoice::ffi::{
    Address, ChainPosition, FinalizedInvoice, InvoiceBuilder, SignedInvoice,
};
use support::{optional_written, written};

fn ok<T>(result: Result<T, Box<BindingError>>) -> T {
    result.unwrap_or_else(|e| {
        panic!(
            "binding error {}: {}",
            e.code(),
            written(|out| e.message(out))
        )
    })
}

#[test]
fn exact_decimals_and_consumption() {
    let mut b = builder();
    ok(b.add_line_item(
        b"Item",
        b"3",
        b"PCE",
        b"0.3333",
        b"15",
        VatCategory::Standard,
    ));
    let invoice = ok(b.build());
    let xml = written(|out| ok(invoice.xml(out)));
    assert!(xml.contains(">0.3333</cbc:PriceAmount>"));
    assert!(xml.contains(">1.15</cbc:TaxInclusiveAmount>"));
    let parsed = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    assert_eq!(
        written(|out| ok(ok(parsed.totals()).tax_inclusive(out))),
        "1.15"
    );
    let line = ok(ok(parsed.data()).line_item(0));
    assert_eq!(written(|out| ok(line.unit_price(out))), "0.3333");
    assert_eq!(written(|out| ok(line.quantity(out))), "3");
    assert_eq!(b.build().err().unwrap().code(), 1);
    assert!(b.set_id(b"reuse").is_err());
}

#[test]
fn chain_position_flows_into_and_checks_invoices() {
    const SIGNED: &[u8] = include_bytes!(
        "../../fatoora-core/tests/fixtures/sdk-parity/cases/standard-invoice/sdk-signed.xml"
    );
    let line = |b: &mut InvoiceBuilder| {
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
    };
    let details = |result: Result<(), Box<BindingError>>| {
        let error = result.err().unwrap();
        assert_eq!(error.code(), 2);
        written(|out| error.details_json(out))
    };
    let mut signed = ok(SignedInvoice::from_xml(SIGNED));
    let first = ChainPosition::first();
    assert_eq!(first.invoice_counter(), 1);
    let initial = written(|out| ok(first.previous_invoice_hash(out)));
    let hash = written(|out| ok(signed.invoice_hash(out)));

    let next = ok(ChainPosition::after_invoice(&signed));
    let stored = ok(ChainPosition::after(7, hash.as_bytes()));
    for position in [&next, &stored] {
        assert_eq!(position.invoice_counter(), 8);
        assert_eq!(written(|out| ok(position.previous_invoice_hash(out))), hash);
    }
    // The sample carries counter 7 and the initial hash.
    let mismatch = details(signed.ensure_chain_position(&first));
    assert!(mismatch.contains("invoice_counter") && !mismatch.contains("previous_invoice_hash"));

    let mut b = builder(); // Counter 1 and the previous hash "hash".
    line(&mut b);
    ok(b.set_chain_position(&next));
    let conflict = details(b.build().map(drop));
    assert!(conflict.contains("invoice_counter") && conflict.contains("previous_invoice_hash"));
    let mut b = builder();
    line(&mut b);
    ok(b.set_invoice_counter(8));
    ok(b.set_previous_invoice_hash(hash.as_bytes()));
    ok(b.set_chain_position(&next));
    let invoice = ok(b.build());
    ok(invoice.ensure_chain_position(&next));
    details(invoice.ensure_chain_position(&first));

    for (counter, value) in [(0, &hash), (u64::MAX, &hash), (1, &initial)] {
        details(ChainPosition::after(counter, value.as_bytes()).map(drop));
    }
    for value in [b"\xff".as_slice(), b"a\0b"] {
        assert_eq!(ChainPosition::after(1, value).err().unwrap().code(), 1);
    }
    let blank = ChainPosition::after(1, b" ").err().unwrap();
    assert!(written(|out| blank.details_json(out)).contains("empty"));

    written(|out| ok(signed.into_xml(out)));
    assert_eq!(
        ChainPosition::after_invoice(&signed).err().unwrap().code(),
        1
    );
    assert_eq!(signed.ensure_chain_position(&next).err().unwrap().code(), 1);
}

#[test]
fn validation_for_issuance_gives_evidence_or_every_finding() {
    use fatoora_ffi::validation::ffi::{IssuanceOutcome, Severity, ValidationLayer};
    const FIRST: &[u8] =
        include_bytes!("../../fatoora-core/tests/fixtures/issuance/first-invoice.xml");
    let mut signed = ok(SignedInvoice::from_xml(FIRST));
    let first = ChainPosition::first();
    let time = Some(b"2026-09-23T12:00:00+03:00".as_slice());

    let validated = ok(signed.validate_for_issuance(&first, time));
    assert_eq!(
        written(|out| ok(validated.invoice().xml(out))).as_bytes(),
        FIRST
    );
    let report = validated.report();
    assert_eq!(report.outcome(), IssuanceOutcome::Passed);
    let profile = report.profile_report();
    assert!(profile.is_valid());
    assert_eq!(
        written(|out| ok(profile.evaluated_at(out))),
        "2026-09-23T12:00:00+03:00"
    );
    let stored: serde_json::Value =
        serde_json::from_str(&written(|out| ok(report.to_json(out)))).unwrap();
    assert_eq!(stored["outcome"], "passed");
    assert_eq!(
        stored["profile_report"],
        serde_json::from_str::<serde_json::Value>(&written(|out| ok(profile.to_json(out))))
            .unwrap()
    );
    assert!(validated.warnings_len() > 0);
    for index in 0..validated.warnings_len() {
        assert_eq!(ok(validated.warning(index)).severity(), Severity::Warning);
    }
    let missing = validated.warning(validated.warnings_len());
    assert_eq!(missing.err().unwrap().code(), 1);
    // The certificate of the sample is valid until 2029, so the clock is good enough here.
    let now = ok(signed.validate_for_issuance(&first, None));
    assert_eq!(now.report().outcome(), IssuanceOutcome::Passed);

    let next = ok(ChainPosition::after_invoice(&signed));
    let error = signed.validate_for_issuance(&next, time).err().unwrap();
    assert_eq!(error.code(), 2);
    let details: serde_json::Value =
        serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
    assert_eq!(details["type"], "issuance_validation");
    let errors: Vec<_> = details["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["severity"] == "error")
        .map(|finding| (&finding["layer"], &finding["code"]))
        .collect();
    assert_eq!(
        serde_json::json!(errors),
        serde_json::json!([
            ["previous_invoice_hash", "PIH_MISMATCH"],
            ["invoice_counter", "ICV_MISMATCH"]
        ])
    );
    assert_eq!(details["report"]["outcome"], "rejected");
    assert_eq!(details["report"]["profile_report"]["is_complete"], true);
    // The same findings and report as typed values.
    let codes: Vec<_> = (0..error.issuance_findings_len())
        .map(|index| error.issuance_finding(index).unwrap())
        .map(|finding| written(|out| ok(finding.code(out))))
        .collect();
    let listed = details["findings"].as_array().unwrap();
    assert!(
        codes
            .iter()
            .eq(listed.iter().map(|finding| &finding["code"]))
    );
    assert!(error.issuance_finding(codes.len()).is_none());
    let report = error.issuance_report().unwrap();
    assert_eq!(report.outcome(), IssuanceOutcome::Rejected);
    assert!(!report.profile_report().is_valid());
    // The counter is no rule of the profile, so only the report of the run has it.
    assert_eq!(report.additional_findings_len(), 1);
    let counter = ok(report.additional_finding(0));
    assert_eq!(written(|out| ok(counter.code(out))), "ICV_MISMATCH");
    assert_eq!(report.additional_finding(1).err().unwrap().code(), 1);
    assert_eq!(IssuanceOutcome::Incomplete as i32, 0);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&written(|out| ok(report.to_json(out)))).unwrap(),
        details["report"]
    );
    assert_eq!(ValidationLayer::InvoiceCounter as i32, 7);

    for time in ["2026-09-23", "2026-09-23T12:00:00", "now", "a\0b"] {
        let error = signed.validate_for_issuance(&first, Some(time.as_bytes()));
        let error = error.err().unwrap();
        assert_eq!(error.code(), 1, "{time}");
        assert!(error.issuance_report().is_none() && error.issuance_finding(0).is_none());
        assert_eq!(error.issuance_findings_len(), 0);
    }
    written(|out| ok(signed.into_xml(out)));
    let consumed = signed.validate_for_issuance(&first, time);
    assert_eq!(consumed.err().unwrap().code(), 1);
}

#[test]
fn rejected_inputs_preserve_builder_and_structured_error() {
    let mut b = builder();
    let error = b
        .add_line_item(
            b"Item",
            b"1",
            b"PCE",
            b"invalid",
            b"15",
            VatCategory::Standard,
        )
        .err()
        .unwrap();
    assert_eq!(error.code(), 1);
    let details: serde_json::Value =
        serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
    assert!(details["type"].is_string());
    for id in [&b"bad\0id"[..], &[0xff][..]] {
        assert_eq!(b.set_id(id).err().unwrap().code(), 1);
    }
    assert!(b.set_flags(0x80).is_err());
    ok(b.add_line_item(
        b"Item",
        b"1",
        b"PCE",
        b"1.005",
        b"15",
        VatCategory::Standard,
    ));
    let invoice = ok(b.build());
    let data = ok(invoice.data());
    assert_eq!(written(|out| ok(data.id(out))), "INV-1");
    assert_eq!(data.line_items_len(), 1);
    assert!(data.line_item(1).is_err());
    assert!(data.line_item(usize::MAX).is_err());
}

#[test]
fn failed_build_also_consumes_builder() {
    let mut b = builder();
    assert!(b.build().is_err());
    assert_eq!(b.build().err().unwrap().code(), 1);
    assert!(b.set_id(b"again").is_err());
}

#[test]
fn enum_values_and_credit_note_inputs_are_checked() {
    assert!(
        InvoiceBuilder::new(
            InvoiceTypeKind::CreditNote,
            InvoiceSubType::Simplified,
            None,
            None,
            None,
            None
        )
        .is_ok()
    );
    assert!(
        InvoiceBuilder::new(
            InvoiceTypeKind::CreditNote,
            InvoiceSubType::Simplified,
            None,
            Some(b"uuid"),
            None,
            None
        )
        .is_err()
    );
    assert!(
        InvoiceBuilder::new(
            InvoiceTypeKind::DebitNote,
            InvoiceSubType::Simplified,
            Some(b"INV-0"),
            None,
            None,
            None
        )
        .is_ok()
    );
    assert!(
        InvoiceBuilder::new(
            InvoiceTypeKind::CreditNote,
            InvoiceSubType::Simplified,
            Some(b"INV-0"),
            None,
            Some(b"not-a-date"),
            Some(b"Correction")
        )
        .is_err()
    );
    assert!(
        InvoiceBuilder::new(
            InvoiceTypeKind::CreditNote,
            InvoiceSubType::Simplified,
            Some(b"INV-0"),
            None,
            Some(b"2023-11-13"),
            Some(b"Correction")
        )
        .is_ok()
    );
}

#[test]
fn child_snapshots_survive_parent_drop() {
    let mut b = builder();
    ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
    let invoice = ok(b.build());
    let data = ok(invoice.data());
    let line = ok(data.line_item(0));
    let seller = ok(data.seller());
    let address = ok(seller.address()).unwrap();
    drop(invoice);
    drop(data);
    drop(seller);
    assert_eq!(written(|out| ok(line.description(out))), "Item");
    assert_eq!(written(|out| ok(address.city(out))), "Riyadh");
}

fn builder() -> Box<InvoiceBuilder> {
    configured(ok(InvoiceBuilder::new(
        InvoiceTypeKind::Tax,
        InvoiceSubType::Simplified,
        None,
        None,
        None,
        None,
    )))
}

/// Append a standard-rated document-level allowance or charge with a reason.
fn add_document(b: &mut InvoiceBuilder, kind: AdjustmentKind, amount: &[u8], reason: &[u8]) {
    let value =
        ok(ok(fatoora_ffi::invoice::ffi::Adjustment::amount(amount))
            .with_reason(Some(reason), None));
    let exemption = ok(fatoora_ffi::invoice::ffi::TaxExemption::new(None, None));
    match kind {
        AdjustmentKind::Allowance => {
            ok(b.add_allowance(&value, VatCategory::Standard, b"15", &exemption))
        }
        AdjustmentKind::Charge => {
            ok(b.add_charge(&value, VatCategory::Standard, b"15", &exemption))
        }
    }
}

fn configured(mut b: Box<InvoiceBuilder>) -> Box<InvoiceBuilder> {
    let means = ok(fatoora_ffi::invoice::ffi::PaymentMeans::new(b"10", None));
    ok(b.add_payment_means(&means));
    configured_without_payment_code(b)
}

fn configured_without_payment_code(mut b: Box<InvoiceBuilder>) -> Box<InvoiceBuilder> {
    ok(b.set_id(b"INV-1"));
    ok(b.set_uuid(b"8e6000cf-1a98-4174-b3e7-b5d5954bc10d"));
    ok(b.set_issue_datetime(b"2024-01-01T12:30:00Z"));
    ok(b.set_previous_invoice_hash(b"hash"));
    ok(b.set_invoice_counter(1));
    ok(b.set_currency(b"SAR"));
    let address = ok(Address::new(
        b"SAU",
        b"Riyadh",
        b"King Fahd",
        b"1234",
        b"12222",
        None,
        None,
        Some(b"Olaya"),
    ));
    ok(b.set_seller(
        b"Seller",
        &address,
        b"399999999900003",
        Some(b"7003339333"),
        Some(b"CRN"),
    ));
    b
}

#[test]
fn an_identifier_belongs_to_the_party_that_is_set() {
    let address = ok(Address::new(
        b"SA",
        b"Riyadh",
        b"King Fahd",
        b"1234",
        b"12222",
        None,
        None,
        None,
    ));
    let ids = |party: Box<fatoora_ffi::invoice::ffi::Party>| -> Vec<String> {
        (0..party.identifiers_len())
            .map(|i| written(|out| ok(ok(party.identifier(i)).value(out))))
            .collect()
    };

    // Before its party, an identifier is refused, and the builder stays usable.
    let mut b = ok(InvoiceBuilder::new(
        InvoiceTypeKind::Tax,
        InvoiceSubType::Standard,
        None,
        None,
        None,
        None,
    ));
    for error in [
        b.add_seller_identifier(b"early", None).unwrap_err(),
        b.add_buyer_identifier(b"early", None).unwrap_err(),
    ] {
        assert_eq!(error.code(), 1);
        assert!(written(|out| error.message(out)).contains("before adding an identifier"));
    }

    let mut b = configured(b);
    ok(b.add_seller_identifier(b"after-error", None));
    assert!(b.build().is_err()); // no lines
    let seller = b.add_seller_identifier(b"late", None).unwrap_err();
    assert_eq!(
        written(|out| seller.message(out)),
        "builder has been consumed"
    );
    let buyer = b.add_buyer_identifier(b"late", None).unwrap_err();
    assert_eq!(
        written(|out| buyer.message(out)),
        "set the buyer before adding an identifier to it"
    );

    // Setting a party again replaces it with the identifiers that were added to it.
    let mut b = builder();
    ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
    ok(b.add_seller_identifier(b"A2", None));
    ok(b.set_seller(b"B", &address, b"399999999900003", Some(b"B1"), None));
    ok(b.add_seller_identifier(b"B2", None));
    ok(b.set_buyer(b"C", &address, None, Some(b"C1"), None));
    ok(b.add_buyer_identifier(b"C2", None));
    ok(b.set_buyer_without_address(b"D", None, Some(b"D1"), None));
    ok(b.add_buyer_identifier(b"D2", None));
    let invoice = ok(b.build());
    let data = ok(invoice.data());
    assert_eq!(ids(ok(data.seller())), ["B1", "B2"]);
    assert_eq!(ids(ok(data.buyer()).unwrap()), ["D1", "D2"]);
    let buyer = b.add_buyer_identifier(b"late", None).unwrap_err();
    assert_eq!(
        written(|out| buyer.message(out)),
        "builder has been consumed"
    );
}

#[test]
fn an_issue_time_with_an_offset_and_a_fraction_becomes_riyadh_seconds() {
    for (value, expected) in [
        (
            "2026-01-01T01:30:00.999999999+03:00",
            "2026-01-01T01:30:00+03:00",
        ),
        ("2026-06-30T23:59:59.5-00:30", "2026-07-01T03:29:59+03:00"),
        ("2026-01-01T09:00:00Z", "2026-01-01T12:00:00+03:00"),
        // Before 1970 a fraction is dropped too, not rounded towards 1970.
        ("1969-12-31T20:59:58.9Z", "1969-12-31T23:59:58+03:00"),
    ] {
        let mut b = builder();
        ok(b.set_issue_datetime_rfc3339(value.as_bytes()));
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"10", b"15", VatCategory::Standard));
        let data = ok(ok(b.build()).data());
        assert_eq!(written(|out| ok(data.issue_datetime(out))), expected);
    }
    let mut b = builder();
    for invalid in [
        &b"2026-01-01T09:00:00"[..],
        b"9999-12-31T23:30:00-01:00",
        b"9999-12-31T21:00:00Z",
        b"0000-01-01T00:30:00+01:00",
        b"\xff",
    ] {
        let error = b.set_issue_datetime_rfc3339(invalid).err().unwrap();
        assert!(matches!(error.code(), 1 | 2), "{}", error.code());
    }
}

#[test]
fn rejected_setters_leave_previous_values_and_totals_intact() {
    let mut b = builder();
    ok(b.add_note(Some(b"ar"), "خصم & خدمة".as_bytes()));
    add_document(&mut b, AdjustmentKind::Allowance, b"10", b"Discount");
    add_document(&mut b, AdjustmentKind::Charge, b"5", b"Discount");
    assert!(b.set_issue_datetime(b"2024-02-30T12:00:00Z").is_err());
    assert!(b.set_currency(b"NOT-CURRENCY").is_err());
    assert!(b.add_note(Some(b"ar"), b"bad\0note").is_err());
    let exemption = ok(fatoora_ffi::invoice::ffi::TaxExemption::new(None, None));
    let value = ok(fatoora_ffi::invoice::ffi::Adjustment::amount(b"1"));
    assert!(
        b.add_allowance(&value, VatCategory::Standard, b"NaN", &exemption)
            .is_err()
    );
    assert!(
        b.add_charge(&value, VatCategory::Standard, b"Infinity", &exemption)
            .is_err()
    );
    let invalid = ok(fatoora_ffi::invoice::ffi::Adjustment::percent_of(
        b"10", b"10",
    ))
    .supplied_amount(b"5");
    let invalid = ok(invalid);
    assert!(
        b.add_allowance(&invalid, VatCategory::Standard, b"15", &exemption)
            .is_err()
    );
    ok(b.add_line_item(b"Item", b"2", b"PCE", b"50", b"15", VatCategory::Standard));
    let invoice = ok(b.build());
    let data = ok(invoice.data());
    assert_eq!(
        written(|out| ok(data.issue_datetime(out))),
        "2024-01-01T12:30:00Z"
    );
    assert_eq!(written(|out| ok(data.currency(out))), "SAR");
    assert_eq!(
        optional_written(|out| data.allowance_reason(out)).unwrap(),
        "Discount"
    );
    let note = ok(data.note()).unwrap();
    assert_eq!(written(|out| ok(note.language(out))), "ar");
    assert_eq!(written(|out| ok(note.text(out))), "خصم & خدمة");
    let totals = ok(invoice.totals());
    // Independent arithmetic: (2 * 50 - 10 + 5) * 1.15 = 109.25.
    assert_eq!(written(|out| ok(totals.line_extension(out))), "100");
    assert_eq!(written(|out| ok(totals.allowance_total(out))), "10");
    assert_eq!(written(|out| ok(totals.charge_total(out))), "5");
    assert_eq!(written(|out| ok(totals.taxable_amount(out))), "95");
    assert_eq!(written(|out| ok(totals.tax_amount(out))), "14.25");
    assert_eq!(written(|out| ok(totals.payable_amount(out))), "109.25");
    let xml = written(|out| ok(invoice.xml(out)));
    assert!(xml.contains("خصم &amp; خدمة"));
    let parsed = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    assert_eq!(
        written(|out| ok(ok(ok(parsed.data()).note()).unwrap().text(out))),
        "خصم & خدمة"
    );
}

#[test]
fn buyer_optional_fields_and_owned_snapshots_preserve_absent_vs_empty() {
    for vat in [None, Some(&b"399999999900003"[..])] {
        let mut b = builder();
        let address = ok(Address::new(
            b"SAU",
            b"Riyadh",
            b"Street",
            b"1234",
            b"12222",
            Some(b""),
            None,
            Some("حي".as_bytes()),
        ));
        ok(b.set_buyer("مشتري".as_bytes(), &address, vat, Some(b"buyer-id"), None));
        // A failed replacement must leave the existing buyer intact.
        assert!(
            b.set_buyer(b"replacement", &address, Some(b"invalid\0vat"), None, None)
                .is_err()
        );
        drop(address);
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
        let invoice = ok(b.build());
        let data = ok(invoice.data());
        let buyer = ok(data.buyer()).unwrap();
        let address = ok(buyer.address()).unwrap();
        let id = ok(buyer.other_id()).unwrap();
        let vat_id = ok(buyer.vat_id());
        assert_eq!(written(|out| ok(buyer.name(out))), "مشتري");
        drop(invoice);
        drop(data);
        drop(buyer);
        assert_eq!(vat_id.is_some(), vat.is_some());
        if let Some(vat_id) = vat_id {
            assert_eq!(written(|out| ok(vat_id.value(out))), "399999999900003");
        }
        assert_eq!(written(|out| ok(id.value(out))), "buyer-id");
        assert!(optional_written(|out| id.scheme(out)).is_none());
        assert_eq!(
            optional_written(|out| address.additional_street(out)).unwrap(),
            ""
        );
        assert!(optional_written(|out| address.additional_number(out)).is_none());
        assert_eq!(optional_written(|out| address.district(out)).unwrap(), "حي");
    }
}

#[test]
fn vat_category_mapping_preserves_zero_tax_categories() {
    for (category, xml_code) in [
        (VatCategory::Exempt, "E"),
        (VatCategory::Standard, "S"),
        (VatCategory::Zero, "Z"),
        (VatCategory::OutOfScope, "O"),
    ] {
        let mut b = builder();
        ok(b.set_vat_category(VatCategory::Exempt)); // Has no effect.
        ok(b.add_line_item(
            b"Item",
            b"1",
            b"PCE",
            b"100",
            if category == VatCategory::Standard {
                b"15"
            } else {
                b"0"
            },
            category,
        ));
        let invoice = ok(b.build());
        let data = ok(invoice.data());
        assert_eq!(data.vat_category(), category);
        assert_eq!(ok(data.line_item(0)).vat_category(), category);
        assert_eq!(
            written(|out| ok(ok(invoice.totals()).tax_amount(out))),
            if category == VatCategory::Standard {
                "15"
            } else {
                "0"
            }
        );
        let xml = written(|out| ok(invoice.xml(out)));
        assert!(xml.contains(&format!(">{xml_code}</cbc:ID>")));
        assert!(ok(data.buyer()).is_none());
        assert!(ok(data.note()).is_none());
        assert!(ok(data.original_invoice_ref()).is_none());
        assert!(optional_written(|out| data.original_invoice_reason(out)).is_none());
    }
}

#[test]
fn credit_and_debit_notes_keep_original_reference_after_parent_drop() {
    for kind in [InvoiceTypeKind::CreditNote, InvoiceTypeKind::DebitNote] {
        for optional in [false, true] {
            let mut b = configured(ok(InvoiceBuilder::new(
                kind,
                InvoiceSubType::Simplified,
                Some(b"INV-0"),
                optional.then_some(b"old-uuid"),
                optional.then_some(b"2023-11-13"),
                Some("تصحيح".as_bytes()),
            )));
            ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
            let invoice = ok(b.build());
            let data = ok(invoice.data());
            assert_eq!(data.invoice_type_kind(), kind);
            assert_eq!(data.invoice_sub_type(), InvoiceSubType::Simplified);
            let reference = ok(data.original_invoice_ref()).unwrap();
            let reason = optional_written(|out| data.original_invoice_reason(out)).unwrap();
            drop(invoice);
            drop(data);
            assert_eq!(written(|out| ok(reference.id(out))), "INV-0");
            assert_eq!(reason, "تصحيح");
            let uuid = optional_written(|out| reference.uuid(out));
            let date = optional_written(|out| reference.issue_date(out));
            assert_eq!(uuid.is_some(), optional);
            assert_eq!(date.is_some(), optional);
            if optional {
                assert_eq!(uuid.unwrap(), "old-uuid");
                assert_eq!(date.unwrap(), "2023-11-13");
            }
        }
    }
}

#[test]
fn prepayment_handoff_preserves_transaction_identity_and_amounts() {
    for subtype in [InvoiceSubType::Standard, InvoiceSubType::Simplified] {
        let mut b = configured(ok(InvoiceBuilder::new(
            InvoiceTypeKind::Prepayment,
            subtype,
            None,
            None,
            None,
            None,
        )));
        ok(b.set_flags(0b00101));
        ok(b.set_invoice_counter(u64::MAX));
        add_document(&mut b, AdjustmentKind::Allowance, b"10", b"Loyalty");
        add_document(&mut b, AdjustmentKind::Charge, b"5", b"Loyalty");
        ok(b.add_line_item(
            b"Service",
            b"2",
            b"HUR",
            b"50",
            b"15",
            VatCategory::Standard,
        ));
        let invoice = ok(b.build());
        let xml = written(|out| ok(invoice.xml(out)));
        let parsed = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
        let data = ok(parsed.data());
        let line = ok(data.line_item(0));
        let address = ok(ok(data.seller()).address()).unwrap();
        let expected_hash = written(|out| ok(invoice.hash(out)));
        assert_eq!(
            written(|out| ok(fatoora_ffi::invoice::ffi::Xml::hash(xml.as_bytes(), out))),
            expected_hash
        );
        drop(invoice);
        drop(parsed);
        assert_eq!(data.invoice_type_kind(), InvoiceTypeKind::Prepayment);
        assert_eq!(data.invoice_sub_type(), subtype);
        assert_eq!(data.flags(), 0b00101);
        assert_eq!(data.invoice_counter(), u64::MAX);
        assert_eq!(
            written(|out| ok(data.uuid(out))),
            "8e6000cf-1a98-4174-b3e7-b5d5954bc10d"
        );
        assert_eq!(written(|out| ok(data.previous_invoice_hash(out))), "hash");
        assert_eq!(written(|out| ok(data.payment_means_code(out))), "10");
        assert_eq!(written(|out| ok(data.invoice_level_discount(out))), "10");
        assert_eq!(written(|out| ok(data.invoice_level_charge(out))), "5");
        assert_eq!(written(|out| ok(line.unit_code(out))), "HUR");
        assert_eq!(written(|out| ok(line.total_amount(out))), "100");
        assert_eq!(written(|out| ok(line.vat_rate(out))), "15");
        assert_eq!(written(|out| ok(line.vat_amount(out))), "15");
        assert_eq!(written(|out| ok(address.street(out))), "King Fahd");
        assert_eq!(written(|out| ok(address.building_number(out))), "1234");
        assert_eq!(written(|out| ok(address.postal_code(out))), "12222");
        assert_eq!(written(|out| ok(address.country_code(out))), "SAU");
    }
}

#[test]
fn roundtrip_metadata_crosses_binding_boundary_and_snapshots_own_their_data() {
    use fatoora_ffi::invoice::ffi::{
        AllowanceCharge, InvoiceLineItem, OriginalInvoiceRef, TaxExemption, VatBreakdown,
    };
    let exemption = ok(TaxExemption::new(
        Some(b"VATEX-SA-32"),
        Some("تصدير & exempt".as_bytes()),
    ));
    let reference = ok(OriginalInvoiceRef::new(
        b"PRE-1",
        Some(b"original-uuid"),
        Some(b"2023-12-01"),
        Some(b"10:20:30"),
        Some(b"388"),
    ));
    let subtotal = ok(VatBreakdown::new(
        VatCategory::Zero,
        b"0",
        b"10",
        b"0",
        &exemption,
    ));
    let item = ok(InvoiceLineItem::new(
        b"Export",
        b"1",
        b"PCE",
        b"100",
        b"0",
        VatCategory::Zero,
    ));
    let item = ok(item.with_metadata(Some(b"line-export"), &exemption));
    let item = ok(item.with_document_reference(&reference));
    let item = ok(item.with_tax_subtotal(&subtotal));
    let adjustment = ok(AllowanceCharge::new(
        AdjustmentKind::Allowance,
        b"5",
        Some(b"Discount & rebate"),
        Some(b"95"),
        VatCategory::Zero,
        b"0",
        &exemption,
    ));
    assert_eq!(adjustment.kind(), AdjustmentKind::Allowance);
    let mut b = builder();
    ok(b.set_currency(b"USD"));
    ok(b.set_tax_currency(b"SAR", b"0"));
    ok(b.set_delivery(Some(b"2024-01-01"), Some(b"2024-01-02")));
    ok(b.set_payment_instruction(b"Transfer & receipt"));
    ok(b.set_prepaid_amount(b"10"));
    ok(b.set_payable_rounding_amount(b"0.01"));
    ok(b.add_note(Some(b"ar"), "فاتورة".as_bytes()));
    ok(b.add_tax_exemption(VatCategory::Zero, b"0", &exemption));
    ok(b.add_item(&item));
    ok(b.add_adjustment(&adjustment));
    let invoice = ok(b.build());
    let xml = written(|out| ok(invoice.xml(out)));
    let parsed = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    let data = ok(parsed.data());
    let totals = ok(parsed.totals());
    drop((
        b, invoice, parsed, item, reference, subtotal, adjustment, exemption,
    ));
    assert_eq!(
        optional_written(|out| data.payment_instruction(out)).as_deref(),
        Some("Transfer & receipt")
    );
    assert_eq!(
        optional_written(|out| data.actual_delivery_date(out)).as_deref(),
        Some("2024-01-01")
    );
    assert_eq!(
        optional_written(|out| data.latest_delivery_date(out)).as_deref(),
        Some("2024-01-02")
    );
    assert_eq!(
        optional_written(|out| data.tax_currency(out)).as_deref(),
        Some("SAR")
    );
    assert_eq!(
        optional_written(|out| data.tax_currency_amount(out)).as_deref(),
        Some("0")
    );
    assert_eq!(
        optional_written(|out| ok(data.note()).unwrap().language_id(out)).as_deref(),
        Some("ar")
    );
    assert_eq!(written(|out| ok(totals.prepaid_amount(out))), "10");
    assert_eq!(
        written(|out| ok(totals.payable_rounding_amount(out))),
        "0.01"
    );
    assert_eq!(written(|out| ok(totals.payable_amount(out))), "85.01");
    assert_eq!(data.adjustments_len(), 1);
    let adjustment = ok(data.adjustment(0));
    assert!(data.adjustment(1).is_err());
    assert_eq!(adjustment.kind(), AdjustmentKind::Allowance);
    assert_eq!(adjustment.category(), VatCategory::Zero);
    assert_eq!(adjustment.tax_category_count(), 1);
    assert_eq!(written(|out| ok(adjustment.amount(out))), "5");
    assert_eq!(written(|out| ok(adjustment.rate(out))), "0");
    assert_eq!(
        optional_written(|out| adjustment.reason(out)).as_deref(),
        Some("Discount & rebate")
    );
    assert_eq!(
        optional_written(|out| adjustment.reason_code(out)).as_deref(),
        Some("95")
    );
    let line = ok(data.line_item(0));
    assert_eq!(
        optional_written(|out| line.id(out)).as_deref(),
        Some("line-export")
    );
    assert_eq!(line.document_references_len(), 1);
    assert_eq!(line.tax_subtotals_len(), 1);
    assert!(line.document_reference(1).is_err());
    assert!(line.tax_subtotal(1).is_err());
    let reference = ok(line.document_reference(0));
    assert_eq!(written(|out| ok(reference.id(out))), "PRE-1");
    assert_eq!(
        optional_written(|out| reference.uuid(out)).as_deref(),
        Some("original-uuid")
    );
    assert_eq!(
        optional_written(|out| reference.issue_date(out)).as_deref(),
        Some("2023-12-01")
    );
    assert_eq!(
        optional_written(|out| reference.issue_time(out)).as_deref(),
        Some("10:20:30")
    );
    assert_eq!(
        optional_written(|out| reference.document_type_code(out)).as_deref(),
        Some("388")
    );
    assert_eq!(totals.vat_breakdown_len(), 1);
    assert!(totals.vat_breakdown(1).is_err());
    let group = ok(totals.vat_breakdown(0));
    assert_eq!(group.category(), VatCategory::Zero);
    assert_eq!(written(|out| ok(group.rate(out))), "0");
    assert_eq!(written(|out| ok(group.taxable_amount(out))), "95");
    assert_eq!(written(|out| ok(group.tax_amount(out))), "0");
    let subtotal = ok(line.tax_subtotal(0));
    assert_eq!(written(|out| ok(subtotal.taxable_amount(out))), "10");
    for exemption in [
        ok(line.exemption()),
        ok(adjustment.exemption()),
        ok(group.exemption()),
        ok(subtotal.exemption()),
    ] {
        assert_eq!(
            optional_written(|out| exemption.reason_code(out)).as_deref(),
            Some("VATEX-SA-32")
        );
        assert_eq!(
            optional_written(|out| exemption.reason(out)).as_deref(),
            Some("تصدير & exempt")
        );
    }
}

#[test]
fn optional_metadata_and_invalid_inputs_are_distinct_in_bindings() {
    use fatoora_ffi::invoice::ffi::{
        AllowanceCharge, InvoiceLineItem, OriginalInvoiceRef, TaxExemption, VatBreakdown,
    };
    let empty = ok(TaxExemption::new(None, None));
    assert_eq!(optional_written(|out| empty.reason(out)), None);
    assert_eq!(optional_written(|out| empty.reason_code(out)), None);
    let reference = ok(OriginalInvoiceRef::new(b"PRE", None, None, None, None));
    assert_eq!(optional_written(|out| reference.issue_time(out)), None);
    assert_eq!(
        optional_written(|out| reference.document_type_code(out)),
        None
    );
    assert!(OriginalInvoiceRef::new(b"PRE", None, Some(b"invalid"), None, None).is_err());
    assert!(OriginalInvoiceRef::new(b"PRE", None, None, Some(b"25:00:00"), None).is_err());
    assert!(TaxExemption::new(Some(&[0xff]), None).is_err());
    assert!(
        AllowanceCharge::new(
            AdjustmentKind::Charge,
            b"invalid",
            None,
            None,
            VatCategory::Standard,
            b"15",
            &empty
        )
        .is_err()
    );
    assert!(VatBreakdown::new(VatCategory::Standard, b"15", b"-1", b"0", &empty).is_err());
    assert!(
        InvoiceLineItem::new(b"x", b"invalid", b"PCE", b"1", b"15", VatCategory::Standard).is_err()
    );
    let item = ok(InvoiceLineItem::new(
        b"x",
        b"1",
        b"PCE",
        b"1",
        b"15",
        VatCategory::Standard,
    ));
    let item = ok(item.with_metadata(None, &empty));
    assert_eq!(optional_written(|out| item.id(out)), None);
    let mut b = builder();
    ok(b.set_delivery(None, None));
    assert!(b.set_delivery(Some(b"2024-02-30"), None).is_err());
    assert!(b.set_delivery(None, Some(b"2024-13-01")).is_err());
    assert!(b.set_tax_currency(b"INVALID", b"0").is_err());
    assert!(b.set_tax_currency(b"SAR", b"invalid").is_err());
    assert!(b.set_prepaid_amount(b"bad").is_err());
    assert!(b.set_payable_rounding_amount(b"bad").is_err());
    assert!(b.set_payment_instruction(&[0xff]).is_err());
    ok(b.add_item(&item));
    let invoice = ok(b.build());
    let data = ok(invoice.data());
    assert_eq!(optional_written(|out| data.actual_delivery_date(out)), None);
    assert_eq!(optional_written(|out| data.latest_delivery_date(out)), None);
    assert_eq!(optional_written(|out| data.payment_instruction(out)), None);
    assert_eq!(
        optional_written(|out| data.tax_currency(out)).as_deref(),
        Some("SAR")
    );
    assert_eq!(
        optional_written(|out| data.tax_currency_amount(out)).as_deref(),
        Some("0.15")
    );
    assert!(b.add_item(&item).is_err());
    let xml = written(|out| ok(invoice.xml(out))).replace(
        "<cbc:DocumentCurrencyCode>",
        "<cbc:Note>no language</cbc:Note><cbc:DocumentCurrencyCode>",
    );
    let parsed = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    assert_eq!(
        optional_written(|out| ok(ok(parsed.data()).note()).unwrap().language_id(out)),
        None
    );
}

#[test]
fn supplied_blank_line_ids_return_indexed_binding_validation_errors() {
    use fatoora_ffi::invoice::ffi::{InvoiceLineItem, TaxExemption};
    let exemption = ok(TaxExemption::new(None, None));
    for id in ["", " ", "\t\r\n", "\u{2003}"] {
        let item = ok(InvoiceLineItem::new(
            b"Item",
            b"1",
            b"PCE",
            b"100",
            b"15",
            VatCategory::Standard,
        ));
        let item = ok(item.with_metadata(Some(id.as_bytes()), &exemption));
        let mut b = builder();
        ok(b.add_line_item(b"First", b"1", b"PCE", b"10", b"15", VatCategory::Standard));
        ok(b.add_item(&item));
        let error = b.build().err().expect("blank line ID must fail");
        let details: serde_json::Value =
            serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
        assert_eq!(details["type"], "invoice_validation");
        assert_eq!(details["issues"][0]["field"], "line_item_id");
        assert_eq!(details["issues"][0]["kind"], "empty");
        assert_eq!(details["issues"][0]["line_item_index"], 1);
    }
}

#[test]
fn a_wrong_document_adjustment_is_named_by_its_kind_when_it_is_added() {
    use fatoora_ffi::invoice::ffi::{Adjustment, AllowanceCharge, LineItemBuilder, TaxExemption};
    let issue = |error: Option<Box<BindingError>>| -> serde_json::Value {
        let error = error.expect("the adjustment is wrong");
        let details: serde_json::Value =
            serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
        assert_eq!(details["issues"].as_array().unwrap().len(), 1);
        details["issues"][0].clone()
    };
    let expected = |field: &str, kind: &str, amounts: Option<(&str, &str)>| {
        serde_json::json!({
            "field": field, "kind": kind, "line_item_index": null,
            "supplied": amounts.map(|a| a.0), "expected": amounts.map(|a| a.1),
        })
    };
    let none = ok(TaxExemption::new(None, None));
    let negative = ok(Adjustment::amount(b"-5"));
    let nine = ok(ok(Adjustment::percent_of(b"100", b"10")).supplied_amount(b"9"));
    let mut b = builder();
    let mut add = |kind, value: &Adjustment| match kind {
        AdjustmentKind::Allowance => b.add_allowance(value, VatCategory::Standard, b"15", &none),
        AdjustmentKind::Charge => b.add_charge(value, VatCategory::Standard, b"15", &none),
    };
    for (kind, field, line_field) in [
        (
            AdjustmentKind::Allowance,
            "invoice_level_discount",
            "line_item_allowance",
        ),
        (
            AdjustmentKind::Charge,
            "invoice_level_charge",
            "line_item_charge",
        ),
    ] {
        assert_eq!(
            issue(add(kind, &negative).err()),
            expected(field, "out_of_range", None)
        );
        assert_eq!(
            issue(add(kind, &nine).err()),
            expected(field, "mismatch", Some(("9", "10")))
        );
        let entry = ok(AllowanceCharge::new(
            kind,
            b"5",
            None,
            None,
            VatCategory::Standard,
            b"15",
            &none,
        ));
        assert_eq!(
            issue(entry.with_percentage(b"100", b"10").err()),
            expected(field, "mismatch", Some(("5", "10")))
        );

        let mut line = LineItemBuilder::new();
        ok(line.set_item_name(b"Item"));
        ok(line.set_invoiced_quantity(b"1"));
        ok(line.set_item_net_price(b"100"));
        ok(line.set_vat_category(VatCategory::Standard));
        ok(line.set_vat_rate(b"15"));
        ok(match kind {
            AdjustmentKind::Allowance => line.add_allowance(&nine),
            AdjustmentKind::Charge => line.add_charge(&nine),
        });
        assert_eq!(
            issue(line.build().err()),
            expected(line_field, "mismatch", Some(("9", "10")))
        );
    }
}

#[test]
fn prepayment_lines_are_added_up_and_a_given_total_is_checked() {
    use fatoora_ffi::invoice::ffi::{
        InvoiceLineItem, OriginalInvoiceRef, TaxExemption, VatBreakdown,
    };
    let none = ok(TaxExemption::new(None, None));
    let paid = |category, rate: &[u8], taxable: &[u8], tax: &[u8]| {
        ok(VatBreakdown::new(category, rate, taxable, tax, &none))
    };
    let reference = ok(OriginalInvoiceRef::new(
        b"PRE-1001",
        None,
        Some(b"2026-10-25"),
        Some(b"09:00:00"),
        None,
    ));
    let standard = paid(VatCategory::Standard, b"15", b"20", b"3");
    let mixed = ok(InvoiceLineItem::prepayment(
        b"First advance",
        &reference,
        &standard,
    ));
    let mixed = ok(mixed.with_tax_subtotal(&paid(VatCategory::Zero, b"0", b"10", b"0")));
    let second = ok(InvoiceLineItem::prepayment(
        b"Second advance",
        &reference,
        &paid(VatCategory::Standard, b"15", b"10", b"1.5"),
    ));
    let code = ok(second.document_reference(0));
    assert_eq!(
        optional_written(|out| code.document_type_code(out)).as_deref(),
        Some("386")
    );
    for description in [&b" "[..], &[0xff]] {
        assert!(InvoiceLineItem::prepayment(description, &reference, &standard).is_err());
    }
    let invoice = |prepaid: Option<&[u8]>| {
        let mut b = builder();
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
        ok(b.add_item(&mixed));
        ok(b.add_item(&second));
        if let Some(amount) = prepaid {
            ok(b.set_prepaid_amount(amount));
        }
        b.build()
    };
    for prepaid in [None, Some(&b"44.5"[..])] {
        let totals = ok(ok(invoice(prepaid)).totals());
        assert_eq!(written(|out| ok(totals.prepaid_amount(out))), "44.5");
        assert_eq!(written(|out| ok(totals.payable_amount(out))), "70.5");
    }
    for wrong in [&b"0"[..], b"44.49"] {
        let error = invoice(Some(wrong)).err().unwrap();
        let details: serde_json::Value =
            serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
        assert_eq!(details["issues"][0]["field"], "prepaid_amount");
        assert_eq!(details["issues"][0]["kind"], "mismatch");
    }
}

#[test]
fn error_details_name_the_field_and_the_failed_check() {
    let details = |error: Box<BindingError>| -> serde_json::Value {
        serde_json::from_str(&written(|out| error.details_json(out))).unwrap()
    };
    let mut b = builder();
    ok(b.add_line_item(b"First", b"1", b"PCE", b"10", b"15", VatCategory::Standard));
    ok(b.set_prepaid_amount(b"-1"));
    let error = details(b.build().err().unwrap());
    assert_eq!(error["issues"][0]["field"], "prepaid_amount");
    assert_eq!(error["issues"][0]["kind"], "out_of_range");

    let xml = include_str!(
        "../../fatoora-core/tests/fixtures/sdk-parity/cases/simplified-invoice/sdk-signed.xml"
    )
    .replace("<cbc:ProfileID>", " <cbc:ProfileID>");
    let error = details(SignedInvoice::from_xml(xml.as_bytes()).err().unwrap());
    assert_eq!(error["type"], "invoice_integrity");
    assert_eq!(error["findings"][0]["code"], "SIGNATURE_DIGEST");
    assert_eq!(error["findings"][0]["layer"], "signature");
}

#[test]
fn mixed_category_adjustment_preserves_invoice_and_adjustment_categories() {
    use fatoora_ffi::invoice::ffi::{AllowanceCharge, TaxExemption};
    let exemption = ok(TaxExemption::new(
        Some(b"VATEX-SA-29"),
        Some(b"Exempt charge"),
    ));
    let charge = ok(AllowanceCharge::new(
        AdjustmentKind::Charge,
        b"5",
        Some(b"Fee"),
        None,
        VatCategory::Exempt,
        b"0",
        &exemption,
    ));
    let mut b = builder();
    ok(b.add_line_item(
        b"Standard item",
        b"1",
        b"PCE",
        b"100",
        b"15",
        VatCategory::Standard,
    ));
    ok(b.add_adjustment(&charge));
    let invoice = ok(b.build());
    let xml = written(|out| ok(invoice.xml(out)));
    let imported = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    let data = ok(imported.data());
    assert_eq!(data.vat_category(), VatCategory::Standard);
    assert_eq!(ok(data.adjustment(0)).category(), VatCategory::Exempt);
    assert_eq!(
        written(|out| ok(ok(imported.totals()).payable_amount(out))),
        "120"
    );
    assert_eq!(written(|out| ok(imported.xml(out))), xml);
}

#[test]
fn line_reference_ids_and_times_are_validated_through_bindings() {
    use fatoora_ffi::invoice::ffi::{InvoiceLineItem, OriginalInvoiceRef};
    for id in ["", " \t\r\n ", "PRE-1"] {
        let reference = ok(OriginalInvoiceRef::new(
            id.as_bytes(),
            None,
            None,
            Some(b" \t10:20:30\r\n "),
            None,
        ));
        assert_eq!(
            optional_written(|out| reference.issue_time(out)).as_deref(),
            Some("10:20:30")
        );
        let line = ok(InvoiceLineItem::new(
            b"Item",
            b"1",
            b"PCE",
            b"100",
            b"15",
            VatCategory::Standard,
        ));
        let line = ok(line.with_document_reference(&reference));
        let mut b = builder();
        ok(b.add_item(&line));
        if id.trim().is_empty() {
            let error = b.build().err().expect("blank reference ID");
            let details: serde_json::Value =
                serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
            assert_eq!(
                details["issues"][0]["field"],
                "line_item_document_reference_id"
            );
            assert_eq!(details["issues"][0]["kind"], "empty");
            assert_eq!(details["issues"][0]["line_item_index"], 0);
        } else {
            let invoice = ok(b.build());
            let xml = written(|out| ok(invoice.xml(out)));
            let restored = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
            let reference = ok(ok(ok(restored.data()).line_item(0)).document_reference(0));
            assert_eq!(written(|out| ok(reference.id(out))), "PRE-1");
            assert_eq!(
                optional_written(|out| reference.issue_time(out)).as_deref(),
                Some("10:20:30")
            );
        }
    }
}

#[test]
fn blank_ids_are_refused_with_their_field() {
    let mut b = builder();
    ok(b.add_line_item(b"Item", b"1", b"PCE", b"1", b"15", VatCategory::Standard));
    ok(b.set_purchase_order_id(b"  "));
    ok(b.set_contract_id(b""));
    ok(b.add_seller_identifier(b"1010010000", Some(b" ")));
    let error = b.build().err().unwrap();
    let details = written(|out| error.details_json(out));
    for field in ["purchase_order_id", "contract_id", "seller_identifier"] {
        assert!(details.contains(&format!("\"{field}\"")), "{details}");
    }
}

#[test]
fn a_character_that_xml_cannot_have_is_refused_with_its_field() {
    let mut b = builder();
    ok(b.add_line_item(
        b"It\x1dem",
        b"1",
        b"PCE",
        b"1",
        b"15",
        VatCategory::Standard,
    ));
    ok(b.add_note(None, b"Thank\x1dyou"));
    let error = b.build().err().unwrap();
    let details: serde_json::Value =
        serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
    let issues = details["issues"].as_array().unwrap();
    for (field, line) in [
        ("note", serde_json::Value::Null),
        ("line_item_description", 0.into()),
    ] {
        let issue = issues.iter().find(|issue| issue["field"] == field).unwrap();
        assert_eq!(issue["kind"], "invalid_format");
        assert_eq!(issue["line_item_index"], line);
    }
}

#[test]
fn full_billing_references_and_language_less_notes_are_constructible() {
    use fatoora_ffi::invoice::ffi::OriginalInvoiceRef;
    let reference = ok(OriginalInvoiceRef::new(
        b"ORIGINAL",
        Some(b"uuid"),
        Some(b"2023-11-13"),
        Some(b"10:20:30"),
        Some(b"388"),
    ));
    for kind in [InvoiceTypeKind::Tax, InvoiceTypeKind::Prepayment] {
        let subtype = InvoiceSubType::Simplified;
        assert!(InvoiceBuilder::new_with_reference(kind, subtype, &reference, b"reason").is_err());
    }
    assert!(
        InvoiceBuilder::new_with_reference(
            InvoiceTypeKind::CreditNote,
            InvoiceSubType::Simplified,
            &reference,
            &[0xff]
        )
        .is_err()
    );
    for kind in [InvoiceTypeKind::CreditNote, InvoiceTypeKind::DebitNote] {
        let blank = ok(OriginalInvoiceRef::new(b" ", None, None, None, None));
        for b in [
            ok(InvoiceBuilder::new_with_reference(
                kind,
                InvoiceSubType::Simplified,
                &blank,
                b"reason",
            )),
            ok(InvoiceBuilder::new(
                kind,
                InvoiceSubType::Simplified,
                Some(b" "),
                None,
                None,
                Some(b"reason"),
            )),
        ] {
            let mut b = configured(b);
            ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
            let error = b.build().err().unwrap();
            assert!(written(|out| error.details_json(out)).contains("original_invoice_id"));
        }
    }
    for kind in [InvoiceTypeKind::CreditNote, InvoiceTypeKind::DebitNote] {
        for subtype in [InvoiceSubType::Standard, InvoiceSubType::Simplified] {
            let mut b = configured(ok(InvoiceBuilder::new_with_reference(
                kind,
                subtype,
                &reference,
                "تصحيح &".as_bytes(),
            )));
            assert!(b.add_note(None, &[0xff]).is_err());
            ok(b.add_note(Some(b"en"), b"old"));
            ok(b.add_note(None, "ملاحظة &".as_bytes()));
            ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
            let invoice = ok(b.build());
            assert!(b.add_note(None, b"consumed").is_err());
            let xml = written(|out| ok(invoice.xml(out)));
            let parsed = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
            let data = ok(parsed.data());
            assert_eq!(data.invoice_type_kind(), kind);
            assert_eq!(data.invoice_sub_type(), subtype);
            let restored = ok(data.original_invoice_ref()).unwrap();
            assert_eq!(data.notes_len(), 2);
            let note = ok(data.note_at(1));
            drop(parsed);
            drop(data);
            assert_eq!(
                optional_written(|out| restored.issue_time(out)).as_deref(),
                Some("10:20:30")
            );
            assert_eq!(
                optional_written(|out| restored.document_type_code(out)).as_deref(),
                Some("388")
            );
            assert_eq!(optional_written(|out| note.language_id(out)), None);
            assert_eq!(written(|out| ok(note.text(out))), "ملاحظة &");
        }
        let mut b = configured(ok(InvoiceBuilder::new_with_reference(
            kind,
            InvoiceSubType::Simplified,
            &reference,
            b"reason",
        )));
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
        ok(b.set_payment_instruction(b"different"));
        let invoice = ok(b.build());
        assert_eq!(
            optional_written(|out| ok(invoice.data()).payment_instruction(out)).as_deref(),
            Some("different")
        );
    }
}

#[test]
fn referenced_notes_accept_payment_means_without_legacy_code_setter() {
    use fatoora_ffi::invoice::ffi::{OriginalInvoiceRef, PaymentMeans};
    let reference = ok(OriginalInvoiceRef::new(b"ORIGINAL", None, None, None, None));
    for kind in [InvoiceTypeKind::CreditNote, InvoiceTypeKind::DebitNote] {
        let mut b = configured_without_payment_code(ok(InvoiceBuilder::new_with_reference(
            kind,
            InvoiceSubType::Simplified,
            &reference,
            b"correction reason",
        )));
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
        let payment = ok(PaymentMeans::new(b"30", Some(b"transfer")));
        ok(b.add_payment_means(&payment));
        let invoice = ok(b.build());
        let xml = written(|out| ok(invoice.xml(out)));
        let restored = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
        let data = ok(restored.data());
        assert_eq!(data.payment_means_len(), 1);
        assert_eq!(
            optional_written(|out| data.payment_instruction(out)).as_deref(),
            Some("correction reason")
        );
        assert!(xml.contains("transfer"));
        assert_eq!(written(|out| ok(data.payment_means_code(out))), "30");
    }
}

#[test]
fn a_late_payment_instruction_replaces_the_reason_and_no_payment_note() {
    use fatoora_ffi::invoice::ffi::{OriginalInvoiceRef, PaymentMeans};
    let reference = ok(OriginalInvoiceRef::new(b"ORIGINAL", None, None, None, None));
    let mut b = configured_without_payment_code(ok(InvoiceBuilder::new_with_reference(
        InvoiceTypeKind::CreditNote,
        InvoiceSubType::Simplified,
        &reference,
        b"first reason",
    )));
    ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
    let transfer = ok(PaymentMeans::new(b"30", Some(b"transfer")));
    ok(b.add_payment_means(&transfer));
    let cash = ok(PaymentMeans::new(b"10", Some(b"cash")));
    ok(b.add_payment_means(&cash));
    ok(b.set_payment_instruction(b"reason"));
    let data = ok(ok(b.build()).data());
    let cash = ok(data.payment_means(1));
    assert_eq!(cash.instruction_notes_len(), 2);
    assert_eq!(
        written(|out| ok(cash.instruction_note_at(0, out))),
        "reason"
    );
    let payment = ok(data.payment_means(0));
    assert_eq!(payment.instruction_notes_len(), 2);
    assert_eq!(
        written(|out| ok(payment.instruction_note_at(0, out))),
        "reason"
    );
    assert_eq!(
        written(|out| ok(payment.instruction_note_at(1, out))),
        "transfer"
    );
}

#[test]
fn repeated_adjustment_counts_preserve_owned_metadata_and_totals() {
    use fatoora_ffi::invoice::ffi::{AllowanceCharge, TaxExemption};
    for kind in [AdjustmentKind::Allowance, AdjustmentKind::Charge] {
        let exemption = ok(TaxExemption::new(
            Some(b"VATEX-SA-29"),
            Some("إعفاء &".as_bytes()),
        ));
        let original = ok(AllowanceCharge::new(
            kind,
            b"1",
            Some("رسوم &".as_bytes()),
            Some(b"95"),
            VatCategory::Exempt,
            b"0",
            &exemption,
        ));
        for count in [0, 1025, usize::MAX] {
            assert!(original.with_tax_category_count(count).is_err());
        }
        assert_eq!(
            ok(original.with_tax_category_count(1024)).tax_category_count(),
            1024
        );
        let repeated = ok(original.with_tax_category_count(3));
        assert_eq!(original.tax_category_count(), 1);
        assert_eq!(repeated.tax_category_count(), 3);
        let single = ok(repeated.with_tax_category_count(1));
        assert_eq!(repeated.tax_category_count(), 3);
        assert_eq!(single.tax_category_count(), 1);
        drop((original, exemption));
        let mut b = builder();
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"0", VatCategory::Exempt));
        ok(b.add_adjustment(&repeated));
        drop(repeated);
        let invoice = ok(b.build());
        let xml = written(|out| ok(invoice.xml(out)));
        let parsed = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
        assert_eq!(written(|out| ok(parsed.xml(out))), xml);
        let data = ok(parsed.data());
        let adjustment = ok(data.adjustment(0));
        drop((parsed, data));
        assert_eq!(adjustment.tax_category_count(), 3);
        assert_eq!(adjustment.kind(), kind);
        assert_eq!(
            optional_written(|out| adjustment.reason(out)).as_deref(),
            Some("رسوم &")
        );
        assert_eq!(
            optional_written(|out| adjustment.reason_code(out)).as_deref(),
            Some("95")
        );
        let tax = ok(adjustment.exemption());
        assert_eq!(
            optional_written(|out| tax.reason(out)).as_deref(),
            Some("إعفاء &")
        );
        assert_eq!(
            optional_written(|out| tax.reason_code(out)).as_deref(),
            Some("VATEX-SA-29")
        );
        assert_eq!(
            written(|out| ok(ok(invoice.totals()).payable_amount(out))),
            if kind == AdjustmentKind::Charge {
                "101"
            } else {
                "99"
            }
        );
    }
}

#[test]
fn imported_notes_do_not_invent_payment_instructions() {
    for kind in [InvoiceTypeKind::CreditNote, InvoiceTypeKind::DebitNote] {
        let mut b = configured(ok(InvoiceBuilder::new(
            kind,
            InvoiceSubType::Simplified,
            Some(b"ORIGINAL"),
            None,
            None,
            Some(b"reason"),
        )));
        ok(b.add_note(None, b"fallback"));
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
        let invoice = ok(b.build());
        let source = written(|out| ok(invoice.xml(out)));
        let xml = source.replace("<cbc:InstructionNote>reason</cbc:InstructionNote>", "");
        assert_ne!(xml, source);
        let imported = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
        assert!(optional_written(|out| ok(imported.data()).payment_instruction(out)).is_none());
        assert_eq!(
            optional_written(|out| ok(imported.data()).original_invoice_reason(out)).as_deref(),
            None
        );
        let regenerated = written(|out| ok(imported.xml(out)));
        assert!(!regenerated.contains("InstructionNote"));
        let second = ok(FinalizedInvoice::from_xml(regenerated.as_bytes()));
        assert!(optional_written(|out| ok(second.data()).payment_instruction(out)).is_none());
        assert_eq!(written(|out| ok(second.xml(out))), regenerated);
    }
}

#[test]
fn optional_builder_fields_survive_binding_snapshots_and_xml() {
    use fatoora_ffi::invoice::ffi::{
        Adjustment, LineItemBuilder, OriginalInvoiceRef, PaymentMeans, TaxExemption, VatBreakdown,
    };
    let exemption = ok(TaxExemption::new(None, None));
    let rebate = ok(Adjustment::percent_of(b"250", b"10"));
    assert!(rebate.with_reason(Some(&[0xff]), None).is_err());
    assert!(rebate.with_reason(None, Some(&[0xff])).is_err());
    let unchanged = ok(rebate.with_reason(None, None));
    assert!(optional_written(|out| unchanged.reason(out)).is_none());
    assert!(optional_written(|out| unchanged.reason_code(out)).is_none());
    let rebate = ok(rebate.supplied_amount(b"25"));
    let rebate = ok(rebate.with_reason(Some(b"rebate"), Some(b"95")));
    let freight = ok(Adjustment::amount(b"5"));
    let reference = ok(OriginalInvoiceRef::new(
        b"source",
        None,
        Some(b"2024-01-01"),
        Some(b"12:00:00Z"),
        Some(b"388"),
    ));
    let subtotal = ok(VatBreakdown::new(
        VatCategory::Standard,
        b"15",
        b"10",
        b"1.5",
        &exemption,
    ));
    let mut line = LineItemBuilder::new();
    assert!(line.set_invoiced_quantity(b"bad").is_err());
    ok(line.set_item_name(b"case"));
    ok(line.set_id(b"original"));
    ok(line.set_invoiced_quantity(b"30"));
    ok(line.set_invoiced_quantity_unit_code(b"PCE"));
    ok(line.set_item_net_price(b"100"));
    ok(line.set_item_gross_price(b"120"));
    ok(line.set_item_price_discount(b"20"));
    ok(line.set_item_price_base_quantity(b"12"));
    ok(line.set_item_price_base_quantity_unit_code(b"PCE"));
    ok(line.set_vat_category(VatCategory::Standard));
    ok(line.set_vat_rate(b"15"));
    ok(line.set_line_net_amount(b"230.01"));
    ok(line.set_line_vat_amount(b"34.50"));
    ok(line.set_line_amount_with_vat(b"264.51"));
    ok(line.set_exemption(&exemption));
    ok(line.set_item_seller_identifier(b"seller-sku", Some(b"OTH")));
    ok(line.set_item_buyer_identifier(b"buyer-sku", None));
    ok(line.set_item_standard_identifier(b"standard-sku", Some(b"0160")));
    ok(line.add_allowance(&rebate));
    ok(line.add_charge(&freight));
    ok(line.add_document_reference(&reference));
    ok(line.add_tax_subtotal(&subtotal));
    let item = ok(line.build());
    assert!(line.build().is_err());
    assert!(line.set_item_name(b"used").is_err());
    let mut b = builder();
    ok(b.add_item(&item));
    let allowance = ok(Adjustment::percent_of(b"230", b"10"));
    let charge = ok(Adjustment::amount(b"2"));
    let breakdown = ok(VatBreakdown::new(
        VatCategory::Standard,
        b"15",
        b"209.01",
        b"31.36",
        &exemption,
    ));
    ok(b.add_allowance(&allowance, VatCategory::Standard, b"15", &exemption));
    ok(b.add_charge(&charge, VatCategory::Standard, b"15", &exemption));
    ok(b.add_vat_breakdown(&breakdown));
    ok(b.set_purchase_order_id(b"PO"));
    ok(b.set_contract_id(b"CON"));
    ok(b.add_billing_reference(&reference));
    ok(b.add_note(Some(b"en"), b"one"));
    ok(b.add_note(None, b"two"));
    ok(b.add_seller_identifier(b"seller-id", Some(b"OTH")));
    ok(b.set_buyer_without_address(b"buyer", None, None, None));
    ok(b.add_buyer_identifier(b"buyer-id", None));
    let payment = ok(PaymentMeans::new(b"30", Some(b"first")));
    let payment = ok(payment.with_instruction_note(b"second"));
    let payment = ok(payment.with_account(Some(b"bank"), Some(b"net 30")));
    ok(b.add_payment_means(&payment));
    let invoice = ok(b.build());
    let xml = written(|out| ok(invoice.xml(out)));
    let imported = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    let data = ok(imported.data());
    drop((
        invoice, imported, item, payment, reference, rebate, freight, b,
    ));
    assert_eq!(written(|out| ok(data.issue_date(out))), "2024-01-01");
    assert_eq!(written(|out| ok(data.issue_time(out))), "12:30:00Z");
    assert_eq!(
        optional_written(|out| data.purchase_order_id(out)).as_deref(),
        Some("PO")
    );
    assert_eq!(
        optional_written(|out| data.contract_id(out)).as_deref(),
        Some("CON")
    );
    assert_eq!(data.billing_references_len(), 1);
    assert_eq!(
        written(|out| ok(ok(data.billing_reference(0)).id(out))),
        "source"
    );
    assert!(data.billing_reference(1).is_err());
    assert_eq!(data.notes_len(), 2);
    assert_eq!(written(|out| ok(ok(data.note_at(1)).text(out))), "two");
    assert!(data.note_at(2).is_err());
    let buyer = ok(data.buyer()).unwrap();
    assert!(ok(buyer.address()).is_none());
    assert_eq!(buyer.identifiers_len(), 1);
    assert_eq!(
        written(|out| ok(ok(buyer.identifier(0)).value(out))),
        "buyer-id"
    );
    assert!(buyer.identifier(1).is_err());
    assert!(ok(data.seller()).identifiers_len() >= 1);
    assert_eq!(data.payment_means_len(), 2);
    let payment = ok(data.payment_means(1));
    assert_eq!(written(|out| ok(payment.code(out))), "30");
    assert_eq!(
        optional_written(|out| payment.instruction_note(out)).as_deref(),
        Some("first")
    );
    assert_eq!(payment.instruction_notes_len(), 2);
    assert_eq!(
        written(|out| ok(payment.instruction_note_at(1, out))),
        "second"
    );
    let mut missing = Ok(());
    written(|out| missing = payment.instruction_note_at(2, out));
    assert!(missing.is_err());
    assert!(data.payment_means(2).is_err());
    assert!(payment.has_account());
    assert_eq!(
        optional_written(|out| payment.account_identifier(out)).as_deref(),
        Some("bank")
    );
    assert_eq!(
        optional_written(|out| payment.payment_terms(out)).as_deref(),
        Some("net 30")
    );
    let item = ok(data.line_item(0));
    assert_eq!(
        optional_written(|out| item.item_gross_price(out)).as_deref(),
        Some("120")
    );
    assert_eq!(
        optional_written(|out| item.item_price_discount(out)).as_deref(),
        Some("20")
    );
    assert_eq!(
        optional_written(|out| item.item_price_base_quantity(out)).as_deref(),
        Some("12")
    );
    assert_eq!(
        optional_written(|out| item.item_price_base_quantity_unit_code(out)).as_deref(),
        Some("PCE")
    );
    for (identifier, expected) in [
        (item.item_seller_identifier(), "seller-sku"),
        (item.item_buyer_identifier(), "buyer-sku"),
        (item.item_standard_identifier(), "standard-sku"),
    ] {
        assert_eq!(
            written(|out| ok(ok(identifier).unwrap().value(out))),
            expected
        );
    }
    assert_eq!(item.adjustments_len(), 2);
    assert_eq!(ok(item.adjustment_kind(0)), AdjustmentKind::Allowance);
    assert_eq!(ok(item.adjustment_kind(1)), AdjustmentKind::Charge);
    assert!(item.adjustment_kind(2).is_err());
    assert!(item.adjustment(2).is_err());
    let a = ok(item.adjustment(0));
    assert_eq!(written(|out| ok(a.value(out))), "25");
    assert_eq!(
        optional_written(|out| a.base_amount(out)).as_deref(),
        Some("250")
    );
    assert_eq!(
        optional_written(|out| a.percentage(out)).as_deref(),
        Some("10")
    );
    assert_eq!(
        optional_written(|out| a.reason(out)).as_deref(),
        Some("rebate")
    );
    assert_eq!(
        optional_written(|out| a.reason_code(out)).as_deref(),
        Some("95")
    );
    let a = ok(data.adjustment(0));
    assert_eq!(
        optional_written(|out| a.base_amount(out)).as_deref(),
        Some("230")
    );
    assert_eq!(
        optional_written(|out| a.percentage(out)).as_deref(),
        Some("10")
    );
    assert!(a.has_vat_rate());
    assert!(a.omit_vat_rate().is_err());
    let copy = ok(a.with_tax_category_count(3));
    let copy = ok(copy.with_percentage(b"230", b"10"));
    assert_eq!(copy.tax_category_count(), 3);
    assert!(copy.with_percentage(b"230", b"20").is_err());
    assert_eq!(a.tax_category_count(), 1);
}

#[test]
fn optional_adjustments_and_party_metadata_preserve_absence() {
    use fatoora_ffi::invoice::ffi::{
        Adjustment, AllowanceCharge, LineItemBuilder, PaymentMeans, TaxExemption,
    };
    let exemption = ok(TaxExemption::new(None, None));
    let a = ok(AllowanceCharge::new(
        AdjustmentKind::Charge,
        b"10",
        None,
        None,
        VatCategory::OutOfScope,
        b"0",
        &exemption,
    ));
    let a = ok(a.with_percentage(b"100", b"10"));
    let a = ok(a.with_tax_category_count(2));
    let a = ok(a.omit_vat_rate());
    assert!(!a.has_vat_rate());
    let mut b = builder();
    let address = ok(Address::new(
        b"SA", b"Riyadh", b"Street", b"1234", b"12222", None, None, None,
    ));
    assert!(optional_written(|out| address.province(out)).is_none());
    let address = ok(address.with_province(b"Riyadh Province"));
    ok(b.set_seller(b"Seller", &address, b"399999999900003", None, None));
    ok(b.set_buyer_without_address(
        b"Buyer",
        Some(b"399999999900003"),
        Some(b"buyer-id"),
        Some(b"OTH"),
    ));
    ok(b.add_adjustment(&a));
    ok(b.add_line_item(b"item", b"1", b"PCE", b"100", b"0", VatCategory::OutOfScope));
    let bare = ok(PaymentMeans::new(b"30", None));
    assert!(!bare.has_account());
    assert!(optional_written(|out| bare.instruction_note(out)).is_none());
    assert!(optional_written(|out| bare.account_identifier(out)).is_none());
    assert!(optional_written(|out| bare.payment_terms(out)).is_none());
    ok(b.add_payment_means(&bare));
    let xml = written(|out| ok(ok(b.build()).xml(out)));
    let parsed = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    let data = ok(parsed.data());
    assert_eq!(written(|out| ok(parsed.xml(out))), xml);
    let restored = ok(data.adjustment(0));
    assert!(!restored.has_vat_rate());
    assert_eq!(restored.tax_category_count(), 2);
    assert_eq!(
        optional_written(|out| restored.base_amount(out)).as_deref(),
        Some("100")
    );
    let address = ok(ok(data.seller()).address()).unwrap();
    assert_eq!(
        optional_written(|out| address.province(out)).as_deref(),
        Some("Riyadh Province")
    );
    let flat = ok(Adjustment::amount(b"1"));
    assert!(optional_written(|out| flat.base_amount(out)).is_none());
    assert!(optional_written(|out| flat.percentage(out)).is_none());
    assert!(optional_written(|out| flat.reason(out)).is_none());
    assert!(optional_written(|out| flat.reason_code(out)).is_none());
    assert!(Adjustment::amount(b"NaN").is_err());
    let mut missing = LineItemBuilder::new();
    assert!(missing.build().is_err());
    assert!(missing.set_item_net_price(b"1").is_err());
    assert!(missing.build().is_err());
}

#[test]
fn tax_presence_crosses_binding_snapshots_without_hiding_amounts() {
    use fatoora_ffi::invoice::ffi::{LineItemBuilder, TaxExemption, VatBreakdown};
    let exemption = ok(TaxExemption::new(None, None));
    let subtotal = ok(VatBreakdown::new(
        VatCategory::OutOfScope,
        b"0",
        b"100",
        b"0",
        &exemption,
    ));
    assert!(subtotal.has_vat_rate());
    let subtotal = ok(subtotal.omit_vat_rate());
    assert!(!subtotal.has_vat_rate());
    let standard = ok(VatBreakdown::new(
        VatCategory::Standard,
        b"15",
        b"100",
        b"15",
        &exemption,
    ));
    assert!(standard.omit_vat_rate().is_err());
    for (tax, gross) in [(false, false), (true, false), (true, true)] {
        let mut line = LineItemBuilder::new();
        ok(line.set_item_name(b"item"));
        ok(line.set_invoiced_quantity(b"1"));
        ok(line.set_item_net_price(b"100"));
        ok(line.set_vat_category(VatCategory::OutOfScope));
        ok(line.set_tax_total_present(tax));
        ok(line.set_gross_amount_present(gross));
        if tax {
            ok(line.add_tax_subtotal(&subtotal));
        }
        let item = ok(line.build());
        assert!(!item.has_vat_rate());
        assert_eq!(item.has_tax_total(), tax);
        assert_eq!(item.has_gross_amount(), gross);
        // Issue 201: the amount with VAT, as the XML states it, and nothing without one.
        let mut stated = None;
        let amount = written(|out| stated = item.gross_amount(out));
        assert_eq!(
            (stated.is_some(), amount.as_str()),
            (gross, if gross { "100" } else { "" })
        );
        let mut b = builder();
        ok(b.add_item(&item));
        let invoice = ok(b.build());
        let xml = written(|out| ok(invoice.xml(out)));
        let restored = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
        let item = ok(ok(restored.data()).line_item(0));
        assert!(!item.has_vat_rate());
        assert_eq!(item.has_tax_total(), tax);
        assert_eq!(item.has_gross_amount(), gross);
        if tax {
            assert!(!ok(item.tax_subtotal(0)).has_vat_rate());
        }
        assert!(line.set_tax_total_present(true).is_err());
        assert!(line.set_gross_amount_present(true).is_err());
    }
}

#[test]
fn invoice_flag_bits_match_core_flags_and_build_a_mask() {
    use fatoora_core::invoice::InvoiceFlags;
    use fatoora_ffi::invoice::ffi::InvoiceFlag;
    for (flag, core) in [
        (InvoiceFlag::ThirdParty, InvoiceFlags::THIRD_PARTY),
        (InvoiceFlag::Nominal, InvoiceFlags::NOMINAL),
        (InvoiceFlag::Export, InvoiceFlags::EXPORT),
        (InvoiceFlag::Summary, InvoiceFlags::SUMMARY),
        (InvoiceFlag::SelfBilled, InvoiceFlags::SELF_BILLED),
    ] {
        assert_eq!(flag.bit(), core.bits());
    }
    let mut b = builder();
    ok(b.set_flags(InvoiceFlag::ThirdParty.bit() | InvoiceFlag::Export.bit()));
    ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
    let data = ok(ok(b.build()).data());
    assert_eq!(data.flags(), 0b00101);
}

#[test]
fn the_issue_time_reads_back_as_text_that_the_builder_takes() {
    let build = |text: &str| {
        let mut b = builder();
        ok(b.add_line_item(b"Item", b"2", b"PCE", b"50", b"15", VatCategory::Standard));
        ok(b.set_issue_datetime(text.as_bytes()));
        ok(ok(b.build()).data())
    };
    for (text, date, time, read) in [
        (
            "2026-03-01T00:30:00",
            "2026-03-01",
            "00:30:00",
            "2026-03-01T00:30:00+03:00",
        ),
        (
            "2026-02-28T21:30:00Z",
            "2026-02-28",
            "21:30:00Z",
            "2026-02-28T21:30:00Z",
        ),
    ] {
        let first = build(text);
        let text = written(|out| ok(first.issue_datetime(out)));
        assert_eq!(text, read);
        for data in [first, build(&text)] {
            assert_eq!(written(|out| ok(data.issue_date(out))), date);
            assert_eq!(written(|out| ok(data.issue_time(out))), time);
        }
    }
    let other = builder().set_issue_datetime(b"2026-03-01T00:30:00+02:00");
    assert!(other.is_err());
}

#[test]
fn a_line_without_vat_refuses_a_vat_amount_but_a_read_one_can_be_added() {
    use fatoora_ffi::invoice::ffi::{InvoiceLineItem, LineItemBuilder};
    let mut line = LineItemBuilder::new();
    ok(line.set_item_name(b"Item"));
    ok(line.set_invoiced_quantity(b"1"));
    ok(line.set_item_net_price(b"100"));
    ok(line.set_vat_category(VatCategory::Zero));
    ok(line.set_vat_rate(b"0"));
    ok(line.set_line_vat_amount(b"5"));
    let error = line.build().err().unwrap();
    let details: serde_json::Value =
        serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
    let issue = serde_json::json!({
        "field": "line_item_vat_amount", "kind": "mismatch", "line_item_index": null,
        "supplied": "5", "expected": "0",
    });
    assert_eq!(details["issues"], serde_json::json!([issue]));

    let item = ok(InvoiceLineItem::new(
        b"Item",
        b"1",
        b"PCE",
        b"100",
        b"0",
        VatCategory::Zero,
    ));
    let mut json: serde_json::Value =
        serde_json::from_str(&written(|out| ok(item.to_json(out)))).unwrap();
    json["vat_amount"] = "5".into();
    // The copies of C#, Kotlin, Java and Dart come back through this JSON.
    let stored = ok(InvoiceLineItem::from_json(json.to_string().as_bytes()));
    let mut b = builder();
    ok(b.add_item(&stored));
    let xml = written(|out| ok(ok(b.build()).xml(out)));
    let read = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    let item = ok(ok(read.data()).line_item(0));
    let mut b = builder();
    ok(b.add_item(&item));
    let copy = ok(b.build());
    let item = ok(ok(copy.data()).line_item(0));
    assert_eq!(written(|out| ok(item.vat_amount(out))), "5");
    assert_eq!(written(|out| ok(ok(copy.totals()).tax_amount(out))), "0");
}

#[test]
fn a_prepayment_line_with_wrong_vat_loads_but_is_refused_in_a_new_invoice() {
    use fatoora_ffi::invoice::ffi::{
        InvoiceLineItem, OriginalInvoiceRef, TaxExemption, VatBreakdown,
    };
    let none = ok(TaxExemption::new(None, None));
    let reference = ok(OriginalInvoiceRef::new(b"PRE-1001", None, None, None, None));
    let paid = |tax: &[u8]| {
        ok(VatBreakdown::new(
            VatCategory::Standard,
            b"15",
            b"50",
            tax,
            &none,
        ))
    };
    let build = |line: &InvoiceLineItem| {
        let mut b = builder();
        ok(b.add_line_item(b"Item", b"1", b"PCE", b"100", b"15", VatCategory::Standard));
        ok(b.add_item(line));
        b.build()
    };
    let refused = |line: &InvoiceLineItem| {
        let error = build(line).err().unwrap();
        let details: serde_json::Value =
            serde_json::from_str(&written(|out| error.details_json(out))).unwrap();
        let issue = serde_json::json!({
            "field": "vat_breakdown_tax_amount", "kind": "mismatch", "line_item_index": 1,
            "supplied": "1", "expected": "7.5",
        });
        assert_eq!(details["issues"], serde_json::json!([issue]));
    };
    let line = |tax| {
        ok(InvoiceLineItem::prepayment(
            b"Advance",
            &reference,
            &paid(tax),
        ))
    };
    refused(&line(b"1"));

    let mut xml = written(|out| ok(ok(build(&line(b"7.5"))).xml(out)));
    for (before, after) in [(">7.50<", ">1.00<"), (">57.50<", ">51.00<")] {
        assert!(xml.contains(before));
        xml = xml.replacen(before, after, 1);
    }
    let payable = |value| format!("<cbc:PayableAmount currencyID=\"SAR\">{value}<");
    xml = xml.replace(&payable("57.50"), &payable("64.00"));
    let read = ok(FinalizedInvoice::from_xml(xml.as_bytes()));
    let line = ok(ok(read.data()).line_item(1));
    refused(&line);
    // The copies of C#, Kotlin, Java and Dart come back through this JSON.
    let json = written(|out| ok(line.to_json(out)));
    let stored = ok(InvoiceLineItem::from_json(json.as_bytes()));
    refused(&stored);
}
