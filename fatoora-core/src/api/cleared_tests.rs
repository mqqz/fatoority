use super::*;
use crate::ErrorKind;
use crate::api::{HttpResponse, InvoiceOutcome};
use crate::invoice::validation::integrity::cleared::qr_code;
use crate::invoice::xml::canonicalize::properties_preimage;
use ClearedInvoiceProblem as Problem;
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use x509_cert::der::{Decode, Encode};

const SUBMITTED: &str = include_str!("../../tests/fixtures/clearance/submitted.xml");
const SANDBOX: &str = include_str!("../../tests/fixtures/clearance/sandbox-202.json");
const SYNTHETIC: &str = include_str!("../../tests/fixtures/clearance/synthetic-200.json");
const CERTIFICATE: &str = include_str!("../../tests/fixtures/clearance/synthetic-certificate.txt");

fn submitted() -> SignedInvoice {
    SignedInvoice::from_xml(SUBMITTED).unwrap()
}

fn decode(status: u16, body: &Value) -> ValidationResponse {
    let body = body.to_string();
    ValidationResponse::decode_response(
        InvoiceOperation::Clearance,
        &HttpResponse::new(status, [], body.as_bytes()),
    )
    .unwrap()
}

fn sandbox() -> ValidationResponse {
    decode(202, &serde_json::from_str(SANDBOX).unwrap())
}

/// The cleared XML of the sandbox.
fn sandbox_xml() -> String {
    sandbox().cleared_invoice_xml().unwrap().unwrap()
}

fn returning(status: u16, xml: &str) -> ValidationResponse {
    decode(status, &body(xml))
}

fn body(xml: &str) -> Value {
    json!({
        "validationResults": {"status": "PASS"},
        "clearanceStatus": "CLEARED",
        "clearedInvoice": Base64::encode_string(xml.as_bytes()),
    })
}

fn problem(error: &ZatcaError) -> Problem {
    match error {
        ZatcaError::ClearedInvoice { problem, .. } => *problem,
        other => panic!("{other:?}"),
    }
}

/// The problem that matching finds in this XML.
fn mismatch(xml: &str) -> Problem {
    problem(
        &returning(200, xml)
            .match_cleared_invoice(&submitted())
            .unwrap_err(),
    )
}

/// The problem that verifying the signature finds, after matching passed.
fn signature_problem(xml: &str) -> Problem {
    let cleared = returning(200, xml)
        .match_cleared_invoice(&submitted())
        .unwrap()
        .unwrap();
    problem(&cleared.verify_signature().unwrap_err())
}

/// `xml` with the text after the `index`th occurrence of `open` replaced.
fn with_text(xml: &str, open: &str, index: usize, text: &str) -> String {
    let start = xml.match_indices(open).nth(index).unwrap().0 + open.len();
    let end = start + xml[start..].find('<').unwrap();
    format!("{}{text}{}", &xml[..start], &xml[end..])
}

fn text_of<'a>(xml: &'a str, open: &str) -> &'a str {
    let start = xml.find(open).unwrap() + open.len();
    &xml[start..start + xml[start..].find('<').unwrap()]
}

const QR: &str = "<cbc:EmbeddedDocumentBinaryObject mimeCode=\"text/plain\">";

/// `xml` with other values in its QR code.
fn with_qr(xml: &str, values: &[(u8, &[u8])]) -> String {
    let index = xml[..xml.find(">QR</cbc:ID>").unwrap()].matches(QR).count();
    let start = xml.match_indices(QR).nth(index).unwrap().0 + QR.len();
    let end = start + xml[start..].find('<').unwrap();
    let raw = Base64::decode_vec(&xml[start..end]).unwrap();
    let (mut tlv, mut at) = (Vec::new(), 0);
    while at < raw.len() {
        let (tag, end) = (raw[at], at + 2 + usize::from(raw[at + 1]));
        let value = values
            .iter()
            .find(|(changed, _)| *changed == tag)
            .map_or(&raw[at + 2..end], |(_, value)| value);
        tlv.extend([tag, u8::try_from(value.len()).unwrap()]);
        tlv.extend(value);
        at = end;
    }
    with_text(xml, QR, index, &Base64::encode_string(&tlv))
}

/// The sandbox's cleared invoice, signed the way that the simulation signs: with a P-256 key
/// whose certificate is in the XML. The key is only for tests.
fn stamped() -> String {
    let der = Base64::decode_vec(CERTIFICATE.trim()).unwrap();
    let certificate = x509_cert::Certificate::from_der(&der).unwrap();
    let certificate = certificate.tbs_certificate();
    let hash = Base64::decode_vec(submitted().invoice_hash().as_str()).unwrap();
    let signature: Signature = SigningKey::from_slice(&[7; 32]).unwrap().sign(&hash);
    let signature = Base64::encode_string(signature.to_der().as_bytes());
    let hex =
        |bytes: &[u8]| Base64::encode_string(format!("{:x}", Sha256::digest(bytes)).as_bytes());

    let mut xml = sandbox_xml();
    for (open, index, text) in [
        ("<ds:SignatureValue>", 0, signature.clone()),
        ("<ds:X509Certificate>", 0, CERTIFICATE.trim().to_owned()),
        ("<ds:DigestValue>", 2, hex(CERTIFICATE.trim().as_bytes())),
        ("<ds:X509IssuerName>", 0, certificate.issuer().to_string()),
        (
            "<ds:X509SerialNumber>",
            0,
            num_bigint::BigUint::from_bytes_be(certificate.serial_number().as_bytes()).to_string(),
        ),
    ] {
        xml = with_text(&xml, open, index, &text);
    }
    let properties = hex(properties_preimage(&xml).unwrap().as_bytes());
    let key = certificate.subject_public_key_info().to_der().unwrap();
    with_qr(
        &with_text(&xml, "<ds:DigestValue>", 1, &properties),
        &[(7, signature.as_bytes()), (8, &key)],
    )
}

#[test]
fn the_synthetic_fixture_is_the_one_made_here() {
    let made = body(&stamped()).to_string();
    if std::env::var_os("UPDATE_CLEARANCE_FIXTURE").is_some() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/clearance/synthetic-200.json"
        );
        std::fs::write(path, &made).unwrap();
    }
    assert!(
        SYNTHETIC == made,
        "run this test with UPDATE_CLEARANCE_FIXTURE=1"
    );
}

#[test]
fn the_sandbox_answer_matches_the_submitted_invoice() {
    let (response, submitted) = (sandbox(), submitted());
    assert_eq!(response.http_status(), Some(202));
    assert!(!response.validation_results().warning_messages().is_empty());

    let cleared = response.match_cleared_invoice(&submitted).unwrap().unwrap();
    assert_eq!(cleared.uuid(), submitted.uuid());
    assert_eq!(cleared.invoice_hash(), submitted.invoice_hash());
    // ZATCA changed the signature and the QR code, and moved whitespace around them.
    assert_ne!(cleared.xml(), submitted.xml());
    assert_ne!(cleared.qr_code(), submitted.qr_code());
    assert!(cleared.xml().contains(cleared.qr_code()));
    // The exact bytes of the response.
    let bytes = Base64::decode_vec(response.cleared_invoice_base64().unwrap()).unwrap();
    assert_eq!(cleared.xml().as_bytes(), bytes);
    // The certificate in it does not belong to the signature.
    let error = cleared.verify_signature().unwrap_err();
    assert_eq!(problem(&error), Problem::InvalidSignature);
    assert_eq!(error.kind(), ErrorKind::Parse);
    assert_eq!(cleared.clone().into_xml().as_bytes(), bytes);
}

#[test]
fn a_platform_signature_verifies() {
    let cleared = returning(200, &stamped())
        .match_cleared_invoice(&submitted())
        .unwrap()
        .unwrap();
    cleared.verify_signature().unwrap();
}

#[test]
fn a_duplicate_can_have_the_invoice_or_not() {
    let submitted = submitted();
    let duplicate = returning(208, &stamped());
    assert_eq!(duplicate.outcome(), InvoiceOutcome::Duplicate);
    let cleared = duplicate
        .match_cleared_invoice(&submitted)
        .unwrap()
        .unwrap();
    assert_eq!(cleared.xml(), stamped());

    let null =
        json!({"clearedInvoice": null, "validationResults": {}, "clearanceStatus": "CLEARED"});
    for (status, body) in [(208, json!({})), (208, null.clone()), (200, null)] {
        let response = decode(status, &body);
        response.ensure_accepted().unwrap();
        assert_eq!(response.match_cleared_invoice(&submitted).unwrap(), None);
    }
}

/// `None` says that ZATCA did not return the invoice, so it must not hide one that was lost.
#[test]
fn a_duplicate_that_cannot_be_read_is_an_error() {
    let submitted = submitted();
    let whole = body(&stamped());
    let text = whole.to_string();
    let with = |field: &str, value: Value| {
        let mut changed = whole.clone();
        changed[field] = value;
        changed.to_string()
    };
    let clearance = InvoiceOperation::Clearance;
    let duplicate = |body: &str| {
        let decoded = ValidationResponse::decode_response(
            clearance,
            &HttpResponse::new(208, [], body.as_bytes()),
        );
        let response = decoded.unwrap();
        assert_eq!(response.outcome(), InvoiceOutcome::Duplicate, "{body}");
        response
    };
    for body in [
        text[..text.len() - 1].to_owned(),
        format!("\u{feff}{text}"),
        "<html>gateway</html>".into(),
        "[]".into(),
        with("clearedInvoice", json!(5)),
    ] {
        let response = duplicate(&body);
        for error in [
            response.match_cleared_invoice(&submitted).unwrap_err(),
            response.cleared_invoice_xml().unwrap_err(),
        ] {
            assert_eq!(problem(&error), Problem::UnreadableResponse, "{body}");
            assert_eq!(error.http_status(), Some(208));
        }
        // Serialized, it has lost its operation too, so it does not turn into `None`.
        let copy = serde_json::to_string(&response).unwrap();
        let copy: ValidationResponse = serde_json::from_str(&copy).unwrap();
        let error = copy.match_cleared_invoice(&submitted).unwrap_err();
        assert_eq!(problem(&error), Problem::NotClearance);
    }
    // The invoice is kept if only another field is wrong.
    for body in [
        with("clearanceStatus", json!(7)),
        with("validationResults", json!({"errorMessages": "x"})),
    ] {
        let cleared = duplicate(&body).match_cleared_invoice(&submitted).unwrap();
        assert_eq!(cleared.unwrap().xml(), stamped());
    }
    // Nothing is lost here.
    for body in [
        "",
        " \n",
        "{}",
        r#"{"clearedInvoice":null,"clearanceStatus":7}"#,
    ] {
        assert_eq!(
            duplicate(body).match_cleared_invoice(&submitted).unwrap(),
            None
        );
    }
    // A report never has one.
    let reporting = InvoiceOperation::Reporting;
    for body in [&b"<html>"[..], br#"{"clearedInvoice":5}"#] {
        let response =
            ValidationResponse::decode_response(reporting, &HttpResponse::new(409, [], body))
                .unwrap();
        assert_eq!(response.cleared_invoice_xml().unwrap(), None);
    }
}

#[test]
fn only_an_accepted_clearance_has_a_cleared_invoice() {
    let submitted = submitted();
    let xml = sandbox_xml();
    let encoded = body(&xml).to_string();
    for operation in [InvoiceOperation::Reporting, InvoiceOperation::Compliance] {
        let response = ValidationResponse::decode_response(
            operation,
            &HttpResponse::new(200, [], encoded.as_bytes()),
        )
        .unwrap();
        let error = response.match_cleared_invoice(&submitted).unwrap_err();
        assert_eq!(problem(&error), Problem::NotClearance);
        assert_eq!(error.kind(), ErrorKind::Parse);
    }
    // Without an invoice too: only an accepted clearance gives `None`.
    let duplicate = ValidationResponse::decode_response(
        InvoiceOperation::Reporting,
        &HttpResponse::new(409, [], b""),
    );
    let error = duplicate.unwrap().match_cleared_invoice(&submitted);
    assert_eq!(problem(&error.unwrap_err()), Problem::NotClearance);
    let detached: ValidationResponse = serde_json::from_str(&encoded).unwrap();
    let error = detached.match_cleared_invoice(&submitted).unwrap_err();
    assert_eq!(problem(&error), Problem::NotClearance);

    let mut rejected = body(&xml);
    rejected["clearanceStatus"] = json!("NOT_CLEARED");
    let mut contradictory = body(&xml);
    contradictory["validationResults"]["status"] = json!("ERROR");
    let mut without = rejected.clone();
    without["clearedInvoice"] = json!(null);
    for body in [rejected, contradictory, without] {
        let response = decode(200, &body);
        match response.match_cleared_invoice(&submitted).unwrap_err() {
            ZatcaError::NotAccepted(kept) => assert_eq!(*kept, response),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn unreadable_content_is_told_apart() {
    let submitted = submitted();
    for (encoded, expected) in [
        ("%%%", Problem::InvalidBase64),
        ("", Problem::InvalidText),
        ("/w==", Problem::InvalidText),
        ("AA==", Problem::InvalidText),
        ("PEludm9pY2U+", Problem::InvalidXml),
        ("PGh0bWwvPg==", Problem::FieldMismatch(InvoiceField::Uuid)),
    ] {
        let mut body = body("");
        body["clearedInvoice"] = json!(encoded);
        let error = decode(200, &body)
            .match_cleared_invoice(&submitted)
            .unwrap_err();
        assert_eq!(problem(&error), expected, "{encoded}");
    }
    // XML that parses, but has no canonical form to calculate the hash from.
    let relative = sandbox_xml().replacen("<cbc:ID>INV", "<cbc:ID xmlns:x=\"relative\">INV", 1);
    assert_eq!(mismatch(&relative), Problem::InvalidXml);
}

#[test]
fn another_document_is_named_by_its_first_different_field() {
    let xml = sandbox_xml();
    for (old, new, field) in [
        ("8e6000cf", "8e6000ce", InvoiceField::Uuid),
        ("INV-0-1", "INV-0-2", InvoiceField::Id),
        ("12:30:00Z<", "12:30:01Z<", InvoiceField::IssueDateTime),
        ("<cbc:UUID>0<", "<cbc:UUID>1<", InvoiceField::InvoiceCounter),
        ("Acme Inc", "Acme Ltd", InvoiceField::Seller),
        (
            "<cbc:CompanyID>399",
            "<cbc:CompanyID>398",
            InvoiceField::Seller,
        ),
        (
            "<cac:AccountingCustomerParty>",
            "<cac:AccountingCustomerParty><cac:Party><cac:PartyLegalEntity><cbc:RegistrationName>Other</cbc:RegistrationName></cac:PartyLegalEntity></cac:Party>",
            InvoiceField::Buyer,
        ),
    ] {
        let changed = xml.replacen(old, new, 1);
        assert_ne!(changed, xml, "{old}");
        assert_eq!(mismatch(&changed), Problem::FieldMismatch(field), "{old}");
    }
}

#[test]
fn any_other_change_of_the_content_is_an_invoice_hash_mismatch() {
    let xml = stamped();
    for (old, new) in [
        ("<cbc:Name>Item", "<cbc:Name>Other"),
        ("name=\"0100000\"", "name=\"0100001\""),
        ("</Invoice>", " </Invoice>"),
    ] {
        let changed = xml.replacen(old, new, 1);
        assert_ne!(changed, xml, "{old}");
        assert_eq!(mismatch(&changed), Problem::InvoiceHashMismatch, "{old}");
    }
}

/// Two more signatures over the submitted invoice, made with the key that signed it.
fn signatures_by_the_taxpayer() -> [String; 2] {
    use k256::ecdsa::{Signature, VerifyingKey, signature::Verifier};
    use k256::pkcs8::DecodePrivateKey;
    let der =
        include_bytes!("../../tests/fixtures/sdk-parity/credentials/private-key.der").as_slice();
    let key = k256::SecretKey::from_pkcs8_der(der).unwrap();
    let hash = Base64::decode_vec(submitted().invoice_hash().as_str()).unwrap();
    let (first, _) = ecdsa::hazmat::sign_prehashed_rfc6979::<k256::Secp256k1, k256::sha2::Sha256>(
        &key.to_nonzero_scalar(),
        &Sha256::digest(&hash),
        b"another nonce",
    );
    let first: Signature = first.normalize_s();
    VerifyingKey::from(key.public_key())
        .verify(&hash, &first)
        .unwrap();
    let (r, s) = first.split_scalars();
    let second = Signature::from_scalars(r, -s).unwrap();
    [first, second].map(|signature| Base64::encode_string(signature.to_der().as_bytes()))
}

#[test]
fn a_new_signature_is_required() {
    let submitted = submitted();
    // The submitted invoice, sent back without a new signature.
    assert_eq!(mismatch(submitted.xml()), Problem::MissingSignature);
    let xml = sandbox_xml();
    let end = "</ext:UBLExtensions>";
    let extension =
        &xml[xml.find("<ext:UBLExtensions>").unwrap()..xml.find(end).unwrap() + end.len()];
    assert_eq!(
        mismatch(&xml.replace(extension, "")),
        Problem::MissingSignature
    );

    // A second signature of the same key, with another nonce or in its other form, is not new.
    for signature in signatures_by_the_taxpayer() {
        assert_ne!(signature, submitted.signature());
        let signed_again = with_text(submitted.xml(), "<ds:SignatureValue>", 0, &signature);
        let signed_again = with_qr(&signed_again, &[(7, signature.as_bytes())]);
        assert_eq!(mismatch(&signed_again), Problem::MissingSignature);
    }

    // The guideline speaks of an additional signature. Both are allowed, but not checked.
    let start = xml.find("<sac:SignatureInformation>").unwrap();
    let end = "</sac:SignatureInformation>";
    let information = &xml[start..xml.find(end).unwrap() + end.len()];
    let own = with_text(information, "<ds:SignatureValue>", 0, submitted.signature());
    let both = xml.replacen(information, &format!("{own}{information}"), 1);
    assert_eq!(signature_problem(&both), Problem::UnsupportedSignature);
}

#[test]
fn a_wrapped_signature_is_the_same_signature() {
    let wrap = |xml: &str| {
        let value = text_of(xml, "<ds:SignatureValue>");
        let wrapped = format!("\n{}\r\n  {}\n", &value[..40], &value[40..]);
        with_text(xml, "<ds:SignatureValue>", 0, &wrapped)
    };
    returning(200, &wrap(&stamped()))
        .match_cleared_invoice(&submitted())
        .unwrap()
        .unwrap()
        .verify_signature()
        .unwrap();
    assert_eq!(mismatch(&wrap(SUBMITTED)), Problem::MissingSignature);
}

#[test]
fn a_signature_that_does_not_belong_is_invalid() {
    let xml = stamped();
    // Real P-256 signatures, by another key and over another hash.
    let hash = Base64::decode_vec(submitted().invoice_hash().as_str()).unwrap();
    for (key, message) in [([8; 32], hash.as_slice()), ([7; 32], &[0; 32])] {
        let signature: Signature = SigningKey::from_slice(&key).unwrap().sign(message);
        let signature = Base64::encode_string(signature.to_der().as_bytes());
        let forged = with_text(&xml, "<ds:SignatureValue>", 0, &signature);
        let forged = with_qr(&forged, &[(7, signature.as_bytes())]);
        assert_eq!(signature_problem(&forged), Problem::InvalidSignature);
    }
    let other = Base64::encode_string("0".repeat(64).as_bytes());
    for (open, index, text) in [
        // Another invoice hash, signed properties hash, certificate hash and serial number.
        (
            "<ds:DigestValue>",
            0,
            submitted().invoice_hash().as_str().replace('a', "b"),
        ),
        ("<ds:DigestValue>", 1, other.clone()),
        ("<ds:X509SerialNumber>", 0, "1".to_owned()),
        ("<ds:DigestValue>", 2, other),
    ] {
        let changed = with_text(&xml, open, index, &text);
        assert_eq!(
            signature_problem(&changed),
            Problem::InvalidSignature,
            "{open} {index}"
        );
    }
    // Not even an ECDSA signature.
    let broken = with_text(&xml, "<ds:SignatureValue>", 0, "AAAA");
    let broken = with_qr(&broken, &[(7, b"AAAA")]);
    assert_eq!(signature_problem(&broken), Problem::InvalidSignature);
    // A good signature of the other curve, by the wrong key.
    let submitted = submitted();
    let own = with_text(&xml, "<ds:SignatureValue>", 0, submitted.signature());
    let swapped = xml.replacen(
        text_of(&xml, "<ds:X509Certificate>"),
        text_of(&sandbox_xml(), "<ds:X509Certificate>"),
        1,
    );
    assert_eq!(signature_problem(&swapped), Problem::InvalidSignature);
    assert_eq!(mismatch(&own), Problem::MissingSignature);
}

#[test]
fn an_unknown_kind_of_signature_is_unsupported() {
    let xml = stamped();
    // The issuer name can be written in more than one way.
    let issuer = with_text(&xml, "<ds:X509IssuerName>", 0, "CN=Other");
    let digest = Sha256::digest(properties_preimage(&issuer).unwrap().as_bytes());
    let digest = Base64::encode_string(format!("{digest:x}").as_bytes());
    let issuer = with_text(&issuer, "<ds:DigestValue>", 1, &digest);
    assert_eq!(signature_problem(&issuer), Problem::UnsupportedSignature);
    for (old, new) in [
        ("ecdsa-sha256\"/>", "rsa-sha256\"/>"),
        ("not(//ancestor-or-self::cac:Signature)", "true()"),
    ] {
        let changed = xml.replacen(old, new, 1);
        assert_ne!(changed, xml, "{old}");
        assert_eq!(
            signature_problem(&changed),
            Problem::UnsupportedSignature,
            "{old}"
        );
    }
}

#[test]
fn the_qr_code_belongs_to_the_invoice_and_signature() {
    let xml = stamped();
    let start = xml[..xml.find(">QR</cbc:ID>").unwrap()]
        .rfind("<cac:AdditionalDocumentReference>")
        .unwrap();
    let end = "</cac:AdditionalDocumentReference>";
    let reference = &xml[start..start + xml[start..].find(end).unwrap() + end.len()];
    assert_eq!(
        mismatch(&xml.replace(reference, "")),
        Problem::MissingQrCode
    );

    let submitted = submitted();
    for (tag, value) in [
        (1, "Other"),
        (2, "300000000000003"),
        (3, "2024-01-01T12:30:01Z"),
        (3, "2024-01-01T09:30:00"),
        (3, "later"),
        (4, "116.00"),
        (4, "NaN"),
        (5, "16.00"),
        (6, "AAAA"),
        (7, submitted.signature()),
    ] {
        let changed = with_qr(&xml, &[(tag, value.as_bytes())]);
        assert_eq!(mismatch(&changed), Problem::InvalidQrCode, "{tag} {value}");
    }
    let empty = xml.replace(text_of(&xml[start..], QR), "");
    assert_eq!(mismatch(&empty), Problem::InvalidQrCode);
    // Another key in the QR code only shows when the signature is verified.
    let changed = with_qr(&xml, &[(8, b"key")]);
    assert_eq!(signature_problem(&changed), Problem::InvalidSignature);
}

#[test]
fn the_qr_code_may_differ_from_ours() {
    let xml = stamped();
    let hash = submitted().invoice_hash().as_str().to_owned();
    let check = |xml: &str| qr_code(xml, &hash, "", "");
    // The same time, as UTC or as Riyadh time without an offset.
    for time in [
        "2024-01-01T12:30:00Z",
        "2024-01-01T12:30:00",
        "2024-01-01T15:30:00",
        "2024-01-01T15:30:00+03:00",
    ] {
        check(&with_qr(&xml, &[(3, time.as_bytes())])).unwrap();
    }
    // A local issue time stays the same time.
    let local = xml.replacen("12:30:00Z<", "12:30:00<", 1);
    check(&with_qr(&local, &[(3, b"2024-01-01T12:30:00")])).unwrap();
    assert_eq!(
        check(&with_qr(&local, &[(3, b"2024-01-01T15:30:00")])),
        Err(Problem::InvalidQrCode)
    );
    // Production has written the total before rounding or prepayment, and VAT in riyals.
    let other_totals = xml
        .replacen(
            "<cbc:TaxInclusiveAmount currencyID=\"SAR\">115.00",
            "<cbc:TaxInclusiveAmount currencyID=\"SAR\">115.04",
            1,
        )
        .replacen(
            "<cac:TaxTotal>",
            "<cac:TaxTotal><cbc:TaxAmount currencyID=\"USD\">4.00</cbc:TaxAmount></cac:TaxTotal><cac:TaxTotal>",
            1,
        );
    check(&with_qr(&other_totals, &[(4, b"115.04"), (5, b"4.0")])).unwrap();
    check(&with_qr(&other_totals, &[(4, b"115"), (5, b"15")])).unwrap();
}

#[test]
fn errors_name_the_problem_and_never_show_the_invoice() {
    let http_status = Some(200);
    let details = |problem| -> Value {
        let error = crate::Error::from(ZatcaError::ClearedInvoice {
            http_status,
            problem,
        });
        assert_eq!(error.kind(), ErrorKind::Parse);
        assert!(std::error::Error::source(&error).is_some());
        assert_eq!(
            error.to_string(),
            format!("Cleared invoice check failed: {problem}")
        );
        serde_json::from_str(&error.details_json()).unwrap()
    };
    for (problem, reason) in [
        (Problem::NotClearance, "not_clearance"),
        (Problem::UnreadableResponse, "unreadable_response"),
        (Problem::InvalidBase64, "invalid_base64"),
        (Problem::InvalidText, "invalid_text"),
        (Problem::InvalidXml, "invalid_xml"),
        (Problem::InvoiceHashMismatch, "invoice_hash_mismatch"),
        (Problem::MissingSignature, "missing_signature"),
        (Problem::InvalidSignature, "invalid_signature"),
        (Problem::UnsupportedSignature, "unsupported_signature"),
        (Problem::MissingQrCode, "missing_qr_code"),
        (Problem::InvalidQrCode, "invalid_qr_code"),
    ] {
        assert_eq!(
            details(problem),
            json!({"type": "api_cleared_invoice", "transient": false, "unsent": false, "resend_to_confirm": false, "http_status": 200, "reason": reason,
                "field": null, "message": problem.to_string()})
        );
    }
    let field = Problem::FieldMismatch(InvoiceField::Seller);
    assert_eq!(details(field)["reason"], "field_mismatch");
    assert_eq!(details(field)["field"], "seller");
    assert_eq!(
        field.to_string(),
        "Seller differs from the submitted invoice"
    );

    let cleared = sandbox()
        .match_cleared_invoice(&submitted())
        .unwrap()
        .unwrap();
    let debug = format!("{cleared:?}");
    assert!(debug.contains(cleared.uuid().as_str()));
    assert!(!debug.contains("Invoice-2") && !debug.contains(cleared.qr_code()));
}

/// Issue 163: the certificate next to the new signature can be recorded and compared.
#[test]
fn the_signer_certificate_is_the_one_in_the_xml() {
    let cleared = returning(200, &stamped())
        .match_cleared_invoice(&submitted())
        .unwrap()
        .unwrap();
    cleared.verify_signature().unwrap();
    let certificate = cleared.signer_certificate().unwrap();
    let der = Base64::decode_vec(CERTIFICATE.trim()).unwrap();
    assert_eq!(certificate.to_der(), der);

    // A P-256 key, like that of the simulation: it has bytes to compare, but is no key that
    // the library signs with.
    let expected = x509_cert::Certificate::from_der(&der).unwrap();
    let expected = expected.tbs_certificate().subject_public_key_info();
    assert_eq!(
        certificate.public_key_spki_der(),
        expected.to_der().unwrap()
    );
    assert!(matches!(
        certificate.public_key(),
        Err(crate::certificate::CertificateError::UnsupportedKey(_))
    ));

    // The sandbox has the sample certificate of the SDK, which did not sign: reading it does
    // not check the signature.
    let sandbox = sandbox()
        .match_cleared_invoice(&submitted())
        .unwrap()
        .unwrap();
    let sample = sandbox.signer_certificate().unwrap();
    assert_ne!(
        sample.public_key_spki_der(),
        certificate.public_key_spki_der()
    );
    assert_eq!(
        sample.public_key().unwrap().to_spki_der(),
        sample.public_key_spki_der()
    );
    assert!(sandbox.verify_signature().is_err());
}

#[test]
fn a_certificate_that_cannot_be_read_is_unsupported() {
    let xml = stamped();
    for changed in [
        with_text(&xml, "<ds:X509Certificate>", 0, "AQID"),
        with_text(&xml, "<ds:X509Certificate>", 0, "not Base64"),
        xml.replacen("ds:X509Certificate>", "ds:X509Other>", 2),
    ] {
        assert_ne!(changed, xml);
        let error = cleared::signer_certificate(&changed).unwrap_err();
        assert_eq!(error, Problem::UnsupportedSignature);
    }
}
