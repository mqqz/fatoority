//! Two-phase (external) signing of invoices, raw XML and CSRs.
mod common;

use base64ct::{Base64, Encoding};
use fatoora_core::certificate::{Certificate, PublicKey};
use fatoora_core::config::Environment;
use fatoora_core::csr::{CsrProperties, SigningKey as CoreSigningKey};
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::xml;
use k256::ecdsa::signature::hazmat::PrehashSigner;
use k256::ecdsa::signature::{Signer, Verifier};
use k256::ecdsa::{Signature, SigningKey};
use k256::pkcs8::DecodePrivateKey;
use sha2::{Digest, Sha256};
use std::str::FromStr;
use x509_cert::der::{Decode, Encode};

const CERT: &[u8] = include_bytes!("fixtures/sdk-parity/credentials/certificate.der");
const KEY: &[u8] = include_bytes!("fixtures/sdk-parity/credentials/private-key.der");

fn fixture() -> (Certificate, SigningKey, InvoiceSigner) {
    let cert = Certificate::from_der(CERT).unwrap();
    let key = SigningKey::from_pkcs8_der(KEY).unwrap();
    (cert, key, InvoiceSigner::from_der(CERT, KEY).unwrap())
}

fn hsm_sign(key: &SigningKey, prehash: &[u8; 32]) -> Signature {
    key.sign_prehash(prehash).unwrap()
}

// A valid signature with a nonce other than RFC 6979, as HSMs produce.
fn randomized_sign(key: &SigningKey, prehash: &[u8; 32], nonce: u8) -> Signature {
    let k = k256::NonZeroScalar::from_repr([nonce; 32].into()).unwrap();
    ecdsa::hazmat::sign_prehashed::<k256::Secp256k1>(key.as_nonzero_scalar(), &k, prehash)
        .unwrap()
        .0
}

fn high_s(signature: &Signature) -> Signature {
    let negated = -*signature.s();
    Signature::from_scalars(signature.r().to_bytes(), negated.to_bytes()).unwrap()
}

/// Two signings of one invoice differ only in the time. The QR code has everything else:
/// the invoice hash, the signature, the public key and the stamp of the certificate.
fn assert_same_signature(
    left: &fatoora_core::invoice::SignedInvoice,
    right: &fatoora_core::invoice::SignedInvoice,
) {
    assert_eq!(left.qr_code(), right.qr_code());
}

#[test]
fn invoice_prehash_is_sha256_of_the_invoice_hash() {
    let (cert, _, signer) = fixture();
    let invoice = common::dummy_finalized_invoice();
    let pending = invoice.begin_signing(&cert).unwrap();
    let signed = invoice.sign(&signer).unwrap();
    let hash = Base64::decode_vec(signed.signed_properties().invoice_hash().as_str()).unwrap();
    let expected: [u8; 32] = Sha256::digest(hash).into();
    assert_eq!(pending.prehash(), &expected);
}

#[test]
fn frozen_prehash_vector() {
    // Independent vector: SHA-256 over the decoded invoice hash of a fixed SDK
    // input. Changing it means the bytes external signers receive changed.
    let (cert, _, _) = fixture();
    let input = include_str!("fixtures/sdk-parity/cases/simplified-invoice/input.xml");
    let pending = xml::begin_signing(input, &cert).unwrap();
    let canonical = include_str!("fixtures/sdk-parity/cases/simplified-invoice/canonical.xml");
    let invoice_hash = Sha256::digest(canonical.as_bytes());
    let expected: [u8; 32] = Sha256::digest(invoice_hash).into();
    assert_eq!(pending.prehash(), &expected);
}

#[test]
fn external_invoice_signing_matches_software_signing() {
    let (cert, key, signer) = fixture();
    let invoice = common::dummy_finalized_invoice();
    let software = invoice.clone().sign(&signer).unwrap();

    let pending = invoice.begin_signing(&cert).unwrap();
    let der = hsm_sign(&key, pending.prehash()).to_der();
    let external = pending.finish_der(der.as_bytes()).unwrap();
    assert_same_signature(&external, &software);

    let pending = invoice.begin_signing(&cert).unwrap();
    let raw = hsm_sign(&key, pending.prehash()).to_bytes();
    assert_same_signature(&pending.finish_raw(&raw).unwrap(), &software);
}

#[test]
fn software_signatures_are_unchanged_by_the_prehash_path() {
    // The previous implementation signed the decoded invoice hash as a message.
    let (cert, key, signer) = fixture();
    let invoice = common::dummy_finalized_invoice();
    let signed = invoice.clone().sign(&signer).unwrap();
    let hash = Base64::decode_vec(signed.signed_properties().invoice_hash().as_str()).unwrap();
    let legacy: Signature = key.sign(&hash);
    assert_eq!(
        signed.signed_properties().signature(),
        Base64::encode_string(legacy.to_der().as_bytes())
    );
    let _ = cert;
}

#[test]
fn randomized_and_high_s_signatures_are_accepted_and_normalized() {
    let (cert, key, _) = fixture();
    let invoice = common::dummy_finalized_invoice();
    for nonce in [3u8, 7, 11] {
        let pending = invoice.begin_signing(&cert).unwrap();
        let signature = randomized_sign(&key, pending.prehash(), nonce);
        let prehash = *pending.prehash();
        let signed = pending
            .finish_der(high_s(&signature).to_der().as_bytes())
            .unwrap();
        let emitted = Signature::from_der(
            &Base64::decode_vec(signed.signed_properties().signature()).unwrap(),
        )
        .unwrap();
        assert_eq!(emitted, signature.normalize_s());
        assert!(
            key.verifying_key().verify_prehash_ok(&prehash, &emitted),
            "emitted signature verifies"
        );
    }
}

trait VerifyPrehashOk {
    fn verify_prehash_ok(&self, prehash: &[u8; 32], signature: &Signature) -> bool;
}

impl VerifyPrehashOk for k256::ecdsa::VerifyingKey {
    fn verify_prehash_ok(&self, prehash: &[u8; 32], signature: &Signature) -> bool {
        use k256::ecdsa::signature::hazmat::PrehashVerifier;
        self.verify_prehash(prehash, signature).is_ok()
    }
}

#[test]
fn hashing_the_prehash_again_is_rejected() {
    let (cert, key, _) = fixture();
    let pending = common::dummy_finalized_invoice()
        .begin_signing(&cert)
        .unwrap();
    // `Signer::sign` hashes its input: the classic double-hash mistake.
    let wrong: Signature = key.sign(pending.prehash());
    let error = pending.finish_der(wrong.to_der().as_bytes()).unwrap_err();
    assert!(
        error.to_string().contains("without hashing it again"),
        "{error}"
    );
}

#[test]
fn signatures_from_another_key_or_malformed_are_rejected() {
    let (cert, _, _) = fixture();
    let invoice = common::dummy_finalized_invoice();
    let other = SigningKey::from_bytes((&[0x42; 32]).into()).unwrap();

    let pending = invoice.begin_signing(&cert).unwrap();
    let foreign = hsm_sign(&other, pending.prehash());
    assert!(pending.finish_der(foreign.to_der().as_bytes()).is_err());

    let pending = invoice.begin_signing(&cert).unwrap();
    let good = hsm_sign(&SigningKey::from_pkcs8_der(KEY).unwrap(), pending.prehash());
    // Encoding is never guessed.
    let error = pending.finish_der(&good.to_bytes()).unwrap_err();
    assert!(error.to_string().contains("DER"), "{error}");
    let pending = invoice.begin_signing(&cert).unwrap();
    let error = pending.finish_raw(good.to_der().as_bytes()).unwrap_err();
    assert!(error.to_string().contains("64 bytes"), "{error}");
    for bad in [&[][..], &[0u8; 63][..], &[0u8; 64][..], &[0xff; 64][..]] {
        let pending = invoice.begin_signing(&cert).unwrap();
        assert!(pending.finish_raw(bad).is_err(), "{} bytes", bad.len());
    }
}

#[test]
fn preparation_is_repeatable_and_leaves_the_invoice_usable() {
    let (cert, key, signer) = fixture();
    let invoice = common::dummy_finalized_invoice();
    let first = invoice.begin_signing(&cert).unwrap();
    let prehash = *first.prehash();
    assert_eq!(first.prehash(), &prehash, "prehash() is stable");
    // A failed finish consumes the pending value; the invoice remains.
    assert!(first.finish_raw(&[1; 64]).is_err());
    let retry = invoice.begin_signing(&cert).unwrap();
    assert_eq!(retry.prehash(), &prehash);
    let signed = retry
        .finish_der(hsm_sign(&key, &prehash).to_der().as_bytes())
        .unwrap();
    assert_same_signature(&signed, &invoice.sign(&signer).unwrap());
}

#[test]
fn pending_signatures_outlive_their_inputs() {
    let (_, key, _) = fixture();
    let pending = {
        let cert = Certificate::from_der(CERT).unwrap();
        let unsigned = common::dummy_finalized_invoice().to_xml().unwrap();
        xml::begin_signing(&unsigned, &cert).unwrap()
    };
    let signature = hsm_sign(&key, pending.prehash());
    assert!(pending.finish_der(signature.to_der().as_bytes()).is_ok());
}

#[test]
fn raw_xml_signing_matches_sign_xml() {
    let (cert, key, signer) = fixture();
    let unsigned = common::dummy_finalized_invoice().to_xml().unwrap();
    let pending = xml::begin_signing(&unsigned, &cert).unwrap();
    let signature = hsm_sign(&key, pending.prehash()).to_bytes();
    let signed = pending.finish_raw(&signature).unwrap();
    let read = |xml: &str| fatoora_core::invoice::SignedInvoice::from_xml(xml).unwrap();
    assert_same_signature(&read(&signed), &read(&signer.sign_xml(&unsigned).unwrap()));
    // The XML now states its signing time, so signing it again yields the same bytes.
    let later = xml::begin_signing(&signed, &cert).unwrap();
    let signature = hsm_sign(&key, later.prehash()).to_bytes();
    assert_eq!(later.finish_raw(&signature).unwrap(), signed);
}

#[test]
fn expired_and_future_certificates_are_rejected_before_signing() {
    use std::time::Duration;
    use x509_cert::builder::{Builder, CertificateBuilder, profile};
    use x509_cert::time::{Time, Validity};

    let key = SigningKey::from_bytes((&[0x24; 32]).into()).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let day = Duration::from_secs(86_400);
    for (from, to) in [(now - day * 2, now - day), (now + day, now + day * 2)] {
        let validity = Validity::new(
            Time::try_from(std::time::UNIX_EPOCH + from).unwrap(),
            Time::try_from(std::time::UNIX_EPOCH + to).unwrap(),
        );
        let subject = x509_cert::name::Name::from_str("CN=Test,O=Fatoora,C=SA").unwrap();
        let spki = x509_cert::spki::SubjectPublicKeyInfo::from_key(key.verifying_key()).unwrap();
        let cert = CertificateBuilder::new(
            profile::cabf::Root::new(false, subject).unwrap(),
            x509_cert::serial_number::SerialNumber::from(9u32),
            validity,
            spki,
        )
        .unwrap()
        .build::<_, k256::ecdsa::DerSignature>(&key)
        .unwrap();
        let cert = Certificate::from_der(&cert.to_der().unwrap()).unwrap();
        let invoice = common::dummy_finalized_invoice();
        let error = invoice.begin_signing(&cert).unwrap_err().to_string();
        assert!(
            error.contains("expired") || error.contains("not valid before"),
            "{error}"
        );
        let signer = InvoiceSigner::new(
            cert,
            CoreSigningKey::from_der(&{
                use k256::pkcs8::EncodePrivateKey;
                key.to_pkcs8_der().unwrap().as_bytes().to_vec()
            })
            .unwrap(),
        )
        .unwrap();
        assert!(invoice.sign(&signer).is_err(), "software path checks too");
    }
}

#[test]
fn signer_new_validates_the_key_pair() {
    let cert = Certificate::from_der(CERT).unwrap();
    let key = CoreSigningKey::from_der(KEY).unwrap();
    assert!(InvoiceSigner::new(cert.clone(), key).is_ok());
    let error = InvoiceSigner::new(cert, CoreSigningKey::generate()).unwrap_err();
    assert!(error.to_string().contains("does not match"), "{error}");
}

fn csr_properties() -> CsrProperties {
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/csr-configs/csr-config-example-EN.properties"),
    )
    .unwrap();
    CsrProperties::from_str(&text).unwrap()
}

fn request(csr: &fatoora_core::csr::Csr) -> x509_cert::request::CertReq {
    x509_cert::request::CertReq::from_der(&csr.to_der().unwrap()).unwrap()
}

#[test]
fn external_csr_matches_software_csr() {
    let key = SigningKey::from_pkcs8_der(KEY).unwrap();
    let core_key = CoreSigningKey::from_der(KEY).unwrap();
    let props = csr_properties();
    let software = props.build(&core_key, Environment::Simulation).unwrap();

    let public = PublicKey::from_sec1(&key.verifying_key().to_sec1_bytes()).unwrap();
    let pending = props
        .begin_signing(&public, Environment::Simulation)
        .unwrap();
    let info = request(&software).info.to_der().unwrap();
    let expected: [u8; 32] = Sha256::digest(&info).into();
    assert_eq!(pending.prehash(), &expected, "prehash = SHA-256(DER(info))");
    let signature = hsm_sign(&key, pending.prehash());
    let external = pending.finish_der(signature.to_der().as_bytes()).unwrap();
    assert_eq!(external.to_der().unwrap(), software.to_der().unwrap());
}

#[test]
fn randomized_external_csr_signatures_verify_independently() {
    let key = SigningKey::from_bytes((&[0x31; 32]).into()).unwrap();
    use k256::pkcs8::EncodePublicKey;
    let spki = key.verifying_key().to_public_key_der().unwrap();
    let public = PublicKey::from_spki_der(spki.as_bytes()).unwrap();
    let props = csr_properties();
    let pending = props
        .begin_signing(&public, Environment::Production)
        .unwrap();
    let signature = randomized_sign(&key, pending.prehash(), 5);
    let csr = pending.finish_raw(&high_s(&signature).to_bytes()).unwrap();

    let request = request(&csr);
    assert_eq!(request.info.public_key.to_der().unwrap(), spki.as_bytes());
    let signature = Signature::from_der(request.signature.as_bytes().unwrap()).unwrap();
    key.verifying_key()
        .verify(&request.info.to_der().unwrap(), &signature)
        .expect("CSR signature verifies over CertificationRequestInfo");
}

#[test]
fn external_csr_rejects_wrong_key_and_double_hashing() {
    let key = SigningKey::from_bytes((&[0x31; 32]).into()).unwrap();
    let public = PublicKey::from_sec1(&key.verifying_key().to_sec1_bytes()).unwrap();
    let props = csr_properties();

    let pending = props
        .begin_signing(&public, Environment::Production)
        .unwrap();
    let other = SigningKey::from_bytes((&[0x32; 32]).into()).unwrap();
    let foreign = hsm_sign(&other, pending.prehash()).to_der();
    let error = pending.finish_der(foreign.as_bytes()).unwrap_err();
    assert_eq!(error.kind(), fatoora_core::ErrorKind::InvalidInput);

    let pending = props
        .begin_signing(&public, Environment::Production)
        .unwrap();
    let doubled: Signature = key.sign(pending.prehash());
    assert!(pending.finish_raw(&doubled.to_bytes()).is_err());
}

#[test]
fn errors_carry_structured_details() {
    let invalid: fatoora_core::Error = Certificate::from_der(b"junk").unwrap_err().into();
    assert_eq!(invalid.kind(), fatoora_core::ErrorKind::InvalidInput);
    let details: serde_json::Value = serde_json::from_str(&invalid.details_json()).unwrap();
    assert_eq!(details["type"], "certificate");

    let p256_point = [&[4u8][..], &[1; 64][..]].concat();
    assert!(PublicKey::from_sec1(&p256_point).is_err());
    let unsupported: fatoora_core::Error = PublicKey::from_spki_der(
        &Base64::decode_vec(
            "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEYP7UuiVanTHJYet0xjVtaMBJuJI7Yfps5mliLmDyn7Z5A/4QCLi8maQa6elWKLxk8vGyDC1+n1F3o8KU1EYimQ==",
        )
        .unwrap(),
    )
    .unwrap_err()
    .into();
    let details: serde_json::Value = serde_json::from_str(&unsupported.details_json()).unwrap();
    assert_eq!(details["type"], "unsupported_key");

    let key = SigningKey::from_bytes((&[0x31; 32]).into()).unwrap();
    let public = PublicKey::from_sec1(&key.verifying_key().to_sec1_bytes()).unwrap();
    let pending = csr_properties()
        .begin_signing(&public, Environment::Simulation)
        .unwrap();
    assert!(format!("{pending:?}").starts_with("PendingCsrSignature"));
    let csr_error: fatoora_core::Error = pending.finish_raw(&[0; 10]).unwrap_err().into();
    let pending = csr_properties()
        .begin_signing(&public, Environment::Simulation)
        .unwrap();
    assert!(
        pending
            .finish_der(b"not der")
            .unwrap_err()
            .to_string()
            .contains("DER")
    );
    let details: serde_json::Value = serde_json::from_str(&csr_error.details_json()).unwrap();
    assert_eq!(details["type"], "csr_signature");
}
