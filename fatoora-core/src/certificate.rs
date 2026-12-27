//! X.509 certificates and secp256k1 public keys.
//!
//! [`Certificate`] represents one X.509 certificate: a ZATCA CSID used for
//! signing, or any other certificate. [`PublicKey`] is a secp256k1 key: the one in a
//! certificate, or the one needed to build a CSR for a key held outside this library
//! (an HSM or KMS) before a certificate exists.
use crate::invoice::VatId;
use base64ct::{Base64, Encoding};
use chrono::{DateTime, FixedOffset};
use const_oid::ObjectIdentifier;
use k256::ecdsa::VerifyingKey;
use k256::pkcs8::{DecodePublicKey, EncodePublicKey};
use thiserror::Error;
use x509_cert::der::asn1::{Ia5StringRef, PrintableStringRef, TeletexStringRef, Utf8StringRef};
use x509_cert::der::referenced::OwnedToRef as _;
use x509_cert::der::{Any, Decode, Encode};
use x509_cert::ext::pkix::{SubjectAltName, name::GeneralName};

const UID: ObjectIdentifier = ObjectIdentifier::new_unwrap("0.9.2342.19200300.100.1.1");
const TITLE: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.4.12");
/// Upper bound for certificate input; ZATCA certificates are around 1 KiB.
const MAX_CERTIFICATE_BYTES: usize = 64 * 1024;

/// Errors from parsing certificates and public keys.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CertificateError {
    /// The input is not a well-formed certificate or public key in the stated encoding.
    #[error("invalid certificate or key: {0}")]
    Invalid(#[source] crate::Diagnostic),
    /// The key is well-formed but is not a secp256k1 EC public key.
    #[error("unsupported key: {0}")]
    UnsupportedKey(#[source] crate::Diagnostic),
    /// A `binarySecurityToken` does not hold a certificate in the encoding ZATCA uses.
    /// The token itself is never part of the error.
    #[error("invalid binary security token: {0}")]
    BinarySecurityToken(#[source] BinarySecurityTokenProblem),
}

/// Which layer of a `binarySecurityToken` could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum BinarySecurityTokenProblem {
    /// The token is not Base64. A line break or space around it is enough to cause this.
    #[error("the token is not Base64")]
    InvalidBase64,
    /// The token decodes, but not to a Base64 certificate. It may have been decoded
    /// once already, or hold a PEM or DER certificate instead.
    #[error("the decoded token is not a Base64 certificate")]
    InvalidNestedBase64,
}

impl CertificateError {
    /// Shared classification used by bindings.
    pub fn kind(&self) -> crate::ErrorKind {
        crate::ErrorKind::InvalidInput
    }
}

fn invalid(message: impl Into<String>) -> CertificateError {
    CertificateError::Invalid(crate::Diagnostic::new(message))
}

/// The DER of the PEM block with this label, or what is wrong with the text.
pub(crate) fn decode_pem(pem: &str, label: &str) -> Result<Vec<u8>, String> {
    // Without this, the PEM decoder complains about a NUL byte in any other text.
    if !pem.contains("-----BEGIN ") {
        return Err(format!("no {label} PEM block found"));
    }
    match x509_cert::der::pem::decode_vec(pem.trim().as_bytes()) {
        Ok((found, der)) if found == label => Ok(der),
        Ok((found, _)) => Err(format!("expected a {label} PEM block, got {found}")),
        Err(error) => Err(error.to_string()),
    }
}

fn der_error(error: x509_cert::der::Error) -> CertificateError {
    invalid(format!("certificate DER: {error}"))
}

// ZATCA's SAN `title`: four flags, standard (tax) invoices first, simplified
// invoices second; the last two are reserved.
fn invoice_type_flags(value: &str) -> Option<String> {
    (value.len() == 4 && value.bytes().all(|b| matches!(b, b'0' | b'1'))).then(|| value.to_owned())
}

/// One X.509 certificate.
///
/// The certificate's metadata is read once at construction, so its getters never fail;
/// ZATCA-specific fields are `None` when absent or not in the expected form. Only
/// [`public_key`](Self::public_key) can fail, because a certificate may hold another
/// kind of key.
///
/// # Examples
/// ```rust,no_run
/// use fatoora_core::certificate::Certificate;
///
/// let cert = Certificate::from_pem(&std::fs::read_to_string("csid.pem")?)?;
/// println!("{} expires {}", cert.subject(), cert.not_after());
/// if let Some(vat) = cert.vat_number() {
///     println!("VAT {}", vat.as_str());
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct Certificate {
    inner: x509_cert::Certificate,
    der: Vec<u8>,
    subject: String,
    issuer: String,
    serial_number: String,
    not_before: DateTime<FixedOffset>,
    not_after: DateTime<FixedOffset>,
    vat_number: Option<VatId>,
    invoice_types: Option<String>,
}

impl PartialEq for Certificate {
    fn eq(&self, other: &Self) -> bool {
        self.der == other.der
    }
}

impl Eq for Certificate {}

impl Certificate {
    /// Parse a DER-encoded certificate.
    ///
    /// # Errors
    /// Returns [`CertificateError::Invalid`] if the bytes are not a DER X.509 certificate.
    pub fn from_der(der: &[u8]) -> Result<Self, CertificateError> {
        if der.len() > MAX_CERTIFICATE_BYTES {
            return Err(invalid("certificate exceeds 64 KiB"));
        }
        let inner = x509_cert::Certificate::from_der(der).map_err(der_error)?;
        Self::from_parts(der.to_vec(), inner)
    }

    /// Parse a PEM-encoded certificate (`BEGIN CERTIFICATE`). Surrounding whitespace is ignored.
    ///
    /// # Errors
    /// Returns [`CertificateError::Invalid`] if the text is not a PEM X.509 certificate.
    pub fn from_pem(pem: &str) -> Result<Self, CertificateError> {
        if pem.len() > MAX_CERTIFICATE_BYTES * 2 {
            return Err(invalid("certificate exceeds 64 KiB"));
        }
        Self::from_der(&decode_pem(pem, "CERTIFICATE").map_err(invalid)?)
    }

    /// Read the certificate in a ZATCA `binarySecurityToken`.
    ///
    /// ZATCA encodes the DER certificate in Base64 twice, for compliance and for
    /// production credentials. No other form is accepted. With credentials at hand, call
    /// [`CsidCredentials::certificate`](crate::api::CsidCredentials::certificate).
    ///
    /// This only reads the certificate. It does not check who issued it, whether it has
    /// expired, or whether ZATCA revoked it.
    ///
    /// # Errors
    /// Returns [`CertificateError::BinarySecurityToken`] if a Base64 layer is invalid, and
    /// [`CertificateError::Invalid`] if the content is not a DER X.509 certificate.
    pub fn from_binary_security_token(token: &str) -> Result<Self, CertificateError> {
        // Two Base64 layers grow the certificate by 16/9.
        if token.len() > MAX_CERTIFICATE_BYTES * 2 {
            return Err(invalid("certificate exceeds 64 KiB"));
        }
        let mut encoded = Base64::decode_vec(token).map_err(|_| {
            CertificateError::BinarySecurityToken(BinarySecurityTokenProblem::InvalidBase64)
        })?;
        let der = Base64::decode_in_place(&mut encoded).map_err(|_| {
            CertificateError::BinarySecurityToken(BinarySecurityTokenProblem::InvalidNestedBase64)
        })?;
        Self::from_der(der)
    }

    fn from_parts(der: Vec<u8>, inner: x509_cert::Certificate) -> Result<Self, CertificateError> {
        let tbs = inner.tbs_certificate();
        let validity = tbs.validity();
        let (vat_number, invoice_types) = zatca_identity(&inner);
        Ok(Self {
            subject: tbs.subject().to_string(),
            issuer: tbs.issuer().to_string(),
            serial_number: crate::invoice::sign::serial_bytes_to_decimal_string(
                tbs.serial_number().as_bytes(),
            ),
            not_before: to_datetime(validity.not_before)?,
            not_after: to_datetime(validity.not_after)?,
            vat_number,
            invoice_types,
            der,
            inner,
        })
    }

    /// The DER encoding.
    pub fn to_der(&self) -> Vec<u8> {
        self.der.clone()
    }

    /// The PEM encoding (`BEGIN CERTIFICATE`) with LF line endings.
    pub fn to_pem(&self) -> String {
        pem("CERTIFICATE", &self.der)
    }

    /// Subject distinguished name (RFC 4514).
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// Issuer distinguished name (RFC 4514).
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// Serial number in decimal.
    pub fn serial_number(&self) -> &str {
        &self.serial_number
    }

    /// Start of the validity period (UTC).
    pub fn not_before(&self) -> DateTime<FixedOffset> {
        self.not_before
    }

    /// End of the validity period (UTC), inclusive.
    pub fn not_after(&self) -> DateTime<FixedOffset> {
        self.not_after
    }

    /// Whether `at` falls inside the validity period, both ends inclusive.
    pub(crate) fn is_within_validity_period(&self, at: DateTime<FixedOffset>) -> bool {
        self.not_before <= at && at <= self.not_after
    }

    /// VAT registration number from the SAN directory name `UID` attribute.
    pub fn vat_number(&self) -> Option<&VatId> {
        self.vat_number.as_ref()
    }

    /// Invoice-type flags from the SAN directory name `title` attribute, such as `1100`.
    ///
    /// Four binary digits: standard (tax) invoices, simplified invoices, then two
    /// reserved flags. `None` when absent or not in that form.
    pub fn invoice_types(&self) -> Option<&str> {
        self.invoice_types.as_deref()
    }

    /// Whether the certificate permits standard (B2B tax) invoices. False when
    /// the invoice-type flags are absent.
    pub fn permits_standard_invoices(&self) -> bool {
        self.invoice_types
            .as_deref()
            .is_some_and(|flags| flags.starts_with('1'))
    }

    /// Whether the certificate permits simplified (B2C) invoices. False when
    /// the invoice-type flags are absent.
    pub fn permits_simplified_invoices(&self) -> bool {
        self.invoice_types
            .as_deref()
            .is_some_and(|flags| flags.as_bytes()[1] == b'1')
    }

    /// The certificate's public key.
    ///
    /// [`SignedProperties::public_key`](crate::invoice::sign::SignedProperties::public_key)
    /// is the same key of a signed invoice, but as Base64 DER text. It copies the encoding in
    /// the certificate, which may differ from [`PublicKey::to_spki_der`]. To compare the two,
    /// decode the text and load it with [`PublicKey::from_spki_der`] first.
    ///
    /// # Errors
    /// Returns [`CertificateError::UnsupportedKey`] if the key is not secp256k1, such as RSA
    /// or P-256, and [`CertificateError::Invalid`] if it is malformed. Such a certificate can
    /// still be parsed and read.
    pub fn public_key(&self) -> Result<PublicKey, CertificateError> {
        let spki = self.inner.tbs_certificate().subject_public_key_info();
        VerifyingKey::try_from(spki.owned_to_ref())
            .map(PublicKey::from_verifying_key)
            .map_err(spki_error)
    }

    /// The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two certificates
    /// have the same key when these bytes are the same.
    ///
    /// [`public_key`](Self::public_key) only reads a secp256k1 key, the kind that ZATCA
    /// issues to taxpayers. The certificate on a
    /// [cleared invoice](crate::api::ClearedInvoice::signer_certificate) can have another
    /// kind, such as P-256.
    #[allow(clippy::missing_panics_doc)] // The key was decoded from DER with the certificate.
    pub fn public_key_spki_der(&self) -> Vec<u8> {
        self.inner
            .tbs_certificate()
            .subject_public_key_info()
            .to_der()
            .expect("a decoded key has an encoding")
    }

    pub(crate) fn inner(&self) -> &x509_cert::Certificate {
        &self.inner
    }

    pub(crate) fn der(&self) -> &[u8] {
        &self.der
    }

    /// Reject a certificate outside its validity period at `now`.
    pub(crate) fn ensure_valid_at(
        &self,
        now: DateTime<FixedOffset>,
    ) -> Result<(), crate::invoice::sign::SigningError> {
        if self.is_within_validity_period(now) {
            return Ok(());
        }
        let reason = if now < self.not_before {
            format!("not valid before {}", self.not_before.to_rfc3339())
        } else {
            format!("expired at {}", self.not_after.to_rfc3339())
        };
        Err(crate::invoice::sign::SigningError::InvalidInput(
            crate::Diagnostic::new(format!(
                "signing certificate is {reason} (checked at {})",
                now.to_rfc3339()
            )),
        ))
    }
}

/// PEM with 64-character lines and LF line endings.
fn pem(label: &str, der: &[u8]) -> String {
    let body = Base64::encode_string(der);
    let mut pem = String::with_capacity(body.len() + body.len() / 64 + 64);
    pem.push_str(&format!("-----BEGIN {label}-----\n"));
    for (index, character) in body.chars().enumerate() {
        if index > 0 && index % 64 == 0 {
            pem.push('\n');
        }
        pem.push(character);
    }
    pem.push('\n');
    pem.push_str(&format!("-----END {label}-----\n"));
    pem
}

fn to_datetime(time: x509_cert::time::Time) -> Result<DateTime<FixedOffset>, CertificateError> {
    let duration = time.to_unix_duration();
    i64::try_from(duration.as_secs())
        .ok()
        .and_then(|seconds| DateTime::from_timestamp(seconds, duration.subsec_nanos()))
        .map(|time| time.fixed_offset())
        .ok_or(invalid("validity time out of range"))
}

fn directory_text(value: &Any) -> Option<String> {
    let der = value.to_der().ok()?;
    Utf8StringRef::from_der(&der)
        .map(|s| s.as_str().to_owned())
        .or_else(|_| PrintableStringRef::from_der(&der).map(|s| s.as_str().to_owned()))
        .or_else(|_| Ia5StringRef::from_der(&der).map(|s| s.as_str().to_owned()))
        .or_else(|_| TeletexStringRef::from_der(&der).map(|s| s.as_str().to_owned()))
        .ok()
}

// ZATCA places the VAT number (UID) and invoice types (title) in a SAN
// directory name. Any ambiguity (repeated or malformed values) yields None.
fn zatca_identity(certificate: &x509_cert::Certificate) -> (Option<VatId>, Option<String>) {
    let Ok(Some((_, san))) = certificate
        .tbs_certificate()
        .get_extension::<SubjectAltName>()
    else {
        return (None, None);
    };
    let mut uid = Vec::new();
    let mut title = Vec::new();
    for name in &san.0 {
        if let GeneralName::DirectoryName(name) = name {
            for attribute in name.iter() {
                if attribute.oid == UID {
                    uid.push(directory_text(&attribute.value));
                } else if attribute.oid == TITLE {
                    title.push(directory_text(&attribute.value));
                }
            }
        }
    }
    let single = |values: Vec<Option<String>>| match values.as_slice() {
        [Some(value)] => Some(value.clone()),
        _ => None,
    };
    (
        single(uid).and_then(|v| VatId::parse(v).ok()),
        single(title).and_then(|v| invoice_type_flags(&v)),
    )
}

/// A secp256k1 public key.
///
/// Read it from a [`Certificate`], or load it to build a CSR for a key held outside
/// this library. Encodings are explicit; provider-specific formats (a PKCS#11
/// `CKA_EC_POINT` OCTET STRING, JWK coordinates) must be converted to one of these first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKey {
    inner: VerifyingKey,
}

impl PublicKey {
    /// Parse a DER `SubjectPublicKeyInfo`, as returned by AWS KMS and Google Cloud KMS.
    ///
    /// # Errors
    /// Returns [`CertificateError`] if the input is malformed or not a secp256k1 key.
    pub fn from_spki_der(der: &[u8]) -> Result<Self, CertificateError> {
        VerifyingKey::from_public_key_der(der)
            .map(|inner| Self { inner })
            .map_err(spki_error)
    }

    /// Parse a PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`). Surrounding whitespace is ignored.
    ///
    /// # Errors
    /// Returns [`CertificateError`] if the input is malformed or not a secp256k1 key.
    pub fn from_spki_pem(pem: &str) -> Result<Self, CertificateError> {
        VerifyingKey::from_public_key_pem(pem.trim())
            .map(|inner| Self { inner })
            .map_err(spki_error)
    }

    /// Parse a SEC1 point: uncompressed (`0x04 ‖ X ‖ Y`, 65 bytes) or compressed (33 bytes).
    ///
    /// # Errors
    /// Returns [`CertificateError::Invalid`] if the bytes are not a point on secp256k1.
    pub fn from_sec1(point: &[u8]) -> Result<Self, CertificateError> {
        if !matches!(point.len(), 33 | 65) {
            return Err(invalid(format!(
                "SEC1 point must be 33 or 65 bytes, got {}",
                point.len()
            )));
        }
        VerifyingKey::from_sec1_bytes(point)
            .map(|inner| Self { inner })
            .map_err(|_| invalid("not a secp256k1 SEC1 point"))
    }

    /// The DER `SubjectPublicKeyInfo`, with the point uncompressed.
    #[allow(clippy::missing_panics_doc)] // The encoding of a valid key has a fixed size.
    pub fn to_spki_der(&self) -> Vec<u8> {
        self.inner
            .to_public_key_der()
            .expect("a valid key has an encoding")
            .into_vec()
    }

    /// The PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`) with LF line endings.
    pub fn to_spki_pem(&self) -> String {
        pem("PUBLIC KEY", &self.to_spki_der())
    }

    /// The uncompressed SEC1 point: `0x04 ‖ X ‖ Y`, 65 bytes.
    pub fn to_sec1(&self) -> Vec<u8> {
        self.inner.to_sec1_point(false).as_bytes().to_vec()
    }

    pub(crate) fn from_verifying_key(inner: VerifyingKey) -> Self {
        Self { inner }
    }

    pub(crate) fn verifying_key(&self) -> &VerifyingKey {
        &self.inner
    }
}

pub(crate) fn spki_error(error: k256::pkcs8::spki::Error) -> CertificateError {
    use k256::pkcs8::spki::Error;
    match error {
        Error::OidUnknown { .. } | Error::KeyMalformed => CertificateError::UnsupportedKey(
            crate::Diagnostic::new(format!("expected a secp256k1 EC public key: {error}")),
        ),
        _ => invalid(format!("public key: {error}")),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../docs/assets/examples/certificate.pem");

    #[test]
    fn reads_zatca_fixture_metadata() {
        let cert = Certificate::from_pem(FIXTURE).unwrap();
        assert!(
            cert.issuer().contains("CN=PRZEINVOICESCA4-CA"),
            "{}",
            cert.issuer()
        );
        assert!(cert.subject().contains("CN=TST-886431145-399999999900003"));
        assert_eq!(cert.vat_number().unwrap().as_str(), "399999999900003");
        assert_eq!(cert.invoice_types(), Some("1100"));
        assert!(cert.permits_standard_invoices() && cert.permits_simplified_invoices());
        assert_eq!(cert.not_before().to_rfc3339(), "2024-01-11T09:19:30+00:00");
        assert_eq!(cert.not_after().to_rfc3339(), "2029-01-09T09:19:30+00:00");
        assert!(cert.public_key().is_ok());
    }

    #[test]
    fn round_trips_der_and_pem() {
        let cert = Certificate::from_pem(FIXTURE).unwrap();
        assert_eq!(Certificate::from_der(&cert.to_der()).unwrap(), cert);
        assert_eq!(Certificate::from_pem(&cert.to_pem()).unwrap(), cert);
        assert!(Certificate::from_der(b"not a certificate").is_err());
        assert!(
            Certificate::from_pem("-----BEGIN CERTIFICATE-----\n-----END CERTIFICATE-----")
                .is_err()
        );
    }

    fn token(der: &[u8]) -> String {
        Base64::encode_string(Base64::encode_string(der).as_bytes())
    }

    #[test]
    fn reads_the_certificate_of_a_binary_security_token() {
        let cert = Certificate::from_pem(FIXTURE).unwrap();
        assert_eq!(
            Certificate::from_binary_security_token(&token(cert.der())).unwrap(),
            cert
        );
    }

    #[test]
    fn binary_security_token_errors_name_the_layer_and_never_the_token() {
        let der = Certificate::from_pem(FIXTURE).unwrap().to_der();
        let valid = token(&der);
        let nested = Base64::encode_string(&der);
        let outer = BinarySecurityTokenProblem::InvalidBase64;
        let inner = BinarySecurityTokenProblem::InvalidNestedBase64;
        for (token, expected) in [
            ("not a token".to_owned(), outer),
            (format!("{valid}\n"), outer),
            (valid[..valid.len() - 1].to_owned(), outer),
            (FIXTURE.to_owned(), outer),
            // Decoded once already, so its content is DER.
            (nested.clone(), inner),
            (Base64::encode_string(FIXTURE.as_bytes()), inner),
            (
                Base64::encode_string(format!("{nested}\n").as_bytes()),
                inner,
            ),
            (Base64::encode_string(&nested.as_bytes()[1..]), inner),
        ] {
            let error = Certificate::from_binary_security_token(&token).unwrap_err();
            assert!(
                matches!(&error, CertificateError::BinarySecurityToken(problem) if *problem == expected),
                "{error}"
            );
            let source = std::error::Error::source(&error)
                .and_then(|source| source.downcast_ref::<BinarySecurityTokenProblem>());
            assert_eq!(source, Some(&expected));
            assert_eq!(error.kind(), crate::ErrorKind::InvalidInput);
            let details = crate::Error::from(error).details_json();
            let details: serde_json::Value = serde_json::from_str(&details).unwrap();
            let reason = match expected {
                BinarySecurityTokenProblem::InvalidBase64 => "invalid_base64",
                BinarySecurityTokenProblem::InvalidNestedBase64 => "invalid_nested_base64",
            };
            assert_eq!(
                details,
                serde_json::json!({"type": "binary_security_token", "reason": reason})
            );
        }
        let mut trailing = der.clone();
        trailing.push(0);
        let oversized = "A".repeat(MAX_CERTIFICATE_BYTES * 2 + 1);
        for token in [
            String::new(),
            token(b"SECRET-CONTENT"),
            token(&der[..der.len() / 2]),
            token(&trailing),
            token(&nested.clone().into_bytes()),
            oversized,
        ] {
            let error = Certificate::from_binary_security_token(&token).unwrap_err();
            assert!(matches!(error, CertificateError::Invalid(_)), "{error}");
            for rendered in [error.to_string(), format!("{error:?}")] {
                assert!(!rendered.contains("SECRET-CONTENT"), "{rendered}");
                assert!(
                    token.is_empty() || !rendered.contains(&token[..16]),
                    "{rendered}"
                );
            }
        }
    }

    #[test]
    fn validity_period_is_inclusive_at_both_ends() {
        let cert = Certificate::from_pem(FIXTURE).unwrap();
        let second = chrono::Duration::seconds(1);
        assert!(cert.is_within_validity_period(cert.not_before()));
        assert!(cert.is_within_validity_period(cert.not_after()));
        assert!(!cert.is_within_validity_period(cert.not_before() - second));
        assert!(!cert.is_within_validity_period(cert.not_after() + second));
        // Offsets denote the same instant.
        let riyadh = FixedOffset::east_opt(3 * 3600).unwrap();
        assert!(cert.is_within_validity_period(cert.not_after().with_timezone(&riyadh)));
        assert!(
            !cert.is_within_validity_period((cert.not_after() + second).with_timezone(&riyadh))
        );
    }

    #[test]
    fn errors_classify_as_invalid_input() {
        let oversized = vec![0u8; MAX_CERTIFICATE_BYTES + 1];
        let error = Certificate::from_der(&oversized).unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::InvalidInput);
        assert!(error.to_string().contains("64 KiB"));
        let oversized = "A".repeat(MAX_CERTIFICATE_BYTES * 2 + 1);
        assert!(
            Certificate::from_pem(&oversized)
                .unwrap_err()
                .to_string()
                .contains("64 KiB")
        );
    }

    #[test]
    fn non_secp256k1_keys_are_unsupported() {
        // A P-256 SubjectPublicKeyInfo: well-formed, wrong curve.
        let p256 = Base64::decode_vec(
            "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEYP7UuiVanTHJYet0xjVtaMBJuJI7Yfps5mliLmDyn7Z5A/4QCLi8maQa6elWKLxk8vGyDC1+n1F3o8KU1EYimQ==",
        )
        .unwrap();
        assert!(matches!(
            PublicKey::from_spki_der(&p256),
            Err(CertificateError::UnsupportedKey(_))
        ));
        assert!(matches!(
            PublicKey::from_spki_der(b"not a key"),
            Err(CertificateError::Invalid(_))
        ));
        assert!(PublicKey::from_spki_pem("not a key").is_err());
    }

    /// A synthetic, self-signed certificate that has just become valid, and its key.
    pub(crate) fn certificate_with_san(attributes: &str) -> (Certificate, crate::csr::SigningKey) {
        use k256::pkcs8::EncodePrivateKey as _;
        use std::str::FromStr;
        use x509_cert::builder::{Builder, CertificateBuilder, profile};
        let key = k256::ecdsa::SigningKey::from_bytes((&[0x43; 32]).into()).unwrap();
        let subject = x509_cert::name::Name::from_str("CN=Test,O=Fatoora,C=SA").unwrap();
        let spki = x509_cert::spki::SubjectPublicKeyInfo::from_key(key.verifying_key()).unwrap();
        let mut builder = CertificateBuilder::new(
            profile::cabf::Root::new(false, subject).unwrap(),
            x509_cert::serial_number::SerialNumber::from(7u32),
            x509_cert::time::Validity::from_now(std::time::Duration::from_secs(60)).unwrap(),
            spki,
        )
        .unwrap();
        if !attributes.is_empty() {
            let name = x509_cert::name::Name::from_str(attributes).unwrap();
            let dns = x509_cert::der::asn1::Ia5String::new("example.sa").unwrap();
            builder
                .add_extension(&SubjectAltName(vec![
                    GeneralName::DnsName(dns),
                    GeneralName::DirectoryName(name),
                ]))
                .unwrap();
        }
        let cert = builder.build::<_, k256::ecdsa::DerSignature>(&key).unwrap();
        let certificate = Certificate::from_der(&cert.to_der().unwrap()).unwrap();
        let key = key.to_pkcs8_der().unwrap();
        let key = crate::csr::SigningKey::from_der(key.as_bytes()).unwrap();
        (certificate, key)
    }

    #[test]
    fn zatca_fields_are_none_when_absent_ambiguous_or_malformed() {
        let none = certificate_with_san("").0;
        assert_eq!((none.vat_number(), none.invoice_types()), (None, None));
        let printable = certificate_with_san("UID=300000000000003,title=0100").0;
        assert_eq!(printable.vat_number().unwrap().as_str(), "300000000000003");
        assert!(printable.permits_simplified_invoices() && !printable.permits_standard_invoices());
        let repeated = certificate_with_san("UID=300000000000003+UID=399999999900003,title=01").0;
        assert_eq!(repeated.vat_number(), None, "two UIDs are ambiguous");
        assert_eq!(repeated.invoice_types(), None, "title must be four flags");
        assert!(!repeated.permits_standard_invoices() && !repeated.permits_simplified_invoices());
        assert_eq!(
            certificate_with_san("title=1100").0.vat_number(),
            None,
            "missing UID"
        );
    }

    #[test]
    fn directory_text_accepts_every_string_encoding() {
        use x509_cert::der::asn1::{Ia5String, PrintableString, TeletexString, Utf8StringRef};
        let text = "300000000000003";
        for der in [
            Utf8StringRef::new(text).unwrap().to_der().unwrap(),
            PrintableString::new(text).unwrap().to_der().unwrap(),
            Ia5String::new(text).unwrap().to_der().unwrap(),
            TeletexString::new(text).unwrap().to_der().unwrap(),
        ] {
            let value = Any::from_der(&der).unwrap();
            assert_eq!(directory_text(&value).as_deref(), Some(text));
        }
        let integer = Any::from_der(&7u8.to_der().unwrap()).unwrap();
        assert_eq!(directory_text(&integer), None);
    }

    #[test]
    fn pem_must_hold_a_certificate() {
        let error =
            Certificate::from_pem("-----BEGIN PUBLIC KEY-----\nAAAA\n-----END PUBLIC KEY-----")
                .unwrap_err();
        assert!(error.to_string().contains("got PUBLIC KEY"), "{error}");
        for text in ["", "no PEM"] {
            let error = Certificate::from_pem(text).unwrap_err().to_string();
            assert!(error.contains("no CERTIFICATE PEM block found"), "{error}");
        }
    }

    #[test]
    fn invoice_type_flags_require_four_binary_digits() {
        assert!(invoice_type_flags("0100").as_deref() == Some("0100"));
        for bad in ["", "110", "11000", "1102", "abcd"] {
            assert!(invoice_type_flags(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_certificate_with_another_kind_of_key_parses_without_a_public_key() {
        // Synthetic and self-signed, with a P-256 key.
        let pem = include_str!("../tests/fixtures/certs/synthetic_p256.pem");
        let certificate = Certificate::from_pem(pem).unwrap();
        assert_eq!(certificate.subject(), "CN=Synthetic P-256");
        let error = certificate.public_key().unwrap_err();
        assert!(
            matches!(error, CertificateError::UnsupportedKey(_)),
            "{error}"
        );
        assert_eq!(error.kind(), crate::ErrorKind::InvalidInput);
    }

    #[test]
    fn a_malformed_key_in_a_certificate_is_invalid() {
        let valid = Certificate::from_pem(FIXTURE).unwrap();
        let key = valid.public_key().unwrap();
        let (spki, point) = (key.to_spki_der(), key.to_sec1());
        // A point that is not on the curve, and one with an unknown SEC1 tag.
        let mut off_curve = point.clone();
        off_curve[64] ^= 1;
        let mut bad_tag = point.clone();
        bad_tag[0] = 5;
        for malformed in [off_curve, bad_tag] {
            let mut der = valid.to_der();
            let offset = der.windows(65).position(|bytes| bytes == point).unwrap();
            der[offset..offset + 65].copy_from_slice(&malformed);
            let certificate = Certificate::from_der(&der).unwrap();
            assert_eq!(certificate.subject(), valid.subject());
            let mut key_der = spki.clone();
            key_der[spki.len() - 65..].copy_from_slice(&malformed);
            for error in [
                certificate.public_key().unwrap_err(),
                PublicKey::from_spki_der(&key_der).unwrap_err(),
            ] {
                assert!(matches!(error, CertificateError::Invalid(_)), "{error}");
            }
        }
    }

    #[test]
    fn public_key_encodings_agree() {
        let key = k256::ecdsa::SigningKey::from_bytes((&[0x42; 32]).into()).unwrap();
        let verifying = *key.verifying_key();
        let der = verifying.to_public_key_der().unwrap();
        let pem = verifying
            .to_public_key_pem(k256::pkcs8::LineEnding::LF)
            .unwrap();
        let expected = PublicKey::from_verifying_key(verifying);
        assert_eq!(PublicKey::from_spki_der(der.as_bytes()).unwrap(), expected);
        assert_eq!(PublicKey::from_spki_pem(&pem).unwrap(), expected);
        assert_eq!(
            PublicKey::from_sec1(&verifying.to_sec1_bytes()).unwrap(),
            expected
        );
        assert_eq!(expected.to_spki_der(), der.as_bytes());
        assert_eq!(expected.to_spki_pem(), pem);
        let point = expected.to_sec1();
        assert_eq!((point.len(), point[0]), (65, 4), "uncompressed");
        assert_eq!(PublicKey::from_sec1(&point).unwrap(), expected);
        assert!(expected.to_spki_der().ends_with(&point));

        let compressed = verifying.to_sec1_point(true);
        assert_eq!(
            PublicKey::from_sec1(compressed.as_bytes()).unwrap(),
            expected
        );
        assert_eq!(
            PublicKey::from_sec1(compressed.as_bytes())
                .unwrap()
                .to_sec1(),
            point
        );
        // A key stored compressed is the same key, but is written uncompressed.
        let mut compressed_der = vec![
            0x30, 0x36, 0x30, 0x10, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06,
            0x05, 0x2b, 0x81, 0x04, 0x00, 0x0a, 0x03, 0x22, 0x00,
        ];
        compressed_der.extend_from_slice(compressed.as_bytes());
        let loaded = PublicKey::from_spki_der(&compressed_der).unwrap();
        assert_eq!(loaded, expected);
        assert_eq!(loaded.to_spki_der(), der.as_bytes());
        assert!(PublicKey::from_sec1(&[4; 64]).is_err());
        assert!(PublicKey::from_sec1(&[4; 65]).is_err());
    }
}
