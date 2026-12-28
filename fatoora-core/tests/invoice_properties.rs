//! Generated financial cases use integer cents as the independent oracle.
mod common;
use fatoora_core::Decimal;
use fatoora_core::invoice::{
    Adjustment, DocumentAdjustment, FinalizedInvoice, InvoiceBuilder, InvoiceNote, InvoiceSubType,
    InvoiceType, LineItem, OriginalInvoiceRef, VatCategory,
};
use proptest::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
struct Line {
    // Quantity thousandths, price ten-thousandths. Keep products within i128.
    quantity: i128,
    price: i128,
    group: u8,
}
fn category(group: u8) -> VatCategory {
    match group {
        0 | 4 => VatCategory::Standard,
        1 => VatCategory::Zero,
        2 => VatCategory::Exempt,
        3 => VatCategory::OutOfScope,
        _ => unreachable!(),
    }
}
fn rate(group: u8) -> i128 {
    match group {
        0 => 15,
        4 => 5,
        _ => 0,
    }
}
fn decimal(value: i128, scale: u32) -> Decimal {
    let digits = format!("{:0width$}", value.abs(), width = scale as usize + 1);
    let at = digits.len() - scale as usize;
    let sign = if value < 0 { "-" } else { "" };
    format!("{sign}{}.{}", &digits[..at], &digits[at..])
        .parse()
        .unwrap()
}
fn net(line: &Line) -> i128 {
    (line.quantity * line.price + 50_000) / 100_000
}
fn lines() -> impl Strategy<Value = Vec<Line>> {
    prop::collection::vec(
        (
            1i128..=100_000,
            prop_oneof![Just(0), Just(50), Just(3333), 0i128..=1_000_000],
            0u8..5,
        )
            .prop_map(|(quantity, price, group)| Line {
                quantity,
                price,
                group,
            }),
        1..9,
    )
}
fn groups(lines: &[Line]) -> BTreeMap<u8, i128> {
    let mut groups = BTreeMap::new();
    for line in lines {
        *groups.entry(line.group).or_default() += net(line);
    }
    groups
}
fn adjustments(lines: &[Line], percent: u8, charge: i128) -> (i128, i128) {
    let groups = groups(lines);
    // The public builder cannot select between two standard rates. Those cases
    // still exercise mixed-rate totals; adjustments use unambiguous groups.
    if category(lines[0].group) == VatCategory::Standard
        && groups.contains_key(&0)
        && groups.contains_key(&4)
    {
        return (0, 0);
    }
    (groups[&lines[0].group] * i128::from(percent) / 100, charge)
}
fn build(
    lines: &[Line],
    discount: i128,
    charge: i128,
    selected: u8,
    text: &str,
) -> FinalizedInvoice {
    let template = common::dummy_finalized_invoice();
    let original = template.data().seller().address().unwrap();
    let mut address = fatoora_core::invoice::Address::new(
        original.country_code().clone(),
        text,
        text,
        original.building_number(),
        original.postal_code(),
    )
    .with_district(text)
    .with_additional_street(text);
    if let Some(province) = original.province() {
        address = address.with_province(province);
    }
    if let Some(number) = original.additional_number() {
        address = address.with_additional_number(number);
    }
    let seller = fatoora_core::invoice::Seller::new(
        text.to_owned(),
        address,
        "399999999900003".parse().unwrap(),
        None,
    );
    let mut builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("PROPERTY-1")
        .uuid("property-uuid".parse().unwrap())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash("hash".parse().unwrap())
        .invoice_counter(42)
        .seller(seller)
        .payment_means(fatoora_core::invoice::PaymentMeans::new("10"))
        .payment_instruction(text)
        .billing_reference(OriginalInvoiceRef::new("ORIGINAL"))
        .note(InvoiceNote::new("ar", text));
    let vat_rate = Decimal::from(rate(selected) as i64);
    let entry = |amount| {
        DocumentAdjustment::new(
            Adjustment::amount(decimal(amount, 2)),
            category(selected),
            vat_rate,
        )
        .with_reason(text)
    };
    // The reason is always present, so an allowance is always emitted, as the
    // former aggregate setters did.
    builder = builder.allowance(entry(discount));
    if charge != 0 {
        builder = builder.charge(entry(charge));
    }
    for line in lines {
        builder = builder.line_item(
            LineItem::new(
                text,
                decimal(line.quantity, 3),
                "PCE",
                decimal(line.price, 4),
                Decimal::from(rate(line.group) as i64),
                category(line.group),
            )
            .unwrap(),
        );
    }
    builder.build().unwrap()
}
proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    #[test]
    fn property_invoice_totals_match_grouped_integer_oracle(lines in lines(), percent in 0u8..=100, charge in 0i128..=10_000) {
        let (discount, charge) = adjustments(&lines, percent, charge);
        let invoice = build(&lines, discount, charge, lines[0].group, "Item");
        let mut expected_groups = groups(&lines);
        *expected_groups.get_mut(&lines[0].group).unwrap() += charge - discount;
        let line_extension: i128 = lines.iter().map(net).sum();
        let tax: i128 = expected_groups.iter().map(|(group, base)| (base * rate(*group) + 50) / 100).sum();
        prop_assert_eq!(invoice.totals().line_extension(), decimal(line_extension, 2));
        prop_assert_eq!(invoice.totals().taxable_amount(), decimal(line_extension - discount + charge, 2));
        prop_assert_eq!(invoice.totals().tax_amount(), decimal(tax, 2));
        prop_assert_eq!(invoice.totals().payable_amount(), decimal(line_extension - discount + charge + tax, 2));
        prop_assert_eq!(invoice.totals().vat_breakdown().len(), expected_groups.len());
        for (group, base) in &expected_groups {
            let actual = invoice.totals().vat_breakdown().iter().find(|g| g.category() == category(*group) && g.rate() == Decimal::from(rate(*group) as i64)).unwrap();
            prop_assert_eq!(actual.taxable_amount(), decimal(*base, 2));
            prop_assert_eq!(actual.tax_amount(), decimal((base * rate(*group) + 50) / 100, 2));
        }
        for (source, actual) in lines.iter().zip(invoice.data().line_items()) {
            prop_assert_eq!(actual.total_amount(), decimal(net(source), 2));
            prop_assert_eq!(actual.vat_amount(), decimal((net(source) * rate(source.group) + 50) / 100, 2));
        }
        let reversed: Vec<_> = lines.iter().rev().cloned().collect();
        let reordered = build(&reversed, discount, charge, lines[0].group, "Item");
        prop_assert_eq!(reordered.totals().payable_amount(), invoice.totals().payable_amount());
        prop_assert_eq!(reordered.totals().tax_amount(), invoice.totals().tax_amount());
    }
}

fn set_amount(xml: &mut String, field: &str, cents: i128) {
    let doc = roxmltree::Document::parse(xml).unwrap();
    let monetary = doc
        .root_element()
        .children()
        .find(|node| {
            node.tag_name().namespace()
                == Some("urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2")
                && node.tag_name().name() == "LegalMonetaryTotal"
        })
        .unwrap();
    let nodes: Vec<_> = monetary
        .children()
        .filter(|node| {
            node.tag_name().namespace()
                == Some("urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2")
                && node.tag_name().name() == field
        })
        .collect();
    assert_eq!(nodes.len(), 1);
    let range = nodes[0].range();
    let raw = &xml[range.clone()];
    let content = range.start + raw.find('>').unwrap() + 1..range.start + raw.rfind("</").unwrap();
    xml.replace_range(content, &decimal(cents, 2).to_string());
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    #[test]
    fn property_imported_payable_equation_rejects_one_cent_tampering(price in 0i128..=1_000_000, paid_percent in 0i128..=100, rounding in -99i128..=99) {
        let lines = [Line { quantity: 1000, price, group: 0 }];
        let invoice = build(&lines, 0, 0, 0, "Item");
        let net = net(&lines[0]);
        let inclusive = net + (net * 15 + 50) / 100;
        let prepaid = inclusive * paid_percent / 100;
        let payable = inclusive - prepaid + rounding;
        let mut xml = invoice.to_xml().unwrap();
        for (field, cents) in [("PrepaidAmount", prepaid), ("PayableRoundingAmount", rounding), ("PayableAmount", payable)] {
            set_amount(&mut xml, field, cents);
        }
        let parsed = FinalizedInvoice::from_xml(&xml).unwrap();
        prop_assert_eq!(parsed.totals().prepaid_amount(), decimal(prepaid, 2));
        prop_assert_eq!(parsed.totals().payable_rounding_amount(), decimal(rounding, 2));
        prop_assert_eq!(parsed.totals().payable_amount(), decimal(payable, 2));
        let reparsed = FinalizedInvoice::from_xml(&parsed.to_xml().unwrap()).unwrap();
        prop_assert_eq!(parsed.totals(), reparsed.totals());
        set_amount(&mut xml, "PayableAmount", payable + 1);
        let error = FinalizedInvoice::from_xml(&xml).unwrap_err();
        prop_assert!(matches!(error, fatoora_core::invoice::xml::parse::ParseError::InvalidValue { field: "PayableAmount", .. }), "unexpected error: {error}");
    }
}

#[test]
fn free_text_survives_xml_serialization_and_signing() {
    use fatoora_core::invoice::{SignedInvoice, sign::InvoiceSigner, xml::XmlFormat};
    let signer = InvoiceSigner::from_der(
        include_bytes!("fixtures/sdk-parity/credentials/certificate.der"),
        include_bytes!("fixtures/sdk-parity/credentials/private-key.der"),
    )
    .unwrap();
    for text in [
        "X\rX",
        "X\r\nX",
        "X\nX",
        "X&#13;X",
        "ش & <\r> 中",
        " \tX\r\nX\n ",
    ] {
        let invoice = build(
            &[Line {
                quantity: 1000,
                price: 10000,
                group: 0,
            }],
            0,
            0,
            0,
            text,
        );
        for format in [
            XmlFormat::Compact,
            XmlFormat::Pretty {
                indent_char: ' ',
                indent_size: 2,
            },
        ] {
            let xml = invoice.to_xml_with_format(format).unwrap();
            let parsed = FinalizedInvoice::from_xml(&xml).unwrap();
            assert_eq!(parsed.data().notes().first().unwrap().text(), text);
            assert_eq!(parsed.data().line_items()[0].description(), text);
        }
        let signed = invoice.sign(&signer).unwrap();
        let parsed = SignedInvoice::from_xml(signed.xml()).unwrap();
        assert_eq!(parsed.data().notes().first().unwrap().text(), text);
        assert_eq!(parsed.data().line_items()[0].description(), text);
        assert_eq!(
            &parsed.compute_invoice_hash().unwrap(),
            signed.invoice_hash()
        );
    }
}
