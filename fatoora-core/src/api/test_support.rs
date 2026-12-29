//! What the tests of several API modules need to build a request.
use super::*;
use crate::{
    csr::CsrProperties,
    invoice::{
        Address, CountryCode, InvoiceBuilder, InvoiceType, LineItem, Party, SellerRole, VatCategory,
    },
};
use std::path::Path;

/// A client of the sandbox that sends to a local server.
pub(super) fn local_client(endpoint: String) -> ZatcaClient {
    ZatcaClient::builder(Environment::NonProduction)
        .endpoint(endpoint)
        .build()
        .expect("client")
}

pub(super) fn build_csr() -> Csr {
    let config_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/csr-configs/csr-config-example-EN.properties");
    let csr_props = std::fs::read_to_string(&config_path).expect("read csr config");
    let csr_config = csr_props.parse::<CsrProperties>().expect("csr config");
    let key = crate::csr::SigningKey::generate();
    csr_config
        .build(&key, Environment::NonProduction)
        .expect("csr build")
}

pub(super) fn build_signed_invoice(invoice_type: InvoiceType) -> SignedInvoice {
    let seller = Party::<SellerRole>::new(
        "Acme Inc",
        Address::new(
            CountryCode::parse("SAU").expect("country code"),
            "Riyadh",
            "King Fahd",
            "1234",
            "12222",
        )
        .with_additional_number("5678"),
        "301121971500003".parse().unwrap(),
        None,
    );

    let line_item = LineItem::new(
        "Item",
        crate::Decimal::from(1),
        "PCE",
        crate::Decimal::from(100),
        crate::Decimal::from(15),
        VatCategory::Standard,
    )
    .unwrap();

    let mut builder = InvoiceBuilder::new(invoice_type);
    builder = builder
        .id("INV-TEST-1")
        .uuid("uuid-test-1".parse().unwrap())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .previous_invoice_hash("hash".parse().unwrap())
        .invoice_counter(0)
        .seller(seller)
        .payment_means(crate::invoice::PaymentMeans::new("10"))
        .line_item(line_item);
    let invoice = builder.build().expect("build invoice");

    let signer = crate::invoice::sign::InvoiceSigner::from_der(
        include_bytes!("../../tests/fixtures/sdk-parity/credentials/certificate.der"),
        include_bytes!("../../tests/fixtures/sdk-parity/credentials/private-key.der"),
    )
    .unwrap();
    invoice.sign(&signer).expect("sign invoice")
}
