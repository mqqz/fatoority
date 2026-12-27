//! An invoice above a limit of the library is refused with a typed error that names the limit.

mod common;

use fatoora_core::invoice::sign::SigningError;
use fatoora_core::invoice::xml::{InvoiceXmlError, XmlLimit};
use fatoora_core::invoice::{
    FinalizedInvoice, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, PaymentMeans,
    VatCategory,
};
use fatoora_core::{Decimal, Error, ErrorKind};

fn invoice(lines: usize) -> FinalizedInvoice {
    let source = common::dummy_finalized_invoice();
    let decimal = |value: &str| Decimal::parse(value).unwrap();
    let mut builder = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-1")
        .uuid(source.data().uuid().clone())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash(source.data().previous_invoice_hash().clone())
        .invoice_counter(0)
        .seller(source.data().seller().clone())
        .payment_means(PaymentMeans::new("10"))
        .vat_category(VatCategory::Standard);
    for line in 0..lines {
        builder = builder.line_item(
            LineItem::builder()
                .item_name(format!("Item {line}"))
                .invoiced_quantity(decimal("1"))
                .invoiced_quantity_unit_code("PCE")
                .item_net_price(decimal("10"))
                .vat_category(VatCategory::Standard)
                .vat_rate(decimal("15"))
                .build()
                .unwrap(),
        );
    }
    builder.build().unwrap()
}

#[test]
fn two_thousand_lines_are_signed() {
    invoice(2_000).sign(&common::fixture_signer()).unwrap();
}

#[test]
fn an_invoice_with_too_many_nodes_is_too_large_to_sign() {
    let error = invoice(2_100).sign(&common::fixture_signer()).unwrap_err();

    assert!(matches!(
        error,
        SigningError::TooLarge {
            limit: XmlLimit::Nodes
        }
    ));
    assert_eq!(
        error.to_string(),
        "the invoice is too large to sign: its XML has more than 100000 nodes"
    );
    assert_eq!(XmlLimit::Nodes.max(), 100_000);

    let error = Error::from(error);
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    let details: serde_json::Value = serde_json::from_str(&error.details_json()).unwrap();
    assert_eq!(details["type"], "invoice_too_large");
    assert_eq!(details["limit"], "nodes");
    assert_eq!(details["max"], 100_000);
}

#[test]
fn an_invoice_with_too_many_bytes_is_too_large_to_write_and_to_sign() {
    let invoice = invoice(10_000);

    assert!(matches!(
        invoice.to_xml(),
        Err(InvoiceXmlError::TooLarge {
            limit: XmlLimit::Bytes
        })
    ));
    assert!(matches!(
        invoice.sign(&common::fixture_signer()),
        Err(SigningError::TooLarge {
            limit: XmlLimit::Bytes
        })
    ));
}
