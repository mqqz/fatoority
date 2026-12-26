//! The invoice hash: what the embedded, computed and previous hashes mean.
mod common;

use base64ct::{Base64, Encoding};
use fatoora_core::invoice::xml::parse::{parse_finalized_invoice_xml, parse_signed_invoice_xml};
use fatoora_core::invoice::{
    InvoiceError, InvoiceField, InvoiceHash, ValidationKind, compute_invoice_hash,
};
use sha2::{Digest, Sha256};

const FIRST: &str =
    "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";
/// Signed by ZATCA's SDK, with the hash that the SDK printed for each.
const SDK_SIGNED: [(&str, &str); 2] = [
    (
        include_str!("fixtures/sdk-parity/cases/standard-invoice/sdk-signed.xml"),
        "XnojNFGYVaNWwqEh3NRN09p8Irx6n0H8ldi+A+XoRyg=",
    ),
    (
        include_str!("fixtures/sdk-parity/cases/simplified-invoice/sdk-signed.xml"),
        "aqY8frWKpauDQqXCsdne5hYwMQCo1DUUNKLfSAtT2mg=",
    ),
];

/// Replaces the only occurrence, so that a mutation cannot silently do nothing.
fn replace_once(xml: &str, from: &str, to: &str) -> String {
    assert_eq!(xml.matches(from).count(), 1, "{from}");
    xml.replace(from, to)
}

#[test]
fn embedded_and_computed_hashes_of_an_imported_invoice_match_the_sdk() {
    for (xml, expected) in SDK_SIGNED {
        let signed = parse_signed_invoice_xml(xml).unwrap();
        assert_eq!(signed.xml(), xml);
        assert_eq!(signed.embedded_invoice_hash().as_str(), expected);
        assert_eq!(signed.compute_invoice_hash().unwrap().as_str(), expected);
        assert_eq!(compute_invoice_hash(xml).unwrap().as_str(), expected);
        assert_eq!(
            signed.signed_properties().invoice_hash(),
            signed.embedded_invoice_hash()
        );
    }
}

#[test]
fn signing_and_adding_a_qr_code_keep_the_hash() {
    for (kind, invoice) in common::parity_invoices() {
        let unsigned = invoice.to_xml().unwrap();
        let hash = invoice.compute_invoice_hash().unwrap();
        assert_eq!(compute_invoice_hash(&unsigned).unwrap(), hash, "{kind}");

        let signed = invoice.sign(&common::fixture_signer()).unwrap();
        assert_ne!(signed.xml(), unsigned, "{kind}");
        assert_eq!(signed.embedded_invoice_hash(), &hash, "{kind}");
        assert_eq!(signed.compute_invoice_hash().unwrap(), hash, "{kind}");
        assert_eq!(compute_invoice_hash(signed.xml()).unwrap(), hash, "{kind}");

        let again = parse_signed_invoice_xml(signed.xml()).unwrap();
        assert_eq!(again.xml(), signed.xml(), "{kind}");
        assert_eq!(again.embedded_invoice_hash(), &hash, "{kind}");
    }
}

/// Clearance replaces the signature and the QR code. The replacement here is synthetic: it
/// only shows that those parts do not affect the hash.
#[test]
fn replacing_the_signature_and_qr_code_keeps_the_hash() {
    let [(xml, hash), _] = SDK_SIGNED;
    let doc = roxmltree::Document::parse(xml).unwrap();
    let mut replaced = xml.to_owned();
    let mut parts: Vec<_> = doc
        .descendants()
        .filter(|node| {
            node.tag_name().name() == "SignatureValue"
                || (node.tag_name().name() == "EmbeddedDocumentBinaryObject"
                    && node
                        .ancestors()
                        .nth(2)
                        .unwrap()
                        .children()
                        .any(|id| id.text() == Some("QR")))
        })
        .filter_map(|node| node.first_child())
        .map(|text| text.range())
        .collect();
    assert_eq!(parts.len(), 2);
    parts.sort_by_key(|range| std::cmp::Reverse(range.start));
    for range in parts {
        replaced.replace_range(range, "c3ludGhldGlj");
    }

    assert_ne!(replaced, xml);
    assert_eq!(compute_invoice_hash(&replaced).unwrap().as_str(), hash);
    // The hash alone is no evidence of a valid signature.
    assert!(parse_signed_invoice_xml(&replaced).is_err());
}

#[test]
fn changing_hashed_content_changes_the_computed_hash_and_fails_the_import() {
    let [(xml, hash), _] = SDK_SIGNED;
    for changed in [
        xml.replace("INV-STD-1001", "INV-STD-1002"),
        // Whitespace between hashed elements counts too.
        replace_once(xml, "<cbc:ID>INV-STD-1001", " <cbc:ID>INV-STD-1001"),
    ] {
        assert_ne!(changed, xml);
        assert_ne!(compute_invoice_hash(&changed).unwrap().as_str(), hash);
        assert!(parse_signed_invoice_xml(&changed).is_err());
    }
}

#[test]
fn import_rejects_an_embedded_hash_that_does_not_match_the_content() {
    let [(xml, hash), _] = SDK_SIGNED;
    let other = Base64::encode_string(&[0; 32]);
    let changed = replace_once(xml, hash, &other);
    // Computing ignores the embedded value; importing compares the two.
    assert_eq!(compute_invoice_hash(&changed).unwrap().as_str(), hash);
    let error = parse_signed_invoice_xml(&changed).unwrap_err();
    assert!(error.to_string().contains("SIGNATURE_DIGEST"), "{error}");
}

#[test]
fn an_unsigned_import_hashes_the_regenerated_xml() {
    let [(source, hash), _] = SDK_SIGNED;
    let reformatted = replace_once(source, "<cbc:ID>INV-STD-1001", " <cbc:ID>INV-STD-1001");
    let invoice = parse_finalized_invoice_xml(&reformatted).unwrap();
    let computed = invoice.compute_invoice_hash().unwrap();
    assert_eq!(
        computed,
        compute_invoice_hash(&invoice.to_xml().unwrap()).unwrap()
    );
    assert_ne!(computed, compute_invoice_hash(&reformatted).unwrap());
    assert_ne!(compute_invoice_hash(&reformatted).unwrap().as_str(), hash);
}

#[test]
fn the_invoice_hash_is_not_a_checksum_of_the_file() {
    for (xml, hash) in SDK_SIGNED {
        assert_ne!(Base64::encode_string(&Sha256::digest(xml)), hash);
    }
}

#[test]
fn the_first_previous_hash_and_a_computed_hash_have_different_forms() {
    // The first value is the Base64 of hexadecimal text; a computed hash is that of 32 bytes.
    let hexadecimal = format!("{:x}", Sha256::digest("0"));
    assert_eq!(Base64::encode_string(hexadecimal.as_bytes()), FIRST);
    assert_eq!(FIRST.len(), 88);
    assert_eq!(InvoiceHash::parse_strict(FIRST).unwrap().as_str(), FIRST);

    for (xml, _) in SDK_SIGNED {
        let signed = parse_signed_invoice_xml(xml).unwrap();
        let hash = signed.embedded_invoice_hash();
        assert_eq!(hash.as_str().len(), 44);
        assert_eq!(Base64::decode_vec(hash.as_str()).unwrap().len(), 32);
        assert_eq!(&InvoiceHash::parse_strict(hash.as_str()).unwrap(), hash);
    }
}

#[test]
fn an_ordinary_previous_hash_is_carried_unchanged() {
    let previous = common::dummy_finalized_invoice()
        .compute_invoice_hash()
        .unwrap();
    let template = common::dummy_finalized_invoice().to_xml().unwrap();
    let next = replace_once(&template, FIRST, previous.as_str());
    let next = parse_finalized_invoice_xml(&next).unwrap();
    assert_eq!(next.data().previous_invoice_hash(), &previous);
    // The previous hash is part of the hashed content, which is what links the invoices.
    assert_ne!(next.compute_invoice_hash().unwrap(), previous);
}

#[test]
fn strict_parsing_accepts_only_the_two_hash_forms() {
    let digest = Base64::encode_string(&[7; 32]);
    let padded = format!(" {digest}\n");
    assert_eq!(InvoiceHash::parse_strict(padded).unwrap().as_str(), digest);

    let kind = |value: &str| match InvoiceHash::parse_strict(value).unwrap_err() {
        InvoiceError::Validation(error) => {
            let [issue] = error.issues() else {
                panic!("one issue expected: {error}")
            };
            assert_eq!(issue.field(), InvoiceField::PreviousInvoiceHash);
            issue.kind()
        }
        other => panic!("{other}"),
    };
    assert_eq!(kind(" \n"), ValidationKind::Empty);
    for value in [
        "hash",
        // The output of `sha256sum`.
        "5feceb66ffc86f38d952786c6d696c79c2dbc239dd4e91b46729d73a27fb57e9",
        digest.trim_end_matches('='),
        &Base64::encode_string(&[7; 31]),
        &Base64::encode_string(&[7; 64]),
    ] {
        assert_eq!(kind(value), ValidationKind::InvalidFormat, "{value}");
        // The lenient parser keeps reading such documents.
        assert_eq!(InvoiceHash::parse(value).unwrap().as_str(), value);
    }
}

#[test]
#[allow(deprecated)]
fn former_names_return_the_same_values() {
    let invoice = common::dummy_finalized_invoice();
    let hash = invoice.compute_invoice_hash().unwrap();
    assert_eq!(invoice.hash().unwrap(), hash);
    let signed = invoice.sign(&common::fixture_signer()).unwrap();
    assert_eq!(signed.hash().unwrap(), hash);
    assert_eq!(signed.invoice_hash(), signed.embedded_invoice_hash());
    assert_eq!(
        fatoora_core::invoice::hash_xml(signed.xml()).unwrap(),
        compute_invoice_hash(signed.xml()).unwrap()
    );
}
