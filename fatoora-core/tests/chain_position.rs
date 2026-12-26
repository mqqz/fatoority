//! Invoice counter and previous invoice hash as one chain position.
mod common;

use base64ct::{Base64, Encoding};
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::{
    Validator, ZatcaStage, ZatcaStageStatus, ZatcaValidationOptions,
};
use fatoora_core::invoice::xml::parse::{parse_finalized_invoice_xml, parse_signed_invoice_xml};
use fatoora_core::invoice::{
    ChainPosition, FinalizedInvoice, InvoiceBuilder, InvoiceError, InvoiceField, InvoiceHash,
    InvoiceSubType, InvoiceType, OriginalInvoiceRef, PaymentMeans, SignedInvoice, ValidationKind,
};
use fatoora_core::{Error, ErrorKind};
use proptest::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const HASH: &str = "2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=";
/// The rule text of ZATCA SDK 238-R3.4.8, and one of its sample invoices.
const ZATCA_RULES: &str = include_str!("../src/invoice/validation/business_rules/metadata.rs");
const ZATCA_SAMPLE: &str = include_str!("fixtures/invoices/sample-simplified-invoice.xml");

fn hash(value: &str) -> InvoiceHash {
    InvoiceHash::parse(value).unwrap()
}

/// A complete builder except for the chain values.
fn builder(kind: InvoiceType) -> InvoiceBuilder {
    let source = common::complex_standard_invoice();
    let data = source.data();
    let mut builder = InvoiceBuilder::new(kind.clone())
        .id("CHAIN-1")
        .uuid(data.uuid().clone())
        .issue_datetime("2024-01-01T12:30:00Z".parse().unwrap())
        .currency("SAR".parse().unwrap())
        .seller(data.seller().clone())
        .buyer(data.buyer().unwrap().clone())
        .payment_means(PaymentMeans::new("10"))
        .vat_category(data.vat_category())
        .line_items(
            common::dummy_finalized_invoice()
                .data()
                .line_items()
                .to_vec(),
        );
    if matches!(kind, InvoiceType::CreditNote(_) | InvoiceType::DebitNote(_)) {
        builder = builder
            .billing_reference(OriginalInvoiceRef::new("INV-0"))
            .payment_instruction("Correction");
    }
    builder
}

fn simplified() -> InvoiceBuilder {
    builder(InvoiceType::Tax(InvoiceSubType::Simplified))
}

fn sign(invoice: FinalizedInvoice) -> SignedInvoice {
    let signer = InvoiceSigner::from_der(
        include_bytes!("fixtures/sdk-parity/credentials/certificate.der"),
        include_bytes!("fixtures/sdk-parity/credentials/private-key.der"),
    )
    .unwrap();
    invoice.sign(&signer).unwrap()
}

fn issues(error: InvoiceError) -> Vec<(InvoiceField, ValidationKind)> {
    let InvoiceError::Validation(error) = error else {
        panic!("expected validation issues, got {error}");
    };
    error
        .issues()
        .iter()
        .map(|issue| (issue.field(), issue.kind()))
        .collect()
}

const BAD_COUNTER: (InvoiceField, ValidationKind) =
    (InvoiceField::InvoiceCounter, ValidationKind::OutOfRange);
const BAD_HASH: (InvoiceField, ValidationKind) = (
    InvoiceField::PreviousInvoiceHash,
    ValidationKind::InvalidFormat,
);
const OTHER_COUNTER: (InvoiceField, ValidationKind) =
    (InvoiceField::InvoiceCounter, ValidationKind::Mismatch);
const OTHER_HASH: (InvoiceField, ValidationKind) =
    (InvoiceField::PreviousInvoiceHash, ValidationKind::Mismatch);

#[test]
fn first_position_has_counter_one_and_the_official_initial_hash() {
    let first = ChainPosition::first();
    assert_eq!(first.invoice_counter(), 1);
    let initial = first.previous_invoice_hash().as_str();

    // BR-KSA-26 spells out the value, and ZATCA's sample invoice carries it.
    assert!(ZATCA_RULES.contains(&format!(
        "For the first invoice, the previous invoice hash is \\\"{initial}\\\""
    )));
    let sample = parse_finalized_invoice_xml(ZATCA_SAMPLE).unwrap();
    assert_eq!(sample.data().previous_invoice_hash().as_str(), initial);

    // It encodes the hexadecimal digest text of "0", unlike an invoice hash.
    let digest = Sha256::digest(b"0");
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(initial, Base64::encode_string(hex.as_bytes()));
    assert_ne!(initial, Base64::encode_string(&digest));
}

#[test]
fn next_position_follows_the_predecessor() {
    let next = ChainPosition::after(1, hash(HASH)).unwrap();
    assert_eq!(next.invoice_counter(), 2);
    assert_eq!(next.previous_invoice_hash(), &hash(HASH));
    assert_eq!(next, ChainPosition::after(1, hash(HASH)).unwrap());
    assert_ne!(next, ChainPosition::after(2, hash(HASH)).unwrap());
}

#[test]
fn predecessor_counter_needs_a_successor_and_starts_at_one() {
    for counter in [0, u64::MAX] {
        let error = ChainPosition::after(counter, hash(HASH)).unwrap_err();
        assert_eq!(issues(error), [BAD_COUNTER], "{counter}");
    }
    let last = ChainPosition::after(u64::MAX - 1, hash(HASH)).unwrap();
    assert_eq!(last.invoice_counter(), u64::MAX);
}

#[test]
fn predecessor_hash_must_be_a_base64_sha256_digest() {
    let hex = "d85f28e9026c288200e2b7d5cfc9de806a030abe45620661e80d6b500c48979a";
    let nested = Base64::encode_string(hex.as_bytes());
    for value in [
        "hash",
        hex,
        // The initial hash is not the hash of an invoice; neither is the same encoding of another.
        ChainPosition::first().previous_invoice_hash().as_str(),
        &nested,
        // Missing padding, base64url, non-canonical trailing bits, inner whitespace.
        &HASH[..43],
        "-_8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=",
        "2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5p=",
        "2F8o6QJsKIIA4rfVz8neg GoDCr5FYgZh6A1rUAxIl5o=",
        // 31 and 33 bytes.
        &Base64::encode_string(&[7; 31]),
        &Base64::encode_string(&[7; 33]),
    ] {
        let error = ChainPosition::after(1, hash(value)).unwrap_err();
        assert_eq!(issues(error), [BAD_HASH], "{value}");
    }
    // Both problems are reported at once.
    let error = ChainPosition::after(0, hash("hash")).unwrap_err();
    assert_eq!(issues(error), [BAD_COUNTER, BAD_HASH]);
}

#[test]
fn builder_takes_both_values_from_the_position() {
    let position = ChainPosition::after(41, hash(HASH)).unwrap();
    let invoice = simplified()
        .chain_position(position.clone())
        .build()
        .unwrap();
    assert_eq!(invoice.data().invoice_counter(), 42);
    assert_eq!(invoice.data().previous_invoice_hash(), &hash(HASH));
    invoice.ensure_chain_position(&position).unwrap();

    // The XML carries them too.
    let parsed = parse_finalized_invoice_xml(&invoice.to_xml().unwrap()).unwrap();
    parsed.ensure_chain_position(&position).unwrap();

    // The last position wins, as for every other setter.
    let invoice = simplified()
        .chain_position(position)
        .chain_position(ChainPosition::first())
        .build()
        .unwrap();
    invoice
        .ensure_chain_position(&ChainPosition::first())
        .unwrap();
}

#[test]
fn builder_rejects_separate_values_that_differ_from_the_position() {
    let position = ChainPosition::after(41, hash(HASH)).unwrap();
    let other = hash(&Base64::encode_string(&[7; 32]));
    // In either order.
    for builder in [
        simplified()
            .invoice_counter(41)
            .chain_position(position.clone()),
        simplified()
            .chain_position(position.clone())
            .invoice_counter(41),
    ] {
        assert_eq!(issues(builder.build().unwrap_err()), [OTHER_COUNTER]);
    }
    let error = simplified()
        .chain_position(position.clone())
        .previous_invoice_hash(other.clone())
        .build()
        .unwrap_err();
    assert_eq!(issues(error), [OTHER_HASH]);
    // Reported with the other problems of the invoice.
    let error = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .chain_position(position.clone())
        .invoice_counter(1)
        .previous_invoice_hash(other)
        .build()
        .unwrap_err();
    let found = issues(error);
    assert_eq!(found[..2], [OTHER_COUNTER, OTHER_HASH]);
    assert!(found.contains(&(InvoiceField::Id, ValidationKind::Missing)));

    // Equal values do not conflict.
    simplified()
        .invoice_counter(42)
        .previous_invoice_hash(hash(HASH))
        .chain_position(position)
        .build()
        .unwrap();
}

#[test]
fn a_mismatch_reports_counter_and_hash_independently() {
    let position = ChainPosition::after(41, hash(HASH)).unwrap();
    let other = hash(&Base64::encode_string(&[7; 32]));
    let check = |counter, previous: &InvoiceHash| {
        let invoice = simplified()
            .invoice_counter(counter)
            .previous_invoice_hash(previous.clone())
            .build()
            .unwrap();
        invoice.ensure_chain_position(&position)
    };
    check(42, &hash(HASH)).unwrap();
    assert_eq!(issues(check(42, &other).unwrap_err()), [OTHER_HASH]);
    assert_eq!(
        issues(check(41, &other).unwrap_err()),
        [OTHER_COUNTER, OTHER_HASH]
    );

    // The bindings see the counters in the structured details.
    let error = Error::from(check(u64::MAX, &hash(HASH)).unwrap_err());
    assert_eq!(error.kind(), ErrorKind::Validation);
    assert_eq!(
        serde_json::from_str::<Value>(&error.details_json()).unwrap(),
        json!({"type": "invoice_validation", "issues": [{
            "field": "invoice_counter", "kind": "mismatch", "line_item_index": null,
            "supplied": "18446744073709551615", "expected": "42"
        }]})
    );
}

#[test]
fn one_chain_spans_every_kind_of_document() {
    use InvoiceSubType::{Simplified, Standard};
    let mut position = ChainPosition::first();
    for (index, kind) in [
        InvoiceType::Tax(Standard),
        InvoiceType::Tax(Simplified),
        InvoiceType::CreditNote(Simplified),
        InvoiceType::DebitNote(Standard),
        InvoiceType::Prepayment(Standard),
        InvoiceType::CreditNote(Standard),
        InvoiceType::DebitNote(Simplified),
    ]
    .into_iter()
    .enumerate()
    {
        let signed = sign(
            builder(kind)
                .chain_position(position.clone())
                .build()
                .unwrap(),
        );
        assert_eq!(signed.data().invoice_counter(), index as u64 + 1);
        signed.ensure_chain_position(&position).unwrap();

        // The library's own PIH stage agrees with the position.
        let options = ZatcaValidationOptions {
            previous_invoice_hash: Some(position.previous_invoice_hash().clone()),
            evaluated_at: Some(
                chrono::DateTime::parse_from_rfc3339("2024-01-01T15:30:00+03:00").unwrap(),
            ),
        };
        let report = Validator::new()
            .validate_zatca(signed.xml(), &options)
            .unwrap();
        let stage = report
            .stages
            .iter()
            .find(|stage| stage.stage == ZatcaStage::PreviousInvoiceHash)
            .unwrap();
        assert_eq!(stage.status, ZatcaStageStatus::Completed);
        assert!(stage.findings.is_empty(), "{:?}", stage.findings);

        // A position from the invoice, from its parsed XML and from stored values is the same.
        let next = ChainPosition::after_invoice(&signed).unwrap();
        let parsed = parse_signed_invoice_xml(signed.xml()).unwrap();
        assert_eq!(ChainPosition::after_invoice(&parsed).unwrap(), next);
        let stored = signed.invoice_hash().clone();
        assert_eq!(
            ChainPosition::after(signed.data().invoice_counter(), stored).unwrap(),
            next
        );
        assert_eq!(
            issues(signed.ensure_chain_position(&next).unwrap_err()),
            [OTHER_COUNTER, OTHER_HASH]
        );
        position = next;
    }
}

#[test]
fn a_signed_predecessor_with_counter_zero_is_refused() {
    let signed = sign(common::dummy_finalized_invoice());
    assert_eq!(signed.data().invoice_counter(), 0);
    let error = ChainPosition::after_invoice(&signed).unwrap_err();
    assert_eq!(issues(error), [BAD_COUNTER]);
}

proptest! {
    #[test]
    fn after_adds_one_and_keeps_the_hash(counter in 1..u64::MAX, digest: [u8; 32]) {
        let previous = hash(&Base64::encode_string(&digest));
        let position = ChainPosition::after(counter, previous.clone()).unwrap();
        prop_assert_eq!(position.invoice_counter() - 1, counter);
        prop_assert_eq!(position.previous_invoice_hash(), &previous);
        prop_assert_ne!(position, ChainPosition::first());
    }

    #[test]
    fn a_chain_has_no_gaps_and_no_repeats(digests in prop::collection::vec(any::<[u8; 32]>(), 1..40)) {
        let mut position = ChainPosition::first();
        for (index, digest) in digests.iter().enumerate() {
            prop_assert_eq!(position.invoice_counter(), index as u64 + 1);
            let own = hash(&Base64::encode_string(digest));
            position = ChainPosition::after(position.invoice_counter(), own.clone()).unwrap();
            prop_assert_eq!(position.previous_invoice_hash(), &own);
        }
    }

    #[test]
    fn only_32_byte_digests_are_hashes(bytes in prop::collection::vec(any::<u8>(), 1..80)) {
        let accepted = ChainPosition::after(1, hash(&Base64::encode_string(&bytes))).is_ok();
        prop_assert_eq!(accepted, bytes.len() == 32);
    }

    #[test]
    fn any_text_is_either_canonical_or_refused(text in "[A-Za-z0-9+/]{42,44}={0,2}") {
        if let Ok(position) = ChainPosition::after(1, hash(&text)) {
            let decoded = Base64::decode_vec(&text).unwrap();
            prop_assert_eq!(decoded.len(), 32);
            prop_assert_eq!(Base64::encode_string(&decoded), position.previous_invoice_hash().as_str());
        }
    }
}
