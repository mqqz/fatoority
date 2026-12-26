//! The signature and QR code that ZATCA puts on an invoice when it clears it.
//! Sources: docs/development/cleared-invoice-evidence.md.
use super::*;
use crate::api::ClearedInvoiceProblem as Problem;

/// Returns the QR code, if it repeats the content of the invoice with this `hash` and
/// belongs to a signature other than `submitted_signature`. Verifies no signature.
pub(crate) fn qr_code(
    input: &str,
    hash: &str,
    submitted_signature: &str,
) -> Result<String, Problem> {
    let xml = Xml::parse(input).map_err(|_| Problem::InvalidXml)?;
    let signatures: Vec<String> = xml
        .all(DS, "SignatureValue")
        .0
        .into_iter()
        .map(|node| nav::content(node).trim().to_owned())
        .filter(|value| !value.is_empty() && value != submitted_signature)
        .collect();
    if signatures.is_empty() {
        return Err(Problem::MissingSignature);
    }
    let qr = xml.document_reference("QR");
    if qr.0.is_empty() {
        return Err(Problem::MissingQrCode);
    }
    let tags =
        qr_invoice_values(&xml, hash, QrProfile::Cleared).map_err(|_| Problem::InvalidQrCode)?;
    if !signatures.iter().any(|value| tags[&7] == value.as_bytes()) {
        return Err(Problem::InvalidQrCode);
    }
    xml.text(&qr).map_err(|_| Problem::InvalidQrCode)
}

/// Verifies the signature with the certificate in the document, and the QR code with both.
/// This does not say whose certificate it is.
pub(crate) fn verify_signature(input: &str) -> Result<(), Problem> {
    let xml = Xml::parse(input).map_err(|_| Problem::InvalidXml)?;
    let verified =
        signature_with(&xml, input, verify_platform_key).map_err(|error| match error {
            CheckError::Violation(
                "SIGNATURE_DIGEST"
                | "SIGNED_PROPERTIES_DIGEST"
                | "SIGNATURE_VALUE"
                | "SIGNATURE_CERTIFICATE_DIGEST"
                | "SIGNATURE_CERTIFICATE_SERIAL",
                _,
            ) => Problem::InvalidSignature,
            // Another structure, algorithm or key is not proof of a wrong signature.
            _ => Problem::UnsupportedSignature,
        })?;
    qr_for_profile(&xml, &verified, QrProfile::Cleared).map_err(|_| Problem::InvalidQrCode)
}

/// ZATCA's simulation signs with a P-256 key, unlike the certificates it gives to taxpayers.
fn verify_platform_key(spki: &[u8], message: &[u8], signature: &[u8]) -> Checked<()> {
    use p256::ecdsa::{Signature, VerifyingKey};
    let Ok(key) = VerifyingKey::from_public_key_der(spki) else {
        return verify_secp256k1(spki, message, signature);
    };
    let signature = Signature::from_der(signature).map_err(|_| wrong_signature())?;
    key.verify(message, &signature)
        .map_err(|_| wrong_signature())
}
