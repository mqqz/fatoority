use fatoora_core::invoice::CountryCode;
use fatoora_core::invoice::{
    Address, CurrencyCode, InvoiceBuilder, InvoiceError, InvoiceField, InvoiceHash, InvoiceSubType,
    InvoiceType, InvoiceUuid, IssueTimestamp, LineItem, ValidationKind, VatCategory, VatId,
};
use fatoora_core::invoice::{OtherId, Party, SellerRole};

fn dummy_seller() -> Party<SellerRole> {
    Party::<SellerRole>::new(
        "Acme Inc",
        Address::new(
            CountryCode::parse("SAU").expect("country code"),
            "Riyadh",
            "King Fahd",
            "1234",
            "12222",
        )
        .with_additional_number("5678")
        .with_district("Olaya"),
        "399999999900003".parse().unwrap(),
        Some(OtherId::with_scheme("7003339333", "CRN")),
    )
}

/// A line that `LineItem::new` refuses, as another program could have stored it.
fn invalid_line_item() -> LineItem {
    let line = LineItem::new(
        "Item",
        1.into(),
        "PCE",
        1.into(),
        15.into(),
        VatCategory::Standard,
    )
    .unwrap();
    let mut line = serde_json::to_value(line).unwrap();
    for (name, value) in [
        ("description", ""),
        ("quantity", "-1"),
        ("unit_code", ""),
        ("unit_price", "-1"),
        ("total_amount", "-1"),
        ("vat_amount", "-0.15"),
    ] {
        line[name] = value.into();
    }
    serde_json::from_value(line).unwrap()
}

#[test]
fn build_reports_missing_required_fields() {
    let mut builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified));
    builder = builder
        .id("  ")
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .invoice_counter(0)
        .seller(dummy_seller())
        .payment_means(fatoora_core::invoice::PaymentMeans::new("   "));

    let err = builder.build().expect_err("expected validation error");
    let InvoiceError::Validation(validation) = err else {
        panic!("expected validation error");
    };

    let fields: Vec<_> = validation.issues().iter().map(|i| i.field()).collect();
    assert!(fields.contains(&InvoiceField::Id));
    assert!(fields.contains(&InvoiceField::Uuid));
    assert!(fields.contains(&InvoiceField::PreviousInvoiceHash));
    assert!(fields.contains(&InvoiceField::PaymentMeansCode));
    assert!(fields.contains(&InvoiceField::LineItems));
    assert!(validation.issues().iter().any(|issue| {
        issue.field() == InvoiceField::Uuid && issue.kind() == ValidationKind::Missing
    }));
}

#[test]
fn typed_builder_inputs_reject_invalid_strings_at_parse_time() {
    assert!(matches!(
        IssueTimestamp::parse("2024-01-01 12:30:00"),
        Err(InvoiceError::InvalidTimestamp(_))
    ));
    assert!(matches!(
        "2024-02-30T00:00:00Z".parse::<IssueTimestamp>(),
        Err(InvoiceError::InvalidTimestamp(_))
    ));
    assert!(matches!(
        CurrencyCode::try_from("ZZZ"),
        Err(InvoiceError::InvalidCurrencyCode(_))
    ));
    assert!(matches!(
        InvoiceUuid::parse(" "),
        Err(InvoiceError::Validation(_))
    ));
    assert!(matches!(
        InvoiceHash::parse(""),
        Err(InvoiceError::Validation(_))
    ));
    assert!(matches!(
        VatId::parse("  "),
        Err(InvoiceError::InvalidVatFormat)
    ));
}

#[test]
fn build_reports_invalid_line_items() {
    let issue_datetime = "2024-01-01T12:30:00Z";
    let line_item = invalid_line_item();
    let mut builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified));
    builder = builder
        .id("INV-1")
        .uuid("uuid-1".parse().unwrap())
        .issue_datetime(issue_datetime.parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash("hash".parse().unwrap())
        .invoice_counter(0)
        .seller(dummy_seller())
        .payment_means(fatoora_core::invoice::PaymentMeans::new("10"))
        .line_item(line_item);

    let err = builder.build().expect_err("expected validation error");
    let InvoiceError::Validation(validation) = err else {
        panic!("expected validation error");
    };

    let mut has_description = false;
    let mut has_unit_code = false;
    let mut has_quantity = false;
    let mut has_unit_price = false;
    let mut has_total_amount = false;
    let mut has_vat_amount = false;

    for issue in validation.issues() {
        if issue.line_item_index() != Some(0) {
            continue;
        }
        match (issue.field(), issue.kind()) {
            (InvoiceField::LineItemDescription, ValidationKind::Empty) => {
                has_description = true;
            }
            (InvoiceField::LineItemUnitCode, ValidationKind::Empty) => {
                has_unit_code = true;
            }
            (InvoiceField::LineItemQuantity, ValidationKind::OutOfRange) => {
                has_quantity = true;
            }
            (InvoiceField::LineItemUnitPrice, ValidationKind::OutOfRange) => {
                has_unit_price = true;
            }
            (InvoiceField::LineItemTotalAmount, ValidationKind::OutOfRange) => {
                has_total_amount = true;
            }
            (InvoiceField::LineItemVatAmount, ValidationKind::OutOfRange) => {
                has_vat_amount = true;
            }
            _ => {}
        }
    }

    assert!(has_description);
    assert!(!has_unit_code); // An absent optional unit is represented by an empty string.
    assert!(has_quantity);
    assert!(has_unit_price);
    assert!(has_total_amount);
    assert!(has_vat_amount);
}

#[test]
fn line_item_builder_reports_a_supplied_net_mismatch() {
    let err = LineItem::builder()
        .item_name("Item")
        .invoiced_quantity(fatoora_core::Decimal::parse("1.0").unwrap())
        .invoiced_quantity_unit_code("PCE")
        .item_net_price(fatoora_core::Decimal::parse("100.0").unwrap())
        .line_net_amount(fatoora_core::Decimal::parse("99.0").unwrap())
        .vat_rate(fatoora_core::Decimal::parse("15.0").unwrap())
        .line_vat_amount(fatoora_core::Decimal::parse("10.0").unwrap())
        .vat_category(VatCategory::Standard)
        .build()
        .expect_err("expected mismatch error");

    let InvoiceError::Validation(err) = err else {
        panic!("expected validation error")
    };
    assert!(err.issues().iter().any(|issue| {
        issue.field() == InvoiceField::LineItemTotalAmount
            && issue.kind() == ValidationKind::Mismatch
    }));
}

#[test]
fn credit_note_missing_required_fields_reports_issues() {
    let mut builder = InvoiceBuilder::new(InvoiceType::CreditNote(InvoiceSubType::Standard))
        .billing_reference(fatoora_core::invoice::OriginalInvoiceRef::new("INV-ORIG"))
        .payment_instruction("reason");
    builder = builder
        .id(" ")
        .payment_means(fatoora_core::invoice::PaymentMeans::new(" "));

    let err = builder.build().expect_err("expected validation error");
    let InvoiceError::Validation(validation) = err else {
        panic!("expected validation error");
    };

    let fields: Vec<_> = validation.issues().iter().map(|i| i.field()).collect();
    assert!(fields.contains(&InvoiceField::Id));
    assert!(fields.contains(&InvoiceField::Uuid));
    assert!(fields.contains(&InvoiceField::IssueDateTime));
    assert!(fields.contains(&InvoiceField::Currency));
    assert!(fields.contains(&InvoiceField::PreviousInvoiceHash));
    assert!(fields.contains(&InvoiceField::PaymentMeansCode));
    assert!(fields.contains(&InvoiceField::LineItems));
    assert!(fields.contains(&InvoiceField::Seller));
    assert!(fields.contains(&InvoiceField::InvoiceCounter));
}

#[test]
fn credit_note_invalid_line_item_reports_issues() {
    let issue_datetime = "2024-01-01T12:30:00Z";
    let line_item = invalid_line_item();

    let mut builder = InvoiceBuilder::new(InvoiceType::CreditNote(InvoiceSubType::Simplified))
        .billing_reference(fatoora_core::invoice::OriginalInvoiceRef::new("INV-ORIG"))
        .payment_instruction("reason");
    builder = builder
        .id("CR-1")
        .uuid("uuid-cr-1".parse().unwrap())
        .issue_datetime(issue_datetime.parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash("hash".parse().unwrap())
        .invoice_counter(0)
        .seller(dummy_seller())
        .payment_means(fatoora_core::invoice::PaymentMeans::new("10"))
        .line_item(line_item);

    let err = builder.build().expect_err("expected validation error");
    let InvoiceError::Validation(validation) = err else {
        panic!("expected validation error");
    };

    assert!(validation.issues().iter().any(|issue| {
        issue.field() == InvoiceField::LineItemQuantity
            && issue.kind() == ValidationKind::OutOfRange
    }));
    assert!(validation.issues().iter().any(|issue| {
        issue.field() == InvoiceField::LineItemUnitPrice
            && issue.kind() == ValidationKind::OutOfRange
    }));
    assert!(validation.issues().iter().any(|issue| {
        issue.field() == InvoiceField::LineItemTotalAmount
            && issue.kind() == ValidationKind::OutOfRange
    }));
    assert!(validation.issues().iter().any(|issue| {
        issue.field() == InvoiceField::LineItemVatAmount
            && issue.kind() == ValidationKind::OutOfRange
    }));
}

#[test]
fn field_and_line_issues_precede_document_adjustment_errors() {
    use fatoora_core::invoice::{Adjustment, DocumentAdjustment};
    let error = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Standard))
        .id("  ")
        .payment_instruction("note")
        .charge(DocumentAdjustment::new(
            Adjustment::amount((-1).into()),
            VatCategory::Standard,
            15.into(),
        ))
        .line_item(invalid_line_item())
        .build()
        .unwrap_err();
    let InvoiceError::Validation(error) = error else {
        panic!("expected validation issues")
    };
    let issues: Vec<_> = error
        .issues()
        .iter()
        .map(|i| (i.field(), i.kind(), i.line_item_index()))
        .collect();
    use InvoiceField::{
        Currency, Id, InvoiceCounter, LineItemDescription, LineItemQuantity, LineItemTotalAmount,
        LineItemUnitPrice, LineItemVatAmount, PaymentMeansCode, PreviousInvoiceHash, Seller, Uuid,
    };
    use ValidationKind::{Empty, Mismatch, Missing, OutOfRange};
    assert_eq!(
        issues,
        [
            (Id, Empty, None),
            (LineItemDescription, Empty, Some(0)),
            (Uuid, Missing, None),
            (InvoiceField::IssueDateTime, Missing, None),
            (Currency, Missing, None),
            (PreviousInvoiceHash, Missing, None),
            (InvoiceCounter, Missing, None),
            (Seller, Missing, None),
            (PaymentMeansCode, Missing, None),
            (LineItemQuantity, OutOfRange, Some(0)),
            (LineItemUnitPrice, OutOfRange, Some(0)),
            (LineItemTotalAmount, OutOfRange, Some(0)),
            (LineItemVatAmount, OutOfRange, Some(0)),
            (LineItemTotalAmount, Mismatch, Some(0)),
        ]
    );
}
