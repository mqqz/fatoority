//! The invoice hash: what the stored, computed and previous hashes mean.
mod common;

use base64ct::{Base64, Encoding};
use fatoora_core::invoice::compute_invoice_hash;
use fatoora_core::invoice::xml::XmlFormat;
use fatoora_core::invoice::xml::parse::ParseError;
use fatoora_core::invoice::{FinalizedInvoice, SignedInvoice};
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
fn stored_and_computed_hashes_of_an_imported_invoice_match_the_sdk() {
    for (xml, expected) in SDK_SIGNED {
        let signed = SignedInvoice::from_xml(xml).unwrap();
        assert_eq!(signed.xml(), xml);
        assert_eq!(signed.invoice_hash().as_str(), expected);
        assert_eq!(signed.compute_invoice_hash().unwrap().as_str(), expected);
        assert_eq!(compute_invoice_hash(xml).unwrap().as_str(), expected);
        assert_eq!(
            signed.signed_properties().invoice_hash(),
            signed.invoice_hash()
        );
    }
}

/// The hashes are those that ZATCA's SDK 238-R3.4.8 printed for these files, with
/// `fatoora -generateHash -invoice <file>`. What we signed from each of them passed
/// `fatoora -validate -invoice <file>` when that was run by hand; the test does not run the SDK.
#[test]
fn line_ends_are_hashed_like_the_sdk() {
    const SIMPLIFIED: &str = include_str!("fixtures/sdk-parity/cases/simplified-invoice/input.xml");
    const ID: &str = "<cbc:ID>INV-1</cbc:ID>";
    let [_, (_, plain)] = SDK_SIGNED;
    for (from, to, hash) in [
        // A lone CR next to a reference.
        (
            "Acme Inc",
            "Acme\r&amp; Sons",
            "v8hvhkfcHVXnAJDNDq9n6RG+vxVLKD+WCINAGw9g6AE=",
        ),
        (
            "Acme Inc",
            "Acme &amp;\r",
            "TFSPRnkvpc9nyuC0+/QAdNFScHPqjfXnxbSzYg0RnuM=",
        ),
        (
            ID,
            "<?x a\r\nb?><cbc:ID>INV-1</cbc:ID>",
            "LFjAItl1/SxbLv4awP2NoM+hvko4xxrAw420GKX2yww=",
        ),
        // These were right before.
        (
            "Acme Inc",
            "Acme\r\n&amp; Sons\r\n",
            "cVMeGTejIyH9a9gjTWIqht9Tlg37zi+VHzvXYmxZlQ4=",
        ),
        (
            "Acme Inc",
            "Acme\rInc\r",
            "8P8eEtUBsGhwMSJXaboiNg9+vV/Jz+m5lWH+zq82mCs=",
        ),
        (
            "Acme Inc",
            "Acme &#13;",
            "buAwrEdQ8GJiG7r5gTilwS5UyjqAG7ZFAt5I0sZK2mI=",
        ),
        ("\n", "\r\n", plain),
        ("\n", "\r", plain),
    ] {
        assert!(SIMPLIFIED.contains(from));
        let xml = SIMPLIFIED.replace(from, to);
        assert_eq!(compute_invoice_hash(&xml).unwrap().as_str(), hash, "{to:?}");
        let signed = common::fixture_signer().sign_xml(&xml).unwrap();
        let signed = SignedInvoice::from_xml(&signed).unwrap();
        assert_eq!(signed.invoice_hash().as_str(), hash, "{to:?}");
    }
}

/// The file was made by hand with ZATCA's SDK 238-R3.4.8:
/// 1. In `sdk-parity/cases/simplified-invoice/input.xml`, "Acme Inc" became
///    "Acme\r&amp; Sons", the name of the first item "Tea &amp;\r", and `<?x a\r\nb?>` was
///    put before `<cbc:ID>INV-1</cbc:ID>`.
/// 2. `fatoora -sign -invoice <file> -signedInvoice <signed file>`. The SDK writes LF.
/// 3. In the signed file, these three places got their CR or CRLF back.
/// 4. `fatoora -validate -invoice <signed file>` passed.
#[test]
fn an_sdk_signature_is_valid_with_other_line_ends() {
    let xml = include_str!("fixtures/line-ends/sdk-signed.xml");
    for part in ["Acme\r&amp; Sons", "Tea &amp;\r<", "<?x a\r\nb?>"] {
        assert_eq!(xml.matches(part).count(), 1, "{part:?}");
    }
    let signed = SignedInvoice::from_xml(xml).unwrap();
    assert_eq!(
        signed.compute_invoice_hash().unwrap().as_str(),
        "KXYCXXxteQP9HZgNUBmpkRMNHgOuDoHjUsLh/PSNF7s="
    );
    assert_eq!(signed.data().seller().name(), "Acme\n& Sons");
}

#[test]
fn signing_and_adding_a_qr_code_keep_the_hash() {
    for (kind, invoice) in common::parity_invoices() {
        let unsigned = invoice.to_xml().unwrap();
        let hash = invoice.compute_invoice_hash().unwrap();
        assert_eq!(compute_invoice_hash(&unsigned).unwrap(), hash, "{kind}");

        let signed = invoice.sign(&common::fixture_signer()).unwrap();
        assert_ne!(signed.xml(), unsigned, "{kind}");
        assert_eq!(signed.invoice_hash(), &hash, "{kind}");
        assert_eq!(signed.compute_invoice_hash().unwrap(), hash, "{kind}");
        assert_eq!(compute_invoice_hash(signed.xml()).unwrap(), hash, "{kind}");

        let again = SignedInvoice::from_xml(signed.xml()).unwrap();
        assert_eq!(again.xml(), signed.xml(), "{kind}");
        assert_eq!(again.invoice_hash(), &hash, "{kind}");
    }
}

/// The bytes of `to_xml` are compared with files in `sdk_parity.rs`. This derives the compact
/// form from them, so it pins those bytes too.
#[test]
fn the_compact_format_has_its_own_bytes_and_its_own_hash() {
    let signer = common::fixture_signer();
    for (kind, invoice) in common::parity_invoices() {
        let indented = invoice.to_xml().unwrap();
        let (declaration, content) = indented.split_once('\n').unwrap();
        let content: String = content.lines().map(|line| line.trim_start()).collect();
        let compact = invoice.to_xml_with_format(XmlFormat::Compact).unwrap();
        assert_eq!(compact, format!("{declaration}\n{content}"), "{kind}");

        // Both can be signed, but only `to_xml` gives the hash of the typed invoice.
        let hash = invoice.compute_invoice_hash().unwrap();
        for (xml, same) in [(indented, true), (compact, false)] {
            let signed = SignedInvoice::from_xml(&signer.sign_xml(&xml).unwrap()).unwrap();
            assert_eq!(
                signed.invoice_hash(),
                &compute_invoice_hash(&xml).unwrap(),
                "{kind}"
            );
            assert_eq!(signed.invoice_hash() == &hash, same, "{kind}");
        }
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
    assert!(SignedInvoice::from_xml(&replaced).is_err());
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
        assert!(SignedInvoice::from_xml(&changed).is_err());
    }
}

#[test]
fn import_rejects_a_stored_hash_that_does_not_match_the_content() {
    let [(xml, hash), _] = SDK_SIGNED;
    let other = Base64::encode_string(&[0; 32]);
    let changed = replace_once(xml, hash, &other);
    // Computing ignores the stored value; importing compares the two.
    assert_eq!(compute_invoice_hash(&changed).unwrap().as_str(), hash);
    let error = SignedInvoice::from_xml(&changed).unwrap_err();
    let ParseError::Integrity(finding) = error else {
        panic!("{error:?}");
    };
    assert_eq!(finding.code, "SIGNATURE_DIGEST");
}

#[test]
fn an_unsigned_import_hashes_the_regenerated_xml() {
    let [(source, hash), _] = SDK_SIGNED;
    let reformatted = replace_once(source, "<cbc:ID>INV-STD-1001", " <cbc:ID>INV-STD-1001");
    let invoice = FinalizedInvoice::from_xml(&reformatted).unwrap();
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
    let digest = Sha256::digest("0");
    let hexadecimal: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(Base64::encode_string(hexadecimal.as_bytes()), FIRST);
    assert_eq!(FIRST.len(), 88);

    for (xml, _) in SDK_SIGNED {
        let signed = SignedInvoice::from_xml(xml).unwrap();
        let hash = signed.invoice_hash();
        assert_eq!(hash.as_str().len(), 44);
        assert_eq!(Base64::decode_vec(hash.as_str()).unwrap().len(), 32);
    }
}

#[test]
fn an_ordinary_previous_hash_is_carried_unchanged() {
    let previous = common::dummy_finalized_invoice()
        .compute_invoice_hash()
        .unwrap();
    let template = common::dummy_finalized_invoice().to_xml().unwrap();
    let next = replace_once(&template, FIRST, previous.as_str());
    let next = FinalizedInvoice::from_xml(&next).unwrap();
    assert_eq!(next.data().previous_invoice_hash(), &previous);
    // The previous hash is part of the hashed content, which is what links the invoices.
    assert_ne!(next.compute_invoice_hash().unwrap(), previous);
}

#[test]
#[allow(deprecated)]
fn former_names_return_the_same_values() {
    let invoice = common::dummy_finalized_invoice();
    let hash = invoice.compute_invoice_hash().unwrap();
    assert_eq!(invoice.hash().unwrap(), hash);
    let signed = invoice.sign(&common::fixture_signer()).unwrap();
    assert_eq!(signed.hash().unwrap(), hash);
    assert_eq!(
        fatoora_core::invoice::hash_xml(signed.xml()).unwrap(),
        compute_invoice_hash(signed.xml()).unwrap()
    );
}
