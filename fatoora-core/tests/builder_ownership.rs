mod common;

use fatoora_core::invoice::{InvoiceBuilder, InvoiceSubType, InvoiceType, VatCategory};

#[test]
fn chained_builder_moves_owned_fields_into_invoice() {
    let source = common::dummy_finalized_invoice();
    let id = String::from("INV-owned");
    let id_ptr = id.as_ptr();
    let item = source.data().line_items()[0].clone();
    let description_ptr = item.description().as_ptr();
    let invoice = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id(id)
        .uuid("uuid-owned".parse().unwrap())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash("hash".parse().unwrap())
        .invoice_counter(1)
        .seller(source.data().seller().clone())
        .payment_means(fatoora_core::invoice::PaymentMeans::new("10"))
        .vat_category(VatCategory::Standard)
        .line_item(item)
        .build()
        .unwrap();
    assert_eq!(invoice.data().id(), "INV-owned");
    assert_eq!(invoice.data().id().as_ptr(), id_ptr);
    assert_eq!(
        invoice.data().line_items()[0].description().as_ptr(),
        description_ptr
    );
}

#[test]
fn conditional_configuration_and_repeated_lines_keep_order() {
    let source = common::dummy_finalized_invoice();
    let mut builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-conditional")
        .uuid("uuid-conditional".parse().unwrap())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash("hash".parse().unwrap())
        .invoice_counter(1)
        .seller(source.data().seller().clone())
        .payment_means(fatoora_core::invoice::PaymentMeans::new("10"))
        .vat_category(VatCategory::Standard);
    if let Some(id) = Some("INV-replaced") {
        builder = builder.id(id);
    }
    for description in ["first", "second"] {
        builder = builder.line_item(
            fatoora_core::invoice::LineItem::new(
                description,
                1.into(),
                "PCE",
                100.into(),
                15.into(),
                VatCategory::Standard,
            )
            .unwrap(),
        );
    }
    let invoice = builder.build().unwrap();
    assert_eq!(invoice.data().id(), "INV-replaced");
    assert_eq!(invoice.data().line_items()[0].description(), "first");
    assert_eq!(invoice.data().line_items()[1].description(), "second");
}

#[test]
fn debug_output_leaves_the_invoice_out() {
    let source = common::complex_standard_invoice();
    let data = source.data();
    let builder = InvoiceBuilder::new(data.invoice_type().clone());
    assert!(format!("{builder:?}").contains("uuid: None"));

    let builder = builder
        .id(data.id())
        .uuid(data.uuid().clone())
        .seller(data.seller().clone())
        .buyer(data.buyer().unwrap().clone())
        .line_items(data.line_items().to_vec());
    let rendered = format!("{builder:?} {builder:#?}");
    assert!(rendered.contains(data.uuid().as_str()));
    for private in [
        data.id(),
        data.seller().name(),
        data.buyer().unwrap().name(),
        data.line_items()[0].description(),
    ] {
        assert!(!rendered.contains(private), "{private}: {rendered}");
    }
}
