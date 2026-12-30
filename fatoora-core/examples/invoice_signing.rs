// --8<-- [start:example]
pub fn main() {
    use fatoora_core::invoice::SignedInvoice;
    use fatoora_core::invoice::compute_invoice_hash;

    let signed_xml_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/invoices/sample-simplified-invoice.xml");
    let signed_xml = std::fs::read_to_string(&signed_xml_path).expect("read signed invoice xml");
    let signed = SignedInvoice::from_xml(&signed_xml).expect("parse signed invoice");

    let hash = compute_invoice_hash(&signed_xml).expect("compute invoice hash");
    let qr = signed.qr_code();
    let signing_time = signed.signed_properties().signing_time();
    assert!(!hash.as_str().is_empty());
    assert!(!qr.is_empty());
    let _ = signing_time;
}
// --8<-- [end:example]
