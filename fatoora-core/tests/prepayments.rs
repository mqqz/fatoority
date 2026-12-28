//! Prepayment lines, and the prepaid amount that is added up from them.
mod common;
use fatoora_core::invoice::validation::{
    Validator, ZatcaStage, ZatcaStageStatus, ZatcaValidationOptions,
};
use fatoora_core::{Decimal, invoice::*};

fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

fn exemption(category: VatCategory) -> TaxExemption {
    let (code, reason) = match category {
        VatCategory::Standard => return TaxExemption::default(),
        VatCategory::Zero => ("VATEX-SA-35", "Medicines and medical equipment"),
        VatCategory::Exempt => (
            "VATEX-SA-30",
            "Real estate transactions mentioned in Article 30 of the VAT Regulations",
        ),
        VatCategory::OutOfScope => ("VATEX-SA-OOS", "Reason is free text"),
    };
    TaxExemption::default()
        .with_reason_code(code)
        .with_reason(reason)
}

fn rate(category: VatCategory) -> Decimal {
    d(if category == VatCategory::Standard {
        "15"
    } else {
        "0"
    })
}

fn sale(category: VatCategory) -> LineItem {
    LineItem::new("Item", d("2"), "PCE", d("50"), rate(category), category).unwrap()
}

fn paid(category: VatCategory, taxable: &str, tax: &str) -> VatBreakdown {
    VatBreakdown::new(category, rate(category), d(taxable), d(tax))
        .unwrap()
        .with_exemption(exemption(category))
}

fn builder(sales: &[VatCategory]) -> InvoiceBuilder {
    let source = common::complex_standard_invoice();
    let builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Standard))
        .id("INV-1002")
        .uuid(source.data().uuid().clone())
        .issue_datetime("2026-10-26T09:00:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .chain_position(ChainPosition::first())
        .seller(source.data().seller().clone())
        .buyer(source.data().buyer().unwrap().clone())
        .payment_means(PaymentMeans::new("10"))
        .delivery(Delivery::default().with_actual_date("2026-10-26".parse().unwrap()));
    sales.iter().fold(builder, |b, &category| {
        let b = b.line_item(sale(category));
        if category == VatCategory::Standard {
            b
        } else {
            b.tax_exemption(category, d("0"), exemption(category))
        }
    })
}
fn reference(id: &str) -> OriginalInvoiceRef {
    OriginalInvoiceRef::new(id)
        .with_issue_date("2026-10-25".parse().unwrap())
        .with_issue_time(InvoiceTime::parse("09:00:00").unwrap())
}

fn advance(id: &str, paid: VatBreakdown) -> LineItem {
    LineItem::prepayment("Advance payment", reference(id), paid).unwrap()
}

fn amounts(invoice: &FinalizedInvoice) -> (Decimal, Decimal) {
    let totals = invoice.totals();
    (totals.prepaid_amount(), totals.payable_amount())
}

/// Builds the invoice, reads it back from its XML and runs the local ZATCA check on it.
/// Returns the codes of ZATCA's rules that it breaks, warnings included.
fn check(builder: InvoiceBuilder) -> (FinalizedInvoice, Vec<String>) {
    let invoice = builder.build().unwrap();
    let parsed = FinalizedInvoice::from_xml(&invoice.to_xml().unwrap()).unwrap();
    assert_eq!(parsed, invoice);
    let signed = invoice.clone().sign(&common::fixture_signer()).unwrap();
    let options = ZatcaValidationOptions {
        evaluated_at: Some("2026-10-26T12:00:00+03:00".parse().unwrap()),
        ..ZatcaValidationOptions::default()
    };
    let report = Validator::new()
        .validate_zatca(signed.xml(), &options)
        .unwrap();
    let stages = [ZatcaStage::Xsd, ZatcaStage::Cen, ZatcaStage::Ksa];
    let codes = report
        .stages
        .iter()
        .filter(|stage| stages.contains(&stage.stage))
        .inspect(|stage| assert_eq!(stage.status, ZatcaStageStatus::Completed))
        .flat_map(|stage| &stage.findings)
        .map(|finding| finding.finding.code.to_string())
        .collect();
    (invoice, codes)
}

fn mismatch(error: InvoiceError) -> (InvoiceField, Option<String>, Option<String>) {
    let InvoiceError::Validation(error) = error else {
        panic!("expected a validation error, got {error}");
    };
    let issue = &error.issues()[0];
    assert_eq!(issue.kind(), ValidationKind::Mismatch);
    let text = |value: Option<Decimal>| value.map(|v| v.to_string());
    (
        issue.field(),
        text(issue.supplied()),
        text(issue.expected()),
    )
}

#[test]
fn the_line_is_the_one_that_was_written_by_hand() {
    let by_hand = LineItem::builder()
        .item_name("Advance payment")
        .invoiced_quantity(d("0"))
        .invoiced_quantity_unit_code("PCE")
        .item_net_price(d("0"))
        .vat_category(VatCategory::Standard)
        .vat_rate(d("15"))
        .document_reference(reference("PRE-1001").with_document_type_code("386"))
        .tax_subtotal(paid(VatCategory::Standard, "20", "3"))
        .build()
        .unwrap();
    assert_eq!(
        advance("PRE-1001", paid(VatCategory::Standard, "20", "3")),
        by_hand
    );
    // The code is always the one of an advance invoice.
    let other_code = LineItem::prepayment(
        "Advance payment",
        reference("PRE-1001").with_document_type_code("388"),
        paid(VatCategory::Standard, "20", "3"),
    );
    assert_eq!(other_code.unwrap(), by_hand);
}

#[test]
fn a_line_without_a_description_or_with_a_wrong_rate_is_refused() {
    let standard = paid(VatCategory::Standard, "20", "3");
    let zero = VatBreakdown::new(VatCategory::Zero, d("15"), d("20"), d("3")).unwrap();
    for (description, paid, field) in [
        (" ", standard, InvoiceField::LineItemDescription),
        ("Advance", zero, InvoiceField::LineItemVatRate),
    ] {
        let error = LineItem::prepayment(description, reference("PRE-1001"), paid).unwrap_err();
        let InvoiceError::Validation(error) = error else {
            panic!("expected a validation error, got {error}");
        };
        assert_eq!(error.issues()[0].field(), field);
    }
}

#[test]
fn one_and_two_advances_are_added_up() {
    let (invoice, codes) = check(
        builder(&[VatCategory::Standard])
            .line_item(advance("PRE-1001", paid(VatCategory::Standard, "20", "3"))),
    );
    assert_eq!(amounts(&invoice), (d("23"), d("92")));
    assert_eq!(invoice.totals().tax_amount(), d("15"));
    assert_eq!(codes, [""; 0]);

    let (invoice, codes) = check(
        builder(&[VatCategory::Standard])
            .line_item(advance("PRE-1001", paid(VatCategory::Standard, "20", "3")))
            .line_item(advance(
                "PRE-1002",
                paid(VatCategory::Standard, "10.10", "1.52"),
            )),
    );
    assert_eq!(amounts(&invoice), (d("34.62"), d("80.38")));
    assert_eq!(codes, [""; 0]);
}

#[test]
fn an_advance_can_have_mixed_vat() {
    use VatCategory::*;
    for (first, second) in [
        (paid(Standard, "20", "3"), paid(Zero, "10", "0")),
        (paid(Zero, "10", "0"), paid(Standard, "20", "3")),
    ] {
        let category = first.category();
        let line = advance("PRE-1001", first).tax_subtotal(second);
        assert_eq!(line.vat_category(), category);
        let (invoice, codes) = check(builder(&[Standard, Zero]).line_item(line));
        assert_eq!(amounts(&invoice), (d("33"), d("182")));
        assert_eq!(codes, [""; 0]);
    }
    // The first one is the category of the line, which must be one that the invoice sells.
    for (first, second, expected) in [
        (paid(Standard, "20", "3"), paid(Zero, "10", "0"), vec![]),
        (
            paid(Zero, "10", "0"),
            paid(Standard, "20", "3"),
            vec!["BR-Z-01"],
        ),
    ] {
        let line = advance("PRE-1001", first).tax_subtotal(second);
        let (invoice, codes) = check(builder(&[Standard]).line_item(line));
        assert_eq!(amounts(&invoice), (d("33"), d("82")));
        assert_eq!(codes, expected);
    }
}

#[test]
fn every_category_can_be_paid_in_advance() {
    use VatCategory::*;
    for category in [Zero, Exempt, OutOfScope] {
        let line = advance("PRE-1001", paid(category, "20", "0"));
        let (invoice, codes) = check(builder(&[category]).line_item(line));
        assert_eq!(amounts(&invoice), (d("20"), d("80")));
        assert_eq!(codes, [""; 0], "{category:?}");
    }
    // The XML of the advance invoice can leave out this rate, but a prepayment line must state it.
    let omitted = paid(OutOfScope, "20", "0").omit_vat_rate().unwrap();
    let line = advance("PRE-1001", omitted);
    assert_eq!(line, advance("PRE-1001", paid(OutOfScope, "20", "0")));
    let (_, codes) = check(builder(&[OutOfScope]).line_item(line));
    assert_eq!(codes, [""; 0]);
}

#[test]
fn a_total_that_is_given_is_checked_exactly() {
    let invoice = || {
        builder(&[VatCategory::Standard])
            .line_item(advance("PRE-1001", paid(VatCategory::Standard, "20", "3")))
    };
    let stated = invoice().prepaid_amount(d("23")).build().unwrap();
    assert_eq!(stated.totals(), invoice().build().unwrap().totals());
    for wrong in ["0", "22.99", "23.01"] {
        let error = invoice().prepaid_amount(d(wrong)).build().unwrap_err();
        assert_eq!(
            mismatch(error),
            (
                InvoiceField::PrepaidAmount,
                Some(wrong.into()),
                Some("23".into())
            )
        );
    }
}

#[test]
fn without_prepayment_lines_the_amount_is_the_one_that_is_given() {
    let sale = || builder(&[VatCategory::Standard]);
    assert_eq!(amounts(&sale().build().unwrap()), (d("0"), d("115")));
    let stated = sale().prepaid_amount(d("15")).build().unwrap();
    assert_eq!(amounts(&stated), (d("15"), d("100")));
}

/// XML is checked, not completed: an amount that it leaves out is zero, as before.
#[test]
fn imported_xml_must_state_the_prepaid_amount() {
    let invoice = builder(&[VatCategory::Standard])
        .line_item(advance("PRE-1001", paid(VatCategory::Standard, "20", "3")))
        .build()
        .unwrap();
    let xml = invoice.to_xml().unwrap();
    let element = "<cbc:PrepaidAmount currencyID=\"SAR\">23.00</cbc:PrepaidAmount>";
    assert!(xml.contains(element));
    for replacement in ["", &element.replace("23.00", "0.00")] {
        assert!(FinalizedInvoice::from_xml(&xml.replace(element, replacement)).is_err());
    }
}
