//! Every validation error names the field that the caller has to change.
mod common;
use common::fixture_signer;
use fatoora_core::invoice::validation::{ValidationLayer, ValidationLocation, ValidationReport};
use fatoora_core::invoice::xml::{XmlLimit, parse::ParseError};
use fatoora_core::invoice::{InvoiceField as F, ValidationKind as K, sign::SigningError, *};
use fatoora_core::{Decimal, Error, ErrorKind};
use serde_json::{Value, json};

fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

fn line() -> LineItemBuilder {
    LineItem::builder()
        .item_name("Item")
        .invoiced_quantity(d("2"))
        .item_net_price(d("50"))
        .vat_category(VatCategory::Standard)
        .vat_rate(d("15"))
}

fn unpriced() -> LineItemBuilder {
    LineItem::builder()
        .item_name("Item")
        .invoiced_quantity(d("2"))
        .vat_category(VatCategory::Standard)
        .vat_rate(d("15"))
}

/// An invoice without lines.
fn empty() -> InvoiceBuilder {
    let source = common::dummy_finalized_invoice();
    InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("FIELDS-1")
        .uuid(source.data().uuid().clone())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash(source.data().previous_invoice_hash().clone())
        .invoice_counter(1)
        .seller(source.data().seller().clone())
}

/// An invoice with one line of 100 and 15 VAT.
fn invoice() -> InvoiceBuilder {
    empty().line_item(line().build().unwrap())
}

fn issues(error: InvoiceError) -> Vec<ValidationIssue> {
    match error {
        InvoiceError::Validation(error) => error.issues().to_vec(),
        error => panic!("{error:?}"),
    }
}

/// The only issue, as field, kind, line, supplied and expected value.
type Issue = (F, K, Option<usize>, Option<Decimal>, Option<Decimal>);
fn only(error: InvoiceError) -> Issue {
    let issues = issues(error);
    let [issue] = issues.as_slice() else {
        panic!("{issues:?}");
    };
    parts(issue)
}
fn parts(issue: &ValidationIssue) -> Issue {
    (
        issue.field(),
        issue.kind(),
        issue.line_item_index(),
        issue.supplied(),
        issue.expected(),
    )
}

fn details(error: impl Into<Error>) -> Value {
    serde_json::from_str(&error.into().details_json()).unwrap()
}

/// A line as another program could have stored it.
fn stored(changes: Value) -> LineItem {
    let mut value = serde_json::to_value(line().build().unwrap()).unwrap();
    for (name, change) in changes.as_object().unwrap() {
        value[name] = change.clone();
    }
    serde_json::from_value(value).unwrap()
}

#[test]
fn a_line_names_the_setter_with_the_problem() {
    let one = || Adjustment::amount(d("-1"));
    for (builder, field, kind) in [
        (line().id(" "), F::LineItemId, K::Empty),
        (line().item_name(" "), F::LineItemDescription, K::Empty),
        (
            line().invoiced_quantity_unit_code(" "),
            F::LineItemUnitCode,
            K::Empty,
        ),
        (
            line()
                .item_price_base_quantity(d("1"))
                .item_price_base_quantity_unit_code(" "),
            F::LineItemPriceBaseQuantityUnitCode,
            K::Empty,
        ),
        (
            line().item_price_base_quantity_unit_code("PCE"),
            F::LineItemPriceBaseQuantity,
            K::Missing,
        ),
        (
            line().item_price_base_quantity(d("0")),
            F::LineItemPriceBaseQuantity,
            K::OutOfRange,
        ),
        (
            line().invoiced_quantity(d("-1")),
            F::LineItemQuantity,
            K::OutOfRange,
        ),
        (
            line().item_net_price(d("-1")).item_price_discount(d("0")),
            F::LineItemUnitPrice,
            K::OutOfRange,
        ),
        (line().vat_rate(d("-1")), F::LineItemVatRate, K::OutOfRange),
        (line().vat_rate(d("101")), F::LineItemVatRate, K::OutOfRange),
        (
            line().vat_rate(d("1.001")),
            F::LineItemVatRate,
            K::OutOfRange,
        ),
        (
            line().vat_category(VatCategory::Zero),
            F::LineItemVatRate,
            K::OutOfRange,
        ),
        (unpriced(), F::LineItemUnitPrice, K::Missing),
        (
            unpriced().item_gross_price(d("5")),
            F::LineItemPriceDiscount,
            K::Missing,
        ),
        (
            line().item_gross_price(d("50")),
            F::LineItemPriceDiscount,
            K::Missing,
        ),
        (
            unpriced()
                .item_gross_price(d("-5"))
                .item_price_discount(d("0")),
            F::LineItemGrossPrice,
            K::OutOfRange,
        ),
        // The gross price that is calculated here is negative too.
        (
            line().item_price_discount(d("-60")),
            F::LineItemPriceDiscount,
            K::OutOfRange,
        ),
        // The discount is larger than the gross price.
        (
            unpriced()
                .item_gross_price(d("5"))
                .item_price_discount(d("10")),
            F::LineItemPriceDiscount,
            K::OutOfRange,
        ),
        (line().allowance(one()), F::LineItemAllowance, K::OutOfRange),
        (line().charge(one()), F::LineItemCharge, K::OutOfRange),
    ] {
        let label = format!("{builder:?}");
        let issue = only(builder.build().unwrap_err());
        assert_eq!(issue, (field, kind, None, None, None), "{label}");
    }
}

#[test]
fn a_wrong_supplied_amount_comes_with_the_calculated_one() {
    for (builder, field, supplied, expected) in [
        (
            line().item_gross_price(d("60")).item_price_discount(d("5")),
            F::LineItemUnitPrice,
            "50",
            "55",
        ),
        (
            line().line_net_amount(d("99")),
            F::LineItemTotalAmount,
            "99",
            "100",
        ),
        (
            line().line_amount_with_vat(d("100")),
            F::LineItemGrossAmount,
            "100",
            "115",
        ),
        (
            line().charge(Adjustment::percent_of(d("100"), d("10")).supplied_amount(d("9"))),
            F::LineItemCharge,
            "9",
            "10",
        ),
    ] {
        assert_eq!(
            only(builder.build().unwrap_err()),
            (
                field,
                K::Mismatch,
                None,
                Some(d(supplied)),
                Some(d(expected))
            )
        );
    }
}

#[test]
fn a_document_adjustment_is_named_by_its_kind() {
    let standard = |adjustment| DocumentAdjustment::new(adjustment, VatCategory::Standard, d("15"));
    let five = || standard(Adjustment::amount(d("5")));
    for (adjustment, kind) in [
        (five().omit_vat_rate(), K::OutOfRange),
        (five().with_tax_category_count(0), K::OutOfRange),
        (standard(Adjustment::amount(d("-5"))), K::OutOfRange),
        (
            standard(Adjustment::amount(d("5")).with_base_amount(d("1"))),
            K::Missing,
        ),
        (
            DocumentAdjustment::new(Adjustment::amount(d("5")), VatCategory::Zero, d("15")),
            K::OutOfRange,
        ),
    ] {
        for (builder, field) in [
            (
                invoice().allowance(adjustment.clone()),
                F::InvoiceLevelDiscount,
            ),
            (invoice().charge(adjustment.clone()), F::InvoiceLevelCharge),
        ] {
            let issue = only(builder.build().unwrap_err());
            assert_eq!(issue, (field, kind, None, None, None), "{adjustment:?}");
        }
    }
}

#[test]
fn an_invoice_amount_is_named_and_all_of_them_are_reported() {
    let usd = || "USD".parse().unwrap();
    for (builder, field) in [
        (invoice().prepaid_amount(d("-1")), F::PrepaidAmount),
        (invoice().prepaid_amount(d("0.001")), F::PrepaidAmount),
        (
            invoice().payable_rounding_amount(d("0.001")),
            F::PayableRoundingAmount,
        ),
        (invoice().tax_currency(usd(), d("-1")), F::TaxCurrencyAmount),
    ] {
        assert_eq!(
            only(builder.build().unwrap_err()),
            (field, K::OutOfRange, None, None, None)
        );
    }
    let error = invoice()
        .prepaid_amount(d("-1"))
        .payable_rounding_amount(d("0.001"))
        .tax_currency(usd(), d("0.001"))
        .build()
        .unwrap_err();
    let details = details(error);
    let fields: Vec<_> = details["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["field"].as_str().unwrap())
        .collect();
    assert_eq!(
        fields,
        [
            "prepaid_amount",
            "payable_rounding_amount",
            "tax_currency_amount"
        ]
    );

    let error = invoice()
        .tax_currency("SAR".parse().unwrap(), d("14"))
        .build()
        .unwrap_err();
    assert_eq!(
        only(error),
        (
            F::TaxCurrencyAmount,
            K::Mismatch,
            None,
            Some(d("14")),
            Some(d("15"))
        )
    );
}

fn breakdown(taxable: &str, tax: &str) -> VatBreakdown {
    VatBreakdown::new(VatCategory::Standard, d("15"), d(taxable), d(tax)).unwrap()
}

#[test]
fn a_vat_breakdown_names_its_amount() {
    for (rate, taxable, tax, field) in [
        ("101", "1", "1", F::VatBreakdownRate),
        ("15", "-1", "1", F::VatBreakdownTaxableAmount),
        ("15", "1", "0.001", F::VatBreakdownTaxAmount),
    ] {
        let error = VatBreakdown::new(VatCategory::Standard, d(rate), d(taxable), d(tax));
        assert_eq!(
            only(error.unwrap_err()),
            (field, K::OutOfRange, None, None, None)
        );
    }
    assert_eq!(
        only(breakdown("1", "1").omit_vat_rate().unwrap_err()).0,
        F::VatBreakdownRate
    );
    for (group, field, supplied, expected) in [
        (
            breakdown("99", "15"),
            F::VatBreakdownTaxableAmount,
            "99",
            "100",
        ),
        (breakdown("100", "14"), F::VatBreakdownTaxAmount, "14", "15"),
    ] {
        assert_eq!(
            only(invoice().vat_breakdown(group).build().unwrap_err()),
            (
                field,
                K::Mismatch,
                None,
                Some(d(supplied)),
                Some(d(expected))
            )
        );
    }
}

#[test]
fn conflicting_exemptions_are_not_a_wrong_category() {
    let reason = |text: &str| TaxExemption::default().with_reason(text);
    let exempt = |builder: InvoiceBuilder, text| {
        builder.tax_exemption(VatCategory::Standard, d("15"), reason(text))
    };
    for builder in [
        exempt(exempt(invoice(), "one"), "two"),
        exempt(invoice().vat_breakdown(breakdown("100", "15")), "one"),
    ] {
        assert_eq!(
            only(builder.build().unwrap_err()),
            (F::TaxExemption, K::Mismatch, None, None, None)
        );
    }
}

#[test]
fn a_prepayment_line_names_each_amount_that_is_not_zero() {
    let reference = || OriginalInvoiceRef::new("ADVANCE").with_document_type_code("386");
    let sale = line()
        .charge(Adjustment::amount(d("5")))
        .document_reference(reference())
        .build()
        .unwrap();
    let found: Vec<_> = issues(invoice().line_item(sale).build().unwrap_err())
        .iter()
        .map(parts)
        .collect();
    let zero = |field, supplied| {
        (
            field,
            K::Mismatch,
            Some(1),
            Some(d(supplied)),
            Some(Decimal::ZERO),
        )
    };
    assert_eq!(
        found,
        [
            zero(F::LineItemQuantity, "2"),
            zero(F::LineItemUnitPrice, "50"),
            zero(F::LineItemTotalAmount, "105"),
            zero(F::LineItemVatAmount, "15.75"),
            zero(F::LineItemCharge, "5"),
        ]
    );

    // This total is wrong for the quantity too, which is not a second problem.
    let item = stored(json!({
        "quantity": "0", "unit_price": "0", "total_amount": "5", "vat_amount": "0",
    }))
    .document_reference(reference());
    let error = invoice().line_item(item).build().unwrap_err();
    assert_eq!(only(error), zero(F::LineItemTotalAmount, "5"));

    let advance = line()
        .invoiced_quantity(d("0"))
        .item_net_price(d("0"))
        .document_reference(reference())
        .tax_subtotal(breakdown("10", "1.50"))
        .build()
        .unwrap();
    let error = invoice()
        .line_item(advance)
        .prepaid_amount(d("11"))
        .build()
        .unwrap_err();
    assert_eq!(
        only(error),
        (
            F::PrepaidAmount,
            K::Mismatch,
            None,
            Some(d("11")),
            Some(d("11.50"))
        )
    );
}

#[test]
fn a_stored_line_keeps_its_index_and_the_other_issues() {
    for (changes, field, kind, supplied, expected) in [
        (
            json!({"total_amount": "99"}),
            F::LineItemTotalAmount,
            K::Mismatch,
            Some("99"),
            Some("100"),
        ),
        (
            json!({"gross_price": "60", "price_discount": "5"}),
            F::LineItemUnitPrice,
            K::Mismatch,
            Some("50"),
            Some("55"),
        ),
        (
            json!({"price_discount": "5"}),
            F::LineItemGrossPrice,
            K::Missing,
            None,
            None,
        ),
        (
            json!({"vat_amount": "15.001"}),
            F::LineItemVatAmount,
            K::OutOfRange,
            None,
            None,
        ),
        (
            json!({"price_base_quantity": "0"}),
            F::LineItemPriceBaseQuantity,
            K::OutOfRange,
            None,
            None,
        ),
    ] {
        // The blank ID is found before the amounts are calculated.
        let item = stored(changes).with_id(" ");
        let error = invoice().line_item(item).build().unwrap_err();
        let found: Vec<_> = issues(error).iter().map(parts).collect();
        assert_eq!(
            found,
            [
                (F::LineItemId, K::Empty, Some(1), None, None),
                (field, kind, Some(1), supplied.map(d), expected.map(d)),
            ]
        );
    }
    let max = "79228162514264337593543950335";
    let error = empty()
        .line_item(stored(json!({"quantity": max, "unit_price": max})))
        .build()
        .unwrap_err();
    assert!(matches!(error, InvoiceError::Decimal(_)), "{error:?}");
}

#[test]
fn an_imported_line_has_its_index_too() {
    let xml = invoice()
        .line_item(
            line()
                .charge(Adjustment::percent_of(d("100"), d("7")))
                .tax_subtotal(breakdown("107", "16.05"))
                .build()
                .unwrap(),
        )
        .build()
        .unwrap()
        .to_xml()
        .unwrap();
    FinalizedInvoice::from_xml(&xml).unwrap();
    let import = |from: &str, to: &str| {
        // The second line is the last place that has these amounts.
        let (start, end) = xml.rsplit_once(from).unwrap();
        FinalizedInvoice::from_xml(&format!("{start}{to}{end}")).unwrap_err()
    };
    let issue = |error| match error {
        ParseError::Invoice(error) => only(error),
        error => panic!("{error:?}"),
    };
    let factor = "MultiplierFactorNumeric>7<";
    assert_eq!(
        issue(import(factor, "MultiplierFactorNumeric>8<")),
        (
            F::LineItemCharge,
            K::Mismatch,
            Some(1),
            Some(d("7")),
            Some(d("8"))
        )
    );
    let taxable = xml.rsplit_once("</cbc:TaxableAmount>").unwrap().0;
    let taxable = &taxable[taxable.rfind('>').unwrap()..];
    assert_eq!(
        issue(import(
            &format!("{taxable}</cbc:TaxableAmount>"),
            ">-107</cbc:TaxableAmount>"
        )),
        (
            F::VatBreakdownTaxableAmount,
            K::OutOfRange,
            Some(1),
            None,
            None
        )
    );
    let net = xml.rsplit_once("</cbc:LineExtensionAmount>").unwrap().0;
    let net = &net[net.rfind('>').unwrap()..];
    let error = import(
        &format!("{net}</cbc:LineExtensionAmount>"),
        ">107.001</cbc:LineExtensionAmount>",
    );
    assert_eq!(
        details(error),
        json!({"type": "invalid_value", "field": "LineExtensionAmount", "value": "107.001"})
    );
}

#[test]
fn every_field_has_a_name_for_the_bindings_and_a_location() {
    for (field, name, location) in [
        (F::Note, "note", "note"),
        (F::PaymentAccount, "payment_account", "payment_account"),
        (F::PurchaseOrderId, "purchase_order_id", "purchase_order_id"),
        (F::ContractId, "contract_id", "contract_id"),
        (
            F::SellerIdentifier,
            "seller_identifier",
            "seller_identifier",
        ),
        (F::BuyerIdentifier, "buyer_identifier", "buyer_identifier"),
        (
            F::LineItemSellerIdentifier,
            "line_item_seller_identifier",
            "line_items[3].seller_identifier",
        ),
        (
            F::LineItemBuyerIdentifier,
            "line_item_buyer_identifier",
            "line_items[3].buyer_identifier",
        ),
        (
            F::LineItemStandardIdentifier,
            "line_item_standard_identifier",
            "line_items[3].standard_identifier",
        ),
        (F::TaxExemption, "tax_exemption", "tax_exemption"),
        (
            F::VatBreakdownRate,
            "vat_breakdown_rate",
            "vat_breakdown_rate",
        ),
        (
            F::VatBreakdownTaxableAmount,
            "vat_breakdown_taxable_amount",
            "vat_breakdown_taxable_amount",
        ),
        (
            F::VatBreakdownTaxAmount,
            "vat_breakdown_tax_amount",
            "vat_breakdown_tax_amount",
        ),
        (
            F::TaxCurrencyAmount,
            "tax_currency_amount",
            "tax_currency_amount",
        ),
        (F::PrepaidAmount, "prepaid_amount", "prepaid_amount"),
        (
            F::PayableRoundingAmount,
            "payable_rounding_amount",
            "payable_rounding_amount",
        ),
        (
            F::LineItemGrossPrice,
            "line_item_gross_price",
            "line_items[3].gross_price",
        ),
        (
            F::LineItemPriceDiscount,
            "line_item_price_discount",
            "line_items[3].price_discount",
        ),
        (
            F::LineItemPriceBaseQuantity,
            "line_item_price_base_quantity",
            "line_items[3].price_base_quantity",
        ),
        (
            F::LineItemPriceBaseQuantityUnitCode,
            "line_item_price_base_quantity_unit_code",
            "line_items[3].price_base_quantity_unit_code",
        ),
        (
            F::LineItemAllowance,
            "line_item_allowance",
            "line_items[3].allowance",
        ),
        (
            F::LineItemCharge,
            "line_item_charge",
            "line_items[3].charge",
        ),
        (
            F::LineItemGrossAmount,
            "line_item_gross_amount",
            "line_items[3].gross_amount",
        ),
    ] {
        let error = ValidationError::new(vec![ValidationIssue::new(field, K::Missing, Some(3))]);
        assert_eq!(
            ValidationReport::from(&error).issues[0].location,
            Some(ValidationLocation::Field(location.into()))
        );
        let details = details(InvoiceError::from(error));
        assert_eq!(details["issues"][0]["field"], name);
    }
}

#[test]
fn a_changed_signed_invoice_says_which_check_failed() {
    let sign = |id| {
        let invoice = invoice().id(id).build().unwrap();
        invoice.sign(&fixture_signer()).unwrap()
    };
    let signed = sign("FIELDS-1");
    let (xml, other) = (signed.xml(), sign("FIELDS-2"));
    for (changed, code, layer) in [
        (
            xml.replace("FIELDS-1", "FIELDS-2"),
            "SIGNATURE_DIGEST",
            ValidationLayer::Signature,
        ),
        (
            xml.replace(signed.qr_code(), other.qr_code()),
            "QR_VALUE",
            ValidationLayer::Qr,
        ),
    ] {
        assert_ne!(changed, xml);
        let error = SignedInvoice::from_xml(&changed).unwrap_err();
        let ParseError::Integrity(finding) = &error else {
            panic!("{error:?}");
        };
        assert_eq!((finding.code.as_str(), finding.layer), (code, layer));
        let message = finding.message.clone();
        assert_eq!(
            error.to_string(),
            format!("invalid signed invoice: {code}: {message}")
        );
        let error = Error::from(error);
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert_eq!(
            details(error),
            json!({"type": "invoice_integrity", "findings": [{
                "layer": layer, "code": code, "severity": "error", "message": message,
                "location": null,
            }]})
        );
    }
}

#[test]
fn a_signed_invoice_that_cannot_be_checked_is_an_xml_error() {
    let signed = invoice().build().unwrap().sign(&fixture_signer()).unwrap();
    // Canonical XML has no relative namespaces, so there is no digest to compare.
    let xml = signed
        .xml()
        .replacen("<Invoice ", "<Invoice xmlns:rel=\"rel\" ", 1);
    assert_ne!(xml, signed.xml());
    let error = Error::from(SignedInvoice::from_xml(&xml).unwrap_err());
    assert_eq!(error.kind(), ErrorKind::Xml, "{error}");
    assert_eq!(details(error)["type"], "xml_parse");
}

#[test]
fn hashing_an_invoice_that_is_too_large_says_so() {
    let item = line().item_name("x".repeat(XmlLimit::Bytes.max())).build();
    let invoice = empty().line_item(item.unwrap()).build().unwrap();
    let error = invoice.compute_invoice_hash().unwrap_err();
    assert!(
        matches!(error, SigningError::TooLarge { limit } if limit == XmlLimit::Bytes),
        "{error:?}"
    );
    let error = Error::from(error);
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(details(error)["type"], "invoice_too_large");
}
