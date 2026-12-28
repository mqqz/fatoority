//! The document has no VAT category of its own: `InvoiceData::vat_category` is the one of
//! the first line, whatever the builder or an old document says.
#![allow(deprecated)]
mod common;
use fatoora_core::{Decimal, invoice::*};

const CATEGORIES: [VatCategory; 4] = [
    VatCategory::Standard,
    VatCategory::Zero,
    VatCategory::Exempt,
    VatCategory::OutOfScope,
];

fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

fn builder() -> InvoiceBuilder {
    let source = common::dummy_finalized_invoice();
    InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("CATEGORY")
        .uuid(source.data().uuid().clone())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .chain_position(ChainPosition::first())
        .seller(source.data().seller().clone())
        .payment_means(PaymentMeans::new("10"))
}

fn standard() -> LineItem {
    LineItem::new(
        "Notebook",
        d("2"),
        "PCE",
        d("50"),
        d("15"),
        VatCategory::Standard,
    )
    .unwrap()
}

fn zero() -> LineItem {
    LineItem::new(
        "Medicine",
        d("1"),
        "PCE",
        d("50"),
        d("0"),
        VatCategory::Zero,
    )
    .unwrap()
}

/// 23 SAR that were paid before, 3 of them VAT.
fn prepayment(category: VatCategory) -> LineItem {
    let (rate, tax) = match category {
        VatCategory::Standard => ("15", "3"),
        _ => ("0", "0"),
    };
    LineItem::builder()
        .item_name("Advance payment")
        .invoiced_quantity(d("0"))
        .invoiced_quantity_unit_code("PCE")
        .item_net_price(d("0"))
        .vat_rate(d(rate))
        .vat_category(category)
        .document_reference(OriginalInvoiceRef::new("ADVANCE").with_document_type_code("386"))
        .tax_subtotal(VatBreakdown::new(category, d(rate), d("20"), d(tax)).unwrap())
        .build()
        .unwrap()
}

/// Reads the invoice back from its XML, which has to give the same invoice.
fn reread(invoice: &FinalizedInvoice) -> FinalizedInvoice {
    let parsed = FinalizedInvoice::from_xml(&invoice.to_xml().unwrap()).unwrap();
    assert_eq!(&parsed, invoice);
    parsed
}

fn breakdown(invoice: &FinalizedInvoice) -> Vec<(VatCategory, Decimal, Decimal)> {
    let mut groups: Vec<_> = invoice
        .totals()
        .vat_breakdown()
        .iter()
        .map(|group| (group.category(), group.taxable_amount(), group.tax_amount()))
        .collect();
    groups.sort_by_key(|group| group.0 != VatCategory::Standard);
    groups
}

#[test]
fn mixed_vat_has_the_category_of_the_first_line_in_both_orders() {
    for (lines, first) in [
        ([standard(), zero()], VatCategory::Standard),
        ([zero(), standard()], VatCategory::Zero),
    ] {
        let invoice = builder().line_items(lines).build().unwrap();
        assert_eq!(invoice.data().vat_category(), first);
        assert_eq!(reread(&invoice).data().vat_category(), first);
        assert_eq!(
            breakdown(&invoice),
            [
                (VatCategory::Standard, d("100"), d("15")),
                (VatCategory::Zero, d("50"), d("0")),
            ]
        );
    }
}

#[test]
fn a_prepayment_line_counts_as_the_first_line() {
    for (category, prepaid) in [(VatCategory::Standard, "23"), (VatCategory::Zero, "20")] {
        let invoice = builder()
            .line_item(prepayment(category))
            .line_item(standard())
            .prepaid_amount(d(prepaid))
            .build()
            .unwrap();
        assert_eq!(invoice.data().vat_category(), category);
        assert_eq!(reread(&invoice).data().vat_category(), category);
    }
}

#[test]
fn the_setter_has_no_effect() {
    let plain = builder()
        .line_item(zero())
        .line_item(standard())
        .build()
        .unwrap();
    for category in CATEGORIES {
        let invoice = builder()
            .vat_category(category)
            .line_item(zero())
            .line_item(standard())
            .build()
            .unwrap();
        assert_eq!(invoice, plain);
        assert_eq!(invoice.to_xml().unwrap(), plain.to_xml().unwrap());
        assert_eq!(
            serde_json::to_value(invoice.data()).unwrap(),
            serde_json::to_value(plain.data()).unwrap()
        );
        reread(&invoice);
    }
}

#[test]
fn a_saved_document_loads_with_any_category() {
    let invoice = builder()
        .line_item(zero())
        .line_item(standard())
        .allowance(DocumentAdjustment::new(
            Adjustment::amount(d("10")),
            VatCategory::Standard,
            d("15"),
        ))
        .build()
        .unwrap();
    let data = invoice.data();
    let mut saved = serde_json::to_value(data).unwrap();
    // 0.8 and older cannot load a document without it.
    assert_eq!(saved["vat_category"], "Zero");
    for category in CATEGORIES {
        saved["vat_category"] = serde_json::to_value(category).unwrap();
        let loaded: InvoiceData = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(&loaded, data);
        assert_eq!(loaded.vat_category(), VatCategory::Zero);
    }

    // The XML of an invoice always has a line, but a saved document may not.
    saved["line_items"] = serde_json::json!([]);
    let loaded: InvoiceData = serde_json::from_value(saved).unwrap();
    assert_eq!(loaded.vat_category(), VatCategory::Standard);
}

#[test]
fn an_old_adjustment_takes_the_category_that_the_document_states() {
    // `Standard` with a line of 200 and one of 50 zero-rated; the discount is 10 and the
    // charge 4, without a category of their own.
    let mut saved: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/serde/invoice-data-v0.6.0-aggregates.json"
    ))
    .unwrap();
    for reversed in [false, true] {
        if reversed {
            saved["line_items"].as_array_mut().unwrap().reverse();
        }
        for (category, rate) in [(VatCategory::Standard, "15"), (VatCategory::Zero, "0")] {
            saved["vat_category"] = serde_json::to_value(category).unwrap();
            let loaded: InvoiceData = serde_json::from_value(saved.clone()).unwrap();
            assert_eq!(loaded.vat_category(), loaded.line_items()[0].vat_category());
            let groups: Vec<_> = loaded
                .adjustments()
                .iter()
                .map(|entry| (entry.category(), entry.rate()))
                .collect();
            assert_eq!(groups, [(category, d(rate)); 2]);

            // Saving it again keeps the entries, and does not need the category any more.
            let again = serde_json::to_string(&loaded).unwrap();
            assert_eq!(serde_json::from_str::<InvoiceData>(&again).unwrap(), loaded);
        }
    }
}
