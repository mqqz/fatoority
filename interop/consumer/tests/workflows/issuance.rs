//! Workflow 2: a till issues simplified invoices, one after the other.
use crate::support::*;
use fatoora_core::Decimal;
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::xml::parse::parse_signed_invoice_xml;
use fatoora_core::invoice::{ChainPosition, SignedInvoice, compute_invoice_hash};
use serde_json::Value;

/// What the application keeps for the chain: text and a number, as in a database row.
struct LastInvoice {
    counter: u64,
    hash: String,
}

fn next_position(last: Option<&LastInvoice>) -> Result<ChainPosition> {
    Ok(match last {
        Some(last) => ChainPosition::after(last.counter, last.hash.parse()?)?,
        None => ChainPosition::first(),
    })
}

#[test]
fn a_till_issues_a_chain_of_invoices() -> Result<()> {
    let device = device();
    let mut last: Option<LastInvoice> = None;
    for counter in 1..=3 {
        let position = next_position(last.as_ref())?;
        assert_eq!(position.invoice_counter(), counter);

        // Exact amounts: three times 33.35 with 15% VAT. 15.0075 is rounded once.
        let invoice = sale(SIMPLIFIED, position.clone())?.build()?;
        let totals = invoice.totals();
        assert_eq!(totals.line_extension(), "100.05".parse::<Decimal>()?);
        assert_eq!(totals.tax_amount(), "15.01".parse::<Decimal>()?);
        assert_eq!(totals.payable_amount(), "115.06".parse::<Decimal>()?);

        let signed = invoice.sign(&device.signer)?;
        let now = chrono::Utc::now().into();
        let validated = Validator::new().validate_for_issuance(&signed, &position, now)?;
        assert!(validated.report().is_valid());
        let issued = validated.into_invoice();

        // Everything to store and print, without reading any XML.
        assert_eq!(issued.data().id(), format!("INV-{counter}"));
        assert_eq!(issued.data().invoice_counter(), counter);
        assert!(!issued.qr_code().is_empty());
        assert_eq!(issued.xml(), signed.xml());
        assert_eq!(*issued.invoice_hash(), compute_invoice_hash(issued.xml())?);

        // The payload for a queue. It has no credentials.
        let payload: Value = serde_json::from_str(&issued.to_submission_json())?;
        assert_eq!(payload["uuid"], issued.uuid().as_str());
        assert_eq!(payload["invoiceHash"], issued.invoice_hash().as_str());
        assert_eq!(payload.as_object().unwrap().len(), 3);

        last = Some(LastInvoice {
            counter,
            hash: issued.invoice_hash().to_string(),
        });
    }
    Ok(())
}

/// The invoice hash leaves the signature out, so it does not tell two signed copies apart. That
/// is why an application has to keep the exact XML, and not only the hash.
#[test]
fn signing_again_keeps_the_hash_but_not_the_document() -> Result<()> {
    let invoice = sale(SIMPLIFIED, ChainPosition::first())?.build()?;
    let first = invoice.clone().sign(&device().signer)?;
    // Another certificate, as after a renewal.
    let second = invoice.sign(&device().signer)?;

    assert_eq!(first.uuid(), second.uuid());
    assert_eq!(first.invoice_hash(), second.invoice_hash());
    assert_ne!(first.xml(), second.xml());
    assert_ne!(first.signature(), second.signature());
    assert_ne!(first.qr_code(), second.qr_code());

    // Both copies are good, so nothing but your own copy tells what ZATCA received.
    let copies: [SignedInvoice; 2] = [
        parse_signed_invoice_xml(first.xml())?,
        parse_signed_invoice_xml(second.xml())?,
    ];
    assert_eq!(copies[0].invoice_hash(), copies[1].invoice_hash());
    Ok(())
}
