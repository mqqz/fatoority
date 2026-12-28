//! Issue 164: the caller can give the time at which an invoice is signed.
mod common;

use fatoora_core::Timestamp;
use fatoora_core::certificate::Certificate;
use fatoora_core::invoice::sign::{InvoiceSigner, SigningError};
use fatoora_core::invoice::xml;

// Valid from 2024-01-11 to 2029-01-09.
const CERT: &[u8] = include_bytes!("fixtures/sdk-parity/credentials/certificate.der");
const KEY: &[u8] = include_bytes!("fixtures/sdk-parity/credentials/private-key.der");

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn signer() -> InvoiceSigner {
    InvoiceSigner::from_der(CERT, KEY).unwrap()
}

#[test]
fn the_given_time_is_the_signing_time() {
    let signer = signer();
    let time = at("2025-06-01T12:00:00+03:00");
    let signed = common::dummy_finalized_invoice()
        .sign_at(&signer, time)
        .unwrap();
    // The signing time is written in UTC.
    assert_eq!(
        signed.signed_properties().signing_time().to_utc_string(),
        "2025-06-01T09:00:00Z"
    );
    assert!(signed.xml().contains("2025-06-01T09:00:00"));
    // The issue time of the invoice is its own.
    assert_eq!(
        signed.data().issue_datetime(),
        common::dummy_finalized_invoice().data().issue_datetime()
    );

    // The same invoice at the same time is the same document: nothing reads the clock.
    let again = common::dummy_finalized_invoice()
        .sign_at(&signer, time)
        .unwrap();
    assert_eq!(again.xml(), signed.xml());
    // The invoice states whole seconds.
    let fraction = common::dummy_finalized_invoice()
        .sign_at(&signer, at("2025-06-01T12:00:00.999999999+03:00"))
        .unwrap();
    assert_eq!(fraction.xml(), signed.xml());
    let later = common::dummy_finalized_invoice()
        .sign_at(&signer, at("2025-06-01T12:00:01+03:00"))
        .unwrap();
    assert_ne!(later.xml(), signed.xml());
}

#[test]
fn the_certificate_is_checked_at_the_given_time() {
    let signer = signer();
    let certificate = Certificate::from_der(CERT).unwrap();
    let unsigned = common::dummy_finalized_invoice().to_xml().unwrap();
    for (time, reason) in [
        ("2023-12-31T23:59:59Z", "not valid before"),
        ("2029-06-01T00:00:00Z", "expired at"),
        // The certificate ends half a second before.
        ("2029-01-09T09:19:30.500Z", "expired at"),
    ] {
        let time = at(time);
        let invoice = common::dummy_finalized_invoice();
        let errors = [
            invoice.begin_signing_at(&certificate, time).unwrap_err(),
            invoice.sign_at(&signer, time).unwrap_err(),
            signer.sign_xml_at(&unsigned, time).unwrap_err(),
            xml::begin_signing_at(&unsigned, &certificate, time).unwrap_err(),
        ];
        for error in errors {
            assert!(matches!(error, SigningError::InvalidInput(_)), "{error:?}");
            let text = error.to_string();
            assert!(text.contains(reason), "{text}");
            assert!(
                text.contains(&format!("checked at {}", time.to_utc_string())),
                "{text}"
            );
        }
    }
    // The clock of this machine does not matter: the certificate is valid now.
    common::dummy_finalized_invoice().sign(&signer).unwrap();
}

#[test]
fn every_way_to_sign_takes_the_time() {
    let signer = signer();
    let certificate = Certificate::from_der(CERT).unwrap();
    let time = at("2026-01-01T00:00:00Z");
    let invoice = common::dummy_finalized_invoice();
    let expected = invoice.clone().sign_at(&signer, time).unwrap();

    let unsigned = invoice.to_xml().unwrap();
    assert_eq!(signer.sign_xml_at(&unsigned, time).unwrap(), expected.xml());

    let key = {
        use k256::pkcs8::DecodePrivateKey;
        k256::ecdsa::SigningKey::from_pkcs8_der(KEY).unwrap()
    };
    let sign = |prehash: &[u8; 32]| -> Vec<u8> {
        use k256::ecdsa::signature::hazmat::PrehashSigner;
        let signature: k256::ecdsa::Signature = key.sign_prehash(prehash).unwrap();
        signature.to_bytes().to_vec()
    };
    let pending = invoice.begin_signing_at(&certificate, time).unwrap();
    let signature = sign(pending.prehash());
    assert_eq!(
        pending.finish_raw(&signature).unwrap().xml(),
        expected.xml()
    );

    let pending = xml::begin_signing_at(&unsigned, &certificate, time).unwrap();
    let signature = sign(pending.prehash());
    assert_eq!(pending.finish_raw(&signature).unwrap(), expected.xml());
}
