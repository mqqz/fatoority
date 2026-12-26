//! From CSID credentials to a signed invoice, without decoding the token by hand.
mod common;

use base64ct::{Base64, Encoding};
use fatoora_core::Error;
use fatoora_core::api::{ComplianceCsid, CsidCredentials, ProductionCsid};
use fatoora_core::certificate::{
    BinarySecurityTokenProblem, Certificate, CertificateError, PublicKey,
};
use fatoora_core::config::Environment;
use fatoora_core::csr::SigningKey;
use fatoora_core::invoice::sign::{InvoiceSigner, SigningError};
use k256::ecdsa::Signature;
use k256::ecdsa::signature::hazmat::PrehashSigner;
use k256::pkcs8::DecodePrivateKey;

/// The public sample certificate of the ZATCA SDK, encoded like a `binarySecurityToken`.
const TOKEN: &str = include_str!("fixtures/certs/zatca_cert_b64.txt");
const KEY: &[u8] = include_bytes!("fixtures/pkeys/test_zatca_pkey.der");
const SECRET: &str = "test-secret";

fn credentials<T>(token: &str) -> CsidCredentials<T> {
    CsidCredentials::new(Environment::NonProduction, None, token, SECRET)
}

fn key() -> SigningKey {
    SigningKey::from_der(KEY).unwrap()
}

#[test]
fn both_kinds_of_credentials_give_the_certificate() {
    let compliance: ComplianceCsid = credentials(TOKEN.trim());
    let production: ProductionCsid = credentials(TOKEN.trim());
    let certificate = compliance.certificate().unwrap();
    assert_eq!(certificate, production.certificate().unwrap());
    assert_eq!(
        certificate,
        Certificate::from_binary_security_token(TOKEN.trim()).unwrap()
    );

    assert_eq!(
        certificate.vat_number().unwrap().as_str(),
        "399999999900003"
    );
    assert_eq!(certificate.invoice_types(), Some("1100"));
    assert!(certificate.permits_standard_invoices() && certificate.permits_simplified_invoices());
    assert_eq!(
        certificate.not_before().to_rfc3339(),
        "2024-01-11T09:19:30+00:00"
    );
    assert_eq!(
        certificate.not_after().to_rfc3339(),
        "2029-01-09T09:19:30+00:00"
    );
    assert!(!certificate.serial_number().is_empty());
}

#[test]
fn the_certificate_gives_the_public_key_of_the_signing_key() {
    let signing_key = k256::ecdsa::SigningKey::from_pkcs8_der(KEY).unwrap();
    let expected = signing_key.verifying_key().to_sec1_point(false);

    let compliance: ComplianceCsid = credentials(TOKEN.trim());
    let production: ProductionCsid = credentials(TOKEN.trim());
    let from_token = compliance.certificate().unwrap();
    let from_pem = Certificate::from_pem(&from_token.to_pem()).unwrap();
    for certificate in [&from_token, &production.certificate().unwrap(), &from_pem] {
        let public_key = certificate.public_key().unwrap();
        assert_eq!(public_key.to_sec1(), expected.as_bytes());
        for read_back in [
            PublicKey::from_spki_der(&public_key.to_spki_der()),
            PublicKey::from_spki_pem(&public_key.to_spki_pem()),
            PublicKey::from_sec1(&public_key.to_sec1()),
        ] {
            assert_eq!(read_back.unwrap(), public_key);
        }
    }

    // A signed invoice states the same key as Base64 DER.
    let signer = InvoiceSigner::new(from_token.clone(), key()).unwrap();
    let signed = common::dummy_finalized_invoice().sign(&signer).unwrap();
    let der = from_token.public_key().unwrap().to_spki_der();
    assert_eq!(signed.public_key(), Base64::encode_string(&der));
}

#[test]
fn credentials_and_key_sign_an_invoice() {
    let production: ProductionCsid = credentials(TOKEN.trim());
    let signer = InvoiceSigner::new(production.certificate().unwrap(), key()).unwrap();
    let signed = common::dummy_finalized_invoice().sign(&signer).unwrap();
    assert_eq!(
        signed.signed_properties().serial(),
        production.certificate().unwrap().serial_number()
    );
}

#[test]
fn another_key_is_rejected() {
    let compliance: ComplianceCsid = credentials(TOKEN.trim());
    let error = InvoiceSigner::new(compliance.certificate().unwrap(), SigningKey::generate())
        .err()
        .unwrap();
    assert!(matches!(error, SigningError::InvalidInput(_)), "{error}");
}

#[test]
fn an_external_key_needs_no_private_key_here() {
    let production: ProductionCsid = credentials(TOKEN.trim());
    let certificate = production.certificate().unwrap();
    let invoice = common::dummy_finalized_invoice();

    let pending = invoice.begin_signing(&certificate).unwrap();
    let software = invoice
        .clone()
        .sign(&InvoiceSigner::new(certificate.clone(), key()).unwrap())
        .unwrap();
    // The key service would return this signature.
    let signature = Base64::decode_vec(software.signature()).unwrap();
    let signed = pending.finish_der(&signature).unwrap();
    assert_eq!(signed.signature(), software.signature());

    // A signature by another key is still refused.
    let pending = invoice.begin_signing(&certificate).unwrap();
    let other = k256::ecdsa::SigningKey::from_bytes((&[0x42; 32]).into()).unwrap();
    let foreign: Signature = other.sign_prehash(pending.prehash()).unwrap();
    let error = pending.finish_der(foreign.to_der().as_bytes()).unwrap_err();
    assert!(matches!(error, SigningError::InvalidInput(_)), "{error}");
}

#[test]
fn a_bad_token_is_an_error_without_the_token_or_secret() {
    let once = String::from_utf8(Base64::decode_vec(TOKEN.trim()).unwrap()).unwrap();
    let not_a_certificate = Base64::encode_string(Base64::encode_string(b"private").as_bytes());
    for (token, details_type) in [
        ("opaque-token", "binary_security_token"),
        (once.as_str(), "binary_security_token"),
        (not_a_certificate.as_str(), "certificate"),
    ] {
        let credentials: ProductionCsid = credentials(token);
        let error = credentials.certificate().unwrap_err();
        if token == once {
            assert!(matches!(
                error,
                CertificateError::BinarySecurityToken(
                    BinarySecurityTokenProblem::InvalidNestedBase64
                )
            ));
        }
        let error = Error::from(error);
        let details = error.details_json();
        assert!(details.contains(&format!("\"type\":\"{details_type}\"")));
        for text in [
            error.to_string(),
            format!("{error:?}"),
            details,
            format!("{credentials:?}"),
        ] {
            assert!(!text.contains(token), "{text}");
            assert!(!text.contains(SECRET), "{text}");
        }
    }
}
