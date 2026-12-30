//! The signature and QR code that ZATCA puts on an invoice when it clears it.
//! Sources: docs/development/cleared-invoice-evidence.md.
use super::*;
use crate::api::ClearedInvoiceProblem as Problem;

/// Returns the QR code, if it repeats the content of the invoice with this `hash` and
/// belongs to a signature that the taxpayer did not make. Does not verify that signature.
///
/// `signature` and `public_key` are those of the submitted invoice, in Base64. The key
/// matters because signing the same invoice twice can give two signatures.
pub(crate) fn qr_code(
    input: &str,
    hash: &str,
    signature: &str,
    public_key: &str,
) -> Result<String, Problem> {
    let xml = Xml::parse(input).map_err(|_| Problem::InvalidXml)?;
    // An RSA signature has at most 1024 bytes, and an EC key far less.
    let decode = |value: &str| lexical::decode_base64(value, 1024).unwrap_or_default();
    let (submitted, key, digest) = (decode(signature), decode(public_key), decode(hash));
    // Ask which key made the signature, not which certificate is next to it: the sandbox
    // returns the public sample certificate, which taxpayers also sign with there.
    let ours = |value: &[u8]| value == submitted || verify_secp256k1(&key, &digest, value).is_ok();
    let signatures: Vec<Vec<u8>> = xml
        .all(DS, "SignatureValue")
        .0
        .into_iter()
        .map(|node| decode(&nav::content(node)))
        .filter(|value| !value.is_empty() && !ours(value))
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
    if !signatures
        .iter()
        .any(|value| tags[&7] == Base64::encode_string(value).as_bytes())
    {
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
    // Matching has checked the other values of the QR code, so only the key is left.
    qr_for_profile(&xml, &verified, QrProfile::Cleared).map_err(|_| Problem::InvalidSignature)
}

/// The one certificate next to the signature. Nothing is verified.
pub(crate) fn signer_certificate(input: &str) -> Result<Certificate, Problem> {
    let xml = Xml::parse(input).map_err(|_| Problem::InvalidXml)?;
    let certificates = xml.all(DS, "X509Certificate").0;
    let [certificate] = certificates.as_slice() else {
        // None, or several signatures: which one signed is not for this function to guess.
        return Err(Problem::UnsupportedSignature);
    };
    lexical::decode_base64(&nav::content(*certificate), 16 * 1024)
        .ok()
        .and_then(|der| Certificate::from_der(&der).ok())
        .ok_or(Problem::UnsupportedSignature)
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
