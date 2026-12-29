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
        .payment_means(PaymentMeans::new("10"));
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

#[test]
fn every_limit_has_a_name_a_value_and_a_sentence() {
    for (limit, name, max, sentence) in [
        (
            XmlLimit::Bytes,
            "bytes",
            8 * 1024 * 1024,
            "its XML is longer than 8388608 bytes",
        ),
        (
            XmlLimit::Elements,
            "elements",
            100_000,
            "its XML has more than 100000 elements",
        ),
        (
            XmlLimit::Nodes,
            "nodes",
            100_000,
            "its XML has more than 100000 nodes",
        ),
        (
            XmlLimit::Depth,
            "depth",
            128,
            "its XML is nested deeper than 128 elements",
        ),
        (
            XmlLimit::Attributes,
            "attributes",
            200_000,
            "its XML has more than 200000 attributes",
        ),
        (
            XmlLimit::ElementAttributes,
            "element_attributes",
            256,
            "an element has more than 256 attributes",
        ),
        (
            XmlLimit::Namespaces,
            "namespaces",
            1_500_000,
            "its elements have more than 1500000 namespaces in scope together",
        ),
    ] {
        assert_eq!(limit.as_str(), name);
        assert_eq!(limit.max(), max);
        assert_eq!(limit.to_string(), sentence);
    }
}

#[test]
fn xml_that_is_passed_in_has_the_same_limits() {
    let signer = common::fixture_signer();
    let limit_of = |xml: &str| match signer.sign_xml(xml) {
        Err(SigningError::TooLarge { limit }) => limit,
        other => panic!("{:?}", other.map(|xml| xml.len())),
    };

    let deep = format!("{}{}", "<a>".repeat(200), "</a>".repeat(200));
    assert_eq!(limit_of(&deep), XmlLimit::Depth);
    let wide = format!("<a>{}</a>", "<b/>".repeat(100_000));
    assert_eq!(limit_of(&wide), XmlLimit::Elements);
    let attributes = |count: usize| -> String { (0..count).map(|i| format!(" a{i}=''")).collect() };
    let one = format!("<a{}/>", attributes(257));
    assert_eq!(limit_of(&one), XmlLimit::ElementAttributes);
    let all = format!("<a>{}</a>", format!("<b{}/>", attributes(250)).repeat(801));
    assert_eq!(limit_of(&all), XmlLimit::Attributes);
    let namespaces: String = (0..250).map(|i| format!(" xmlns:a{i}='urn:{i}'")).collect();
    let copied = format!("<a{namespaces}>{}</a>", "<b/>".repeat(6_000));
    assert_eq!(limit_of(&copied), XmlLimit::Namespaces);
    let long = "!".repeat(XmlLimit::Bytes.max() + 1);
    assert_eq!(limit_of(&long), XmlLimit::Bytes);

    // The hash of XML has them too, and an invoice that cannot be written says so in its
    // details.
    assert!(matches!(
        fatoora_core::invoice::compute_invoice_hash(&deep),
        Err(SigningError::TooLarge {
            limit: XmlLimit::Depth
        })
    ));
    let error = Error::from(invoice(10_000).to_xml().unwrap_err());
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    let details: serde_json::Value = serde_json::from_str(&error.details_json()).unwrap();
    assert_eq!(details["type"], "invoice_too_large");
    assert_eq!(details["limit"], "bytes");
    assert_eq!(details["max"], 8 * 1024 * 1024);
}
