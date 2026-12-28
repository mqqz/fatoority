//! XML signing and signature helpers.
use crate::certificate::Certificate;
use crate::invoice::qr::QrPayload;
use crate::invoice::{FinalizedInvoice, InvoiceHash, InvoiceTimestamp, SignedInvoice};
use base64ct::{Base64, Encoding};
use k256::ecdsa::Signature;
#[cfg(test)]
use k256::pkcs8::EncodePublicKey;
use sha2::{Digest, Sha256};
use std::fmt::Write;
use thiserror::Error;
use x509_cert::der::Encode;

/// The time at which an invoice is signed, for the functions that take it from the caller, such
/// as [`FinalizedInvoice::sign_at`].
pub type SigningInstant = chrono::DateTime<chrono::FixedOffset>;

/// Errors emitted by signing operations.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SigningError {
    /// A cryptographic or encoding step failed (e.g. certificate DER/PEM encoding or hash decoding).
    #[error("Signing error: {0}")]
    SigningError(String),
    /// The XML could not be parsed, or the signed output failed its integrity postcondition.
    #[error("XML signing error: {0}")]
    Xml(#[source] crate::Diagnostic),
    /// The certificate, private key or document is unusable for signing (e.g. malformed DER/PEM,
    /// a key that does not match the certificate, or an inconsistent existing signature).
    #[error("invalid signing input: {0}")]
    InvalidInput(#[source] crate::Diagnostic),
    /// The invoice is above a limit of the library and cannot be signed. An invoice of about
    /// 2,000 lines reaches [`XmlLimit::Nodes`](super::xml::XmlLimit::Nodes).
    #[error("the invoice is too large to sign: {limit}")]
    TooLarge {
        /// The limit that the invoice is above; [`max`](super::xml::XmlLimit::max) gives its value.
        limit: super::xml::XmlLimit,
    },
    /// Serializing the invoice to XML failed.
    #[error("{0}")]
    Serialize(#[source] super::xml::InvoiceXmlError),
    /// The invoice data is invalid.
    #[error("{0}")]
    Invoice(#[from] super::InvoiceError),
    /// Building the QR payload failed.
    #[error("{0}")]
    Qr(#[from] super::QrCodeError),
}

/// The error for a signature that could not be put into the XML.
fn fragments_error(message: String) -> SigningError {
    // The signature made the XML longer than a document may be.
    if message == super::xml::edit::OUTPUT_TOO_LARGE {
        SigningError::TooLarge {
            limit: super::xml::XmlLimit::Bytes,
        }
    } else {
        invalid_input(message)
    }
}

#[cfg(test)]
mod size_error_tests {
    use super::{SigningError, fragments_error};
    use crate::invoice::xml::{InvoiceXmlError, XmlLimit, edit, lexical};

    #[test]
    fn only_the_size_of_the_output_is_too_large() {
        let error = fragments_error(edit::OUTPUT_TOO_LARGE.to_owned());
        let limit = XmlLimit::Bytes;
        assert!(matches!(error, SigningError::TooLarge { limit: found } if found == limit));
        let error = fragments_error("the signature has no place".to_owned());
        assert!(matches!(error, SigningError::InvalidInput(_)), "{error:?}");
    }

    #[test]
    fn an_invoice_that_cannot_be_written_is_not_too_large() {
        let source = crate::Diagnostic::new("no XML");
        let error = SigningError::from(InvoiceXmlError::Serialize { source });
        assert!(matches!(error, SigningError::Serialize(_)), "{error:?}");
    }

    #[test]
    fn output_that_fails_its_check_is_an_xml_error() {
        use crate::invoice::validation::integrity::{IntegrityError, verify_signed};
        let xml = "<Invoice/>";
        let text = |error: IntegrityError| match SigningError::from(error) {
            SigningError::Xml(diagnostic) => diagnostic.message().to_owned(),
            error => panic!("{error:?}"),
        };
        let code = text(verify_signed(xml).unwrap_err());
        assert!(code.starts_with("INTEGRITY_STRUCTURE: "), "{code}");
        assert_eq!(text(IntegrityError::Unchecked("no".into())), "no");
    }

    #[test]
    fn the_node_limit_of_the_parser_has_a_name() {
        let limit = XmlLimit::of(&lexical::XmlError::Limit(lexical::LIMIT_NODES));
        assert!(matches!(limit, Some(XmlLimit::Nodes)), "{limit:?}");
    }
}

impl From<super::xml::InvoiceXmlError> for SigningError {
    fn from(error: super::xml::InvoiceXmlError) -> Self {
        match error {
            super::xml::InvoiceXmlError::TooLarge { limit } => Self::TooLarge { limit },
            error => Self::Serialize(error),
        }
    }
}

impl From<super::validation::integrity::IntegrityError> for SigningError {
    fn from(error: super::validation::integrity::IntegrityError) -> Self {
        use super::validation::integrity::IntegrityError::{Finding, Unchecked};
        Self::Xml(crate::Diagnostic::new(match error {
            Finding(finding) => format!("{}: {}", finding.code, finding.message),
            Unchecked(message) => message,
        }))
    }
}

impl SigningError {
    /// Shared classification used by bindings.
    pub fn kind(&self) -> crate::ErrorKind {
        match self {
            Self::SigningError(_) => crate::ErrorKind::Crypto,
            Self::Xml(_) => crate::ErrorKind::Xml,
            Self::InvalidInput(_) | Self::TooLarge { .. } => crate::ErrorKind::InvalidInput,
            Self::Serialize(err) => err.kind(),
            Self::Invoice(err) => err.kind(),
            Self::Qr(err) => err.kind(),
        }
    }
}

/// Signature values read from or written to an invoice.
///
/// The accessors return the values stored in the signed XML and calculate nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignedProperties {
    pub(crate) invoice_hash: InvoiceHash,
    pub(crate) signature: String,
    pub(crate) public_key: String,
    pub(crate) issuer: String,
    pub(crate) serial: String,
    pub(crate) cert_hash: String,
    pub(crate) signed_props_hash: String,
    pub(crate) signing_time: InvoiceTimestamp,
    pub(crate) zatca_key_signature: Option<String>,
}

impl SignedProperties {
    /// The invoice hash stored in the signed XML; see
    /// [`SignedInvoice::invoice_hash`](crate::invoice::SignedInvoice::invoice_hash).
    ///
    /// Unlike [`cert_hash`](Self::cert_hash) and
    /// [`signed_props_hash`](Self::signed_props_hash), this is the hash of the invoice.
    pub fn invoice_hash(&self) -> &InvoiceHash {
        &self.invoice_hash
    }

    /// Base64 DER ECDSA signature over the invoice hash.
    pub fn signature(&self) -> &str {
        &self.signature
    }

    /// Base64 DER `SubjectPublicKeyInfo` of the signing certificate.
    pub fn public_key(&self) -> &str {
        &self.public_key
    }

    /// Base64 signature value of the signing certificate (made by its issuing CA), if available.
    pub fn zatca_key_signature(&self) -> Option<&str> {
        self.zatca_key_signature.as_deref()
    }

    /// Issuer distinguished name of the signing certificate.
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// Serial number of the signing certificate, in decimal.
    pub fn serial(&self) -> &str {
        &self.serial
    }

    /// Base64-encoded hex SHA-256 digest of the Base64 certificate, as embedded in `xades:CertDigest`.
    pub fn cert_hash(&self) -> &str {
        &self.cert_hash
    }

    /// Base64-encoded hex SHA-256 digest of the XAdES signed properties.
    pub fn signed_props_hash(&self) -> &str {
        &self.signed_props_hash
    }

    /// XAdES signing time (`xades:SigningTime`), in UTC.
    ///
    /// This is the time of the clock when signing began, not the issue time of the invoice.
    /// XML that already states a signing time keeps it.
    ///
    /// The XML element carries no zone suffix (`YYYY-MM-DDTHH:MM:SS`); the returned
    /// [`InvoiceTimestamp`] holds the same clock value in its canonical
    /// `YYYY-MM-DDTHH:MM:SSZ` form.
    pub fn signing_time(&self) -> &InvoiceTimestamp {
        &self.signing_time
    }

    #[cfg(test)]
    pub(crate) fn from_qr_parts(
        invoice_hash: &str,
        signature: &str,
        public_key: &str,
        zatca_key_signature: Option<&str>,
    ) -> Self {
        Self {
            invoice_hash: InvoiceHash::parse(invoice_hash).expect("test invoice hash"),
            signature: signature.to_string(),
            public_key: public_key.to_string(),
            issuer: "test".to_string(),
            serial: "test".to_string(),
            cert_hash: "test".to_string(),
            signed_props_hash: "test".to_string(),
            signing_time: InvoiceTimestamp::parse_xades(
                &chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
            )
            .expect("formatted signing time"),
            zatca_key_signature: zatca_key_signature.map(|s| s.to_string()),
        }
    }
}

/// Signs invoices with a certificate and an in-memory software key.
///
/// For keys held in an HSM or KMS, use two-phase signing instead:
/// [`FinalizedInvoice::begin_signing`] or [`crate::invoice::xml::begin_signing`].
///
/// # Examples
/// ```rust,no_run
/// use fatoora_core::invoice::sign::InvoiceSigner;
///
/// let cert_pem = std::fs::read_to_string("cert.pem")?;
/// let key_pem = std::fs::read_to_string("key.pem")?;
/// let signer = InvoiceSigner::from_pem(&cert_pem, &key_pem)?;
/// # let _ = signer;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct InvoiceSigner {
    certificate: Certificate,
    key: crate::csr::SigningKey,
}

fn invalid_input(message: impl Into<String>) -> SigningError {
    SigningError::InvalidInput(crate::Diagnostic::new(message))
}

fn certificate_input(error: crate::certificate::CertificateError) -> SigningError {
    invalid_input(format!("Certificate parse error: {error}"))
}

impl InvoiceSigner {
    /// Combine a certificate with its private key.
    ///
    /// # Errors
    /// Returns [`SigningError::InvalidInput`] if the certificate does not hold a
    /// secp256k1 key or the key does not match it.
    pub fn new(
        certificate: Certificate,
        key: crate::csr::SigningKey,
    ) -> Result<Self, SigningError> {
        let public = certificate.public_key().map_err(certificate_input)?;
        if public.verifying_key() != key.inner().verifying_key() {
            return Err(invalid_input(
                "private key does not match signing certificate",
            ));
        }
        Ok(Self { certificate, key })
    }

    /// Construct a signer from a DER certificate and a PKCS#8 DER private key.
    ///
    /// # Errors
    /// Returns [`SigningError::InvalidInput`] if either input cannot be parsed or
    /// the key does not match the certificate.
    pub fn from_der(cert_der: &[u8], private_key_der: &[u8]) -> Result<Self, SigningError> {
        let certificate = Certificate::from_der(cert_der).map_err(certificate_input)?;
        let key = crate::csr::SigningKey::from_der(private_key_der)
            .map_err(|e| invalid_input(format!("Private key parse error: {e}")))?;
        Self::new(certificate, key)
    }

    /// Construct a signer from a PEM certificate and a PKCS#8 PEM private key.
    ///
    /// # Errors
    /// Returns [`SigningError::InvalidInput`] if either input cannot be parsed or
    /// the key does not match the certificate.
    pub fn from_pem(cert_pem: &str, private_key_pem: &str) -> Result<Self, SigningError> {
        let certificate = Certificate::from_pem(cert_pem).map_err(certificate_input)?;
        let key = crate::csr::SigningKey::from_pem(private_key_pem.trim())
            .map_err(|e| invalid_input(format!("Private key parse error: {e}")))?;
        Self::new(certificate, key)
    }

    /// The signing certificate.
    pub fn certificate(&self) -> &Certificate {
        &self.certificate
    }

    pub(crate) fn sign(
        &self,
        invoice: FinalizedInvoice,
        at: Option<SigningInstant>,
    ) -> Result<SignedInvoice, SigningError> {
        let pending = PendingInvoiceSignature::prepare(invoice, &self.certificate, at)?;
        let signature = self.sign_prehash(pending.prehash())?;
        pending.finish(signature)
    }

    /// Sign a pre-built invoice XML string and return the signed XML.
    ///
    /// Bytes outside owned signing structures are preserved. Re-signing requires
    /// the same certificate. Preserve the returned XML without reformatting it.
    ///
    /// Generates signature material without running XSD or full business-rule
    /// validation. Signing success does not establish invoice compliance.
    ///
    /// # Errors
    /// Returns [`SigningError`] if XML parsing or signature application fails, or
    /// the certificate is outside its validity period.
    pub fn sign_xml(&self, xml: &str) -> Result<String, SigningError> {
        self.sign_xml_with(xml, None)
    }

    /// [`sign_xml`](Self::sign_xml) at a time that you give, instead of the time of the system
    /// clock: see [`FinalizedInvoice::sign_at`].
    ///
    /// # Errors
    /// Returns [`SigningError`] if XML parsing or signature application fails, or
    /// the certificate is outside its validity period at `at`.
    pub fn sign_xml_at(&self, xml: &str, at: SigningInstant) -> Result<String, SigningError> {
        self.sign_xml_with(xml, Some(at))
    }

    fn sign_xml_with(&self, xml: &str, at: Option<SigningInstant>) -> Result<String, SigningError> {
        let pending = PendingXmlSignature::prepare(xml, &self.certificate, at)?;
        let signature = self.sign_prehash(pending.prehash())?;
        pending.finish(signature)
    }

    #[cfg(test)]
    pub(crate) fn sign_xml_bundle(
        &self,
        xml: &str,
    ) -> Result<(SignedProperties, String), SigningError> {
        let pending = PendingXmlSignature::prepare(xml, &self.certificate, None)?;
        let signature = self.sign_prehash(pending.prehash())?;
        pending.prepared.finish(signature)
    }

    fn sign_prehash(&self, prehash: &[u8; 32]) -> Result<Signature, SigningError> {
        use k256::ecdsa::signature::hazmat::PrehashSigner;
        self.key.inner().sign_prehash(prehash).map_err(crypto_error)
    }
}

/// An invoice prepared for signing by an external signer (HSM, KMS, ...).
///
/// Sign [`prehash`](Self::prehash) with the certificate's private key, then pass
/// the signature to [`finish_der`](Self::finish_der) or
/// [`finish_raw`](Self::finish_raw). The prehash is the exact 32 bytes ECDSA
/// signs: the signer must not hash it again.
///
/// # Examples
/// ```rust,no_run
/// # fn kms_sign(prehash: &[u8; 32]) -> Vec<u8> { unimplemented!() }
/// # fn run(invoice: fatoora_core::invoice::FinalizedInvoice) -> Result<(), Box<dyn std::error::Error>> {
/// use fatoora_core::certificate::Certificate;
///
/// let cert = Certificate::from_pem(&std::fs::read_to_string("csid.pem")?)?;
/// let pending = invoice.begin_signing(&cert)?;
/// let signature = kms_sign(pending.prehash()); // DER ECDSA over the prehash
/// let signed = pending.finish_der(&signature)?;
/// # let _ = signed; Ok(()) }
/// ```
pub struct PendingInvoiceSignature {
    invoice: FinalizedInvoice,
    prepared: Prepared,
}

// Manual impls: the derived ones would print the whole invoice into a log.
impl std::fmt::Debug for PendingInvoiceSignature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingInvoiceSignature")
            .field("uuid", self.invoice.data().uuid())
            .field("invoice_hash", &self.prepared.invoice_hash)
            .finish_non_exhaustive()
    }
}

impl PendingInvoiceSignature {
    pub(crate) fn prepare(
        invoice: FinalizedInvoice,
        certificate: &Certificate,
        at: Option<SigningInstant>,
    ) -> Result<Self, SigningError> {
        let xml = invoice.to_xml()?;
        let prepared = Prepared::new(xml, certificate, at)?;
        Ok(Self { invoice, prepared })
    }

    /// The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
    pub fn prehash(&self) -> &[u8; 32] {
        &self.prepared.prehash
    }

    /// Complete signing with a DER-encoded ECDSA signature (AWS KMS, Google Cloud KMS).
    ///
    /// The signature is verified against the certificate's public key before the
    /// signed invoice is assembled. The pending signature is consumed either way;
    /// to retry, call `begin_signing` again.
    ///
    /// # Errors
    /// Returns [`SigningError::InvalidInput`] if the signature is malformed or does
    /// not verify, and [`SigningError`] if assembling the signed invoice fails.
    pub fn finish_der(self, signature: &[u8]) -> Result<SignedInvoice, SigningError> {
        self.finish(parse_der_signature(signature).map_err(invalid_input)?)
    }

    /// Complete signing with a raw 64-byte `r ‖ s` ECDSA signature (PKCS#11, Azure Key Vault).
    ///
    /// # Errors
    /// As for [`finish_der`](Self::finish_der).
    pub fn finish_raw(self, signature: &[u8]) -> Result<SignedInvoice, SigningError> {
        self.finish(parse_raw_signature(signature).map_err(invalid_input)?)
    }

    fn finish(self, signature: Signature) -> Result<SignedInvoice, SigningError> {
        let (signing, xml) = self.prepared.finish(signature)?;
        self.invoice
            .sign_with_bundle(signing, xml)
            .map_err(SigningError::from)
    }
}

/// Invoice XML prepared for signing by an external signer.
///
/// Created by [`crate::invoice::xml::begin_signing`]. Works like
/// [`PendingInvoiceSignature`] but returns the signed XML string.
pub struct PendingXmlSignature {
    prepared: Prepared,
}

impl std::fmt::Debug for PendingXmlSignature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingXmlSignature")
            .field("invoice_hash", &self.prepared.invoice_hash)
            .finish_non_exhaustive()
    }
}

impl PendingXmlSignature {
    pub(crate) fn prepare(
        xml: &str,
        certificate: &Certificate,
        at: Option<SigningInstant>,
    ) -> Result<Self, SigningError> {
        Ok(Self {
            prepared: Prepared::new(xml.to_owned(), certificate, at)?,
        })
    }

    /// The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
    pub fn prehash(&self) -> &[u8; 32] {
        &self.prepared.prehash
    }

    /// Complete signing with a DER-encoded ECDSA signature and return the signed XML.
    ///
    /// # Errors
    /// Returns [`SigningError::InvalidInput`] if the signature is malformed or does
    /// not verify against the certificate's public key.
    pub fn finish_der(self, signature: &[u8]) -> Result<String, SigningError> {
        self.finish(parse_der_signature(signature).map_err(invalid_input)?)
    }

    /// Complete signing with a raw 64-byte `r ‖ s` ECDSA signature and return the signed XML.
    ///
    /// # Errors
    /// As for [`finish_der`](Self::finish_der).
    pub fn finish_raw(self, signature: &[u8]) -> Result<String, SigningError> {
        self.finish(parse_raw_signature(signature).map_err(invalid_input)?)
    }

    fn finish(self, signature: Signature) -> Result<String, SigningError> {
        self.prepared.finish(signature).map(|(_, xml)| xml)
    }
}

/// Parse a DER ECDSA signature.
pub(crate) fn parse_der_signature(bytes: &[u8]) -> Result<Signature, String> {
    Signature::from_der(bytes).map_err(|_| "signature is not a DER ECDSA signature".to_owned())
}

/// Parse a raw `r ‖ s` ECDSA signature.
pub(crate) fn parse_raw_signature(bytes: &[u8]) -> Result<Signature, String> {
    if bytes.len() != 64 {
        return Err(format!(
            "raw ECDSA signature must be 64 bytes (r ‖ s), got {}",
            bytes.len()
        ));
    }
    Signature::from_slice(bytes)
        .map_err(|_| "signature is not a valid raw ECDSA signature".to_owned())
}

/// Normalize to low-S and verify a signature over `prehash`.
pub(crate) fn verify_prehash(
    key: &k256::ecdsa::VerifyingKey,
    prehash: &[u8; 32],
    signature: Signature,
) -> Result<Signature, String> {
    use k256::ecdsa::signature::hazmat::PrehashVerifier;
    let signature = signature.normalize_s();
    key.verify_prehash(prehash, &signature).map_err(|_| {
        "signature does not verify against the public key; sign the 32-byte prehash \
         as-is with the matching private key, without hashing it again"
            .to_owned()
    })?;
    Ok(signature)
}

// Everything except the signature value, captured before the external signer runs.
struct Prepared {
    xml: String,
    certificate: Certificate,
    public_key: k256::ecdsa::VerifyingKey,
    signing_time: InvoiceTimestamp,
    invoice_hash: InvoiceHash,
    prehash: [u8; 32],
    properties: String,
    cert_hash: String,
    issuer: String,
    serial: String,
}

impl Prepared {
    fn new(
        xml: String,
        certificate: &Certificate,
        at: Option<SigningInstant>,
    ) -> Result<Self, SigningError> {
        use super::xml::{XmlLimit, fragments, lexical};
        lexical::document(&xml).map_err(|error| match XmlLimit::of(&error) {
            Some(limit) => SigningError::TooLarge { limit },
            None => SigningError::Xml(crate::Diagnostic::new(error.to_string())),
        })?;
        let public_key = *certificate
            .public_key()
            .map_err(certificate_input)?
            .verifying_key();
        // One reading of the clock: the certificate is valid at the stated signing time.
        let now = match at {
            Some(at) => at,
            None => crate::clock::now()?,
        };
        certificate.ensure_valid_at(now)?;
        let signing_time =
            match fragments::signing_time(&xml, certificate.der()).map_err(invalid_input)? {
                Some(stated) => InvoiceTimestamp::parse_xades(&stated)?,
                None => InvoiceTimestamp::from_naive_utc(now.naive_utc()),
            };
        let digest = invoice_digest(&xml)?;
        let prehash: [u8; 32] = Sha256::digest(digest).into();
        let invoice_hash = Base64::encode_string(&digest);
        let cert_hash = certificate_hash_base64(certificate.inner())?;
        let (issuer, serial) = issuer_and_serial(certificate.inner())?;
        let properties =
            signed_properties_xml(signing_time.xades_str(), &cert_hash, &issuer, &serial);
        Ok(Self {
            xml,
            certificate: certificate.clone(),
            public_key,
            signing_time,
            invoice_hash: InvoiceHash::parse(invoice_hash)?,
            prehash,
            properties,
            cert_hash,
            issuer,
            serial,
        })
    }

    fn finish(self, signature: Signature) -> Result<(SignedProperties, String), SigningError> {
        use super::xml::fragments;
        let signature =
            verify_prehash(&self.public_key, &self.prehash, signature).map_err(invalid_input)?;
        let certificate = self.certificate.der();
        let public = self
            .certificate
            .inner()
            .tbs_certificate()
            .subject_public_key_info()
            .to_der()
            .map_err(|e| SigningError::SigningError(e.to_string()))?;
        let signing = SignedProperties {
            invoice_hash: self.invoice_hash,
            signature: Base64::encode_string(signature.to_der().as_bytes()),
            public_key: Base64::encode_string(&public),
            issuer: self.issuer,
            serial: self.serial,
            cert_hash: self.cert_hash,
            signed_props_hash: signed_properties_hash_base64(&self.properties)?,
            signing_time: self.signing_time,
            zatca_key_signature: Some(certificate_signature_base64(self.certificate.inner())?),
        };
        let xml = self.xml;
        let applicability = super::qr::QrApplicability::from_xml(&xml)?;
        let qr = QrPayload::from_xml(&xml)?
            .with_signing_parts(
                Some(signing.invoice_hash().as_str()),
                Some(signing.signature()),
                Some(signing.public_key()),
                if applicability == super::qr::QrApplicability::Simplified {
                    signing.zatca_key_signature()
                } else {
                    None
                },
            )
            .encode()?;
        let fragments = fragments::render(
            &self.properties,
            signing.invoice_hash().as_str(),
            signing.signature(),
            &signing.signed_props_hash,
            &Base64::encode_string(certificate),
            &qr,
        )
        .map_err(|e| SigningError::Xml(crate::Diagnostic::new(e)))?;
        let output =
            fragments::apply_signature_fragments(&xml, &fragments).map_err(fragments_error)?;
        super::validation::integrity::signing_postcondition(&output, &signing, certificate, &qr)
            .map_err(|e| SigningError::Xml(crate::Diagnostic::new(e)))?;
        Ok((signing, output))
    }
}

// Canonicalize the original source before hashing.

pub(crate) fn invoice_hash_base64_from_xml(xml: &str) -> Result<String, SigningError> {
    invoice_digest(xml).map(|digest| Base64::encode_string(&digest))
}

fn invoice_digest(xml: &str) -> Result<[u8; 32], SigningError> {
    let canonical = super::xml::canonicalize::prepare_invoice_digest_input(xml).map_err(
        |error| match error {
            super::xml::canonicalize::DigestInputError::TooLarge(limit) => {
                SigningError::TooLarge { limit }
            }
            error => SigningError::Xml(crate::Diagnostic::new(error.to_string())),
        },
    )?;
    Ok(Sha256::digest(canonical).into())
}

fn crypto_error(error: impl std::fmt::Display) -> SigningError {
    SigningError::SigningError(error.to_string())
}

fn certificate_hash_base64(cert: &x509_cert::Certificate) -> Result<String, SigningError> {
    let der = cert.to_der().map_err(|e| {
        SigningError::SigningError(format!("Certificate DER encoding error: {e:?}"))
    })?;
    let b64_der = Base64::encode_string(der.as_ref());
    let hash = Sha256::digest(b64_der.as_bytes());
    Ok(hex_hash_to_base64(&hash))
}

pub(crate) fn certificate_signature_base64(
    cert: &x509_cert::Certificate,
) -> Result<String, SigningError> {
    let bytes = cert.signature().as_bytes().ok_or_else(|| {
        SigningError::InvalidInput(crate::Diagnostic::new(
            "certificate signature is not byte-aligned",
        ))
    })?;
    Ok(Base64::encode_string(bytes))
}

fn issuer_and_serial(cert: &x509_cert::Certificate) -> Result<(String, String), SigningError> {
    let serial_bytes = cert.tbs_certificate().serial_number().as_bytes();
    let serial = serial_bytes_to_decimal_string(serial_bytes);

    let subject = cert.tbs_certificate().issuer().to_string();
    let subject = subject
        .split(',')
        .map(|part| part.trim())
        .collect::<Vec<_>>()
        .join(", ");
    Ok((subject, serial))
}

pub(crate) fn serial_bytes_to_decimal_string(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "0".to_string();
    }

    let mut digits: Vec<u8> = vec![0];
    for &byte in bytes {
        let mut carry = byte as u32;
        for digit in digits.iter_mut() {
            let value = (*digit as u32) * 256 + carry;
            *digit = (value % 10) as u8;
            carry = value / 10;
        }
        while carry > 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }

    while digits.len() > 1 && matches!(digits.last(), Some(0)) {
        digits.pop();
    }

    digits.iter().rev().map(|d| (b'0' + *d) as char).collect()
}

fn signed_properties_xml(
    signing_time: &str,
    cert_hash_b64: &str,
    issuer: &str,
    serial: &str,
) -> String {
    let signing_time = super::xml::fragments::text(signing_time);
    let cert_hash_b64 = super::xml::fragments::text(cert_hash_b64);
    let issuer = super::xml::fragments::text(issuer);
    let serial = super::xml::fragments::text(serial);
    format!(
        concat!(
            r#"<xades:SignedProperties xmlns:xades="http://uri.etsi.org/01903/v1.3.2#" Id="xadesSignedProperties">"#,
            "\n{indent:>18}<xades:SignedSignatureProperties>",
            "\n{indent:>20}<xades:SigningTime>{signing_time}</xades:SigningTime>",
            "\n{indent:>20}<xades:SigningCertificate>",
            "\n{indent:>22}<xades:Cert>",
            "\n{indent:>24}<xades:CertDigest>",
            "\n{indent:>26}<ds:DigestMethod xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\" Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/>",
            "\n{indent:>26}<ds:DigestValue xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\">{digest_value}</ds:DigestValue>",
            "\n{indent:>24}</xades:CertDigest>",
            "\n{indent:>24}<xades:IssuerSerial>",
            "\n{indent:>26}<ds:X509IssuerName xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\">{x509_issuer_name}</ds:X509IssuerName>",
            "\n{indent:>26}<ds:X509SerialNumber xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\">{x509_serial_number}</ds:X509SerialNumber>",
            "\n{indent:>24}</xades:IssuerSerial>",
            "\n{indent:>22}</xades:Cert>",
            "\n{indent:>20}</xades:SigningCertificate>",
            "\n{indent:>18}</xades:SignedSignatureProperties>",
            "\n{indent:>16}</xades:SignedProperties>",
        ),
        indent = "",
        signing_time = signing_time,
        digest_value = cert_hash_b64,
        x509_issuer_name = issuer,
        x509_serial_number = serial,
    )
    .replace("\r\n", "\n")
    .to_string()
}

fn signed_properties_hash_base64(signed_props_xml: &str) -> Result<String, SigningError> {
    let hash = Sha256::digest(signed_props_xml.as_bytes());
    Ok(hex_hash_to_base64(&hash))
}

fn hex_hash_to_base64(hash: &[u8]) -> String {
    let mut hex_hash = String::with_capacity(hash.len() * 2);
    for byte in hash {
        let _ = write!(&mut hex_hash, "{:02x}", byte);
    }
    Base64::encode_string(hex_hash.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::ecdsa::SigningKey;
    use std::str::FromStr;
    use x509_cert::{
        builder::{Builder, CertificateBuilder, profile},
        name::Name,
        serial_number::SerialNumber,
        spki::SubjectPublicKeyInfo,
        time::Validity,
    };

    #[test]
    fn serial_bytes_to_decimal_handles_large_values() {
        assert_eq!(serial_bytes_to_decimal_string(&[0x01]), "1");
        assert_eq!(serial_bytes_to_decimal_string(&[0x01, 0x00]), "256");
        assert_eq!(serial_bytes_to_decimal_string(&[0x00, 0x01]), "1");
        assert_eq!(serial_bytes_to_decimal_string(&[0xFF, 0xFF]), "65535");
    }

    #[test]
    fn certificate_hash_base64_matches_manual_digest() {
        let key = SigningKey::from_bytes((&[0x22; 32]).into()).expect("signing key");
        let cert = build_test_cert(&key);
        let cert_der = cert.to_der().expect("der");
        let b64_der = Base64::encode_string(cert_der.as_slice());
        let hash = sha2::Sha256::digest(b64_der.as_bytes());
        let mut hex_hash = String::with_capacity(hash.len() * 2);
        for byte in hash {
            use std::fmt::Write;
            let _ = write!(&mut hex_hash, "{:02x}", byte);
        }
        let expected = Base64::encode_string(hex_hash.as_bytes());
        let actual = certificate_hash_base64(&cert).expect("cert hash");
        assert_eq!(actual, expected);
    }

    #[test]
    fn issuer_and_serial_extracts_values() {
        let key = SigningKey::from_bytes((&[0x33; 32]).into()).expect("signing key");
        let cert = build_test_cert(&key);
        let (issuer, serial) = issuer_and_serial(&cert).expect("issuer serial");
        assert!(issuer.contains("CN=Test"));
        assert_eq!(serial, "1");
    }

    #[test]
    fn signed_properties_hash_base64_matches_manual_digest() {
        let signing_time = "2024-02-02T10:30:00";
        let digest_value = "digest";
        let issuer = "issuer";
        let serial = "123";
        let xml = signed_properties_xml(signing_time, digest_value, issuer, serial);
        let hash = sha2::Sha256::digest(xml.as_bytes());
        let mut hex_hash = String::with_capacity(hash.len() * 2);
        for byte in hash {
            use std::fmt::Write;
            let _ = write!(&mut hex_hash, "{:02x}", byte);
        }
        let expected = Base64::encode_string(hex_hash.as_bytes());
        let actual = signed_properties_hash_base64(&xml).expect("signed props hash");
        assert_eq!(actual, expected);
    }

    #[test]
    fn debug_output_leaves_the_invoice_out() {
        let signer = test_signer(&SigningKey::from_bytes((&[0x55; 32]).into()).unwrap());
        let xml =
            include_str!("../../tests/fixtures/sdk-parity/cases/simplified-invoice/input.xml");
        let invoice = super::super::FinalizedInvoice::from_xml(xml).unwrap();
        let (uuid, name) = (invoice.data().uuid(), invoice.data().seller().name());
        let pending = invoice.clone().begin_signing(signer.certificate()).unwrap();
        let pending_xml = PendingXmlSignature::prepare(xml, signer.certificate(), None).unwrap();
        for (shown, expected) in [
            (format!("{invoice:?}"), vec![uuid.as_str()]),
            (format!("{:?}", invoice.data()), vec![uuid.as_str()]),
            (
                format!("{pending:?}"),
                vec![uuid.as_str(), pending.prepared.invoice_hash.as_str()],
            ),
            (
                format!("{pending_xml:?}"),
                vec![pending_xml.prepared.invoice_hash.as_str()],
            ),
        ] {
            for value in expected {
                assert!(shown.contains(value), "{value}: {shown}");
            }
            assert!(!shown.contains(name) && !shown.contains("<"), "{shown}");
        }
    }

    #[test]
    fn postcondition_detects_corrupt_excluded_material_for_every_invoice_type() {
        let key = SigningKey::from_bytes((&[0x55; 32]).into()).unwrap();
        let signer = test_signer(&key);
        for input in [
            include_str!("../../tests/fixtures/sdk-parity/cases/simplified-invoice/input.xml"),
            include_str!("../../tests/fixtures/sdk-parity/cases/standard-invoice/input.xml"),
        ] {
            let (signing, output) = signer.sign_xml_bundle(input).unwrap();
            let doc = super::super::xml::lexical::document(&output).unwrap();
            let qr = super::super::xml::nav::document_reference(
                super::super::xml::nav::Element::invoice(&doc),
                "QR",
            )
            .aggregate("Attachment")
            .basic("EmbeddedDocumentBinaryObject")
            .content()
            .unwrap();
            let cert = signer.certificate().to_der();
            for changed in [
                output.replace(signing.signature(), "AQ=="),
                output.replace(signing.cert_hash(), "AQ=="),
                output.replace(signing.signing_time().xades_str(), "2000-01-01T00:00:00"),
                output.replace("URI=\"#xadesSignedProperties\"", "URI=\"#other\""),
                output.replace(&qr, "AQFB"),
            ] {
                assert_ne!(changed, output);
                assert_eq!(
                    invoice_hash_base64_from_xml(&changed).unwrap(),
                    signing.invoice_hash().as_str()
                );
                assert!(
                    super::super::validation::integrity::signing_postcondition(
                        &changed, &signing, &cert, &qr
                    )
                    .is_err()
                );
            }
        }
    }

    #[test]
    fn unexpected_crypto_failures_classify_as_crypto() {
        assert_eq!(crypto_error("boom").kind(), crate::ErrorKind::Crypto);
    }

    #[test]
    fn pre_sign_validity_check_uses_the_current_instant_inclusively() {
        let key = SigningKey::from_bytes((&[0x66; 32]).into()).unwrap();
        let signer = test_signer(&key);
        let cert = signer.certificate().clone();
        let xml =
            include_str!("../../tests/fixtures/sdk-parity/cases/simplified-invoice/input.xml");
        let second = chrono::Duration::seconds(1);
        let riyadh = chrono::FixedOffset::east_opt(3 * 3600).unwrap();
        let minus_ten = chrono::FixedOffset::west_opt(10 * 3600).unwrap();
        for (at, ok) in [
            (cert.not_before() - second, false),
            (cert.not_before(), true),
            (cert.not_after(), true),
            (cert.not_after() + second, false),
        ] {
            // The same instant in any offset yields the same decision.
            for zone in [at, at.with_timezone(&riyadh), at.with_timezone(&minus_ten)] {
                let result = crate::clock::with_test_time(zone, || signer.sign_xml(xml));
                assert_eq!(result.is_ok(), ok, "{zone}: {result:?}");
                let pending = crate::clock::with_test_time(zone, || {
                    PendingXmlSignature::prepare(xml, &cert, None)
                });
                assert_eq!(pending.is_ok(), ok, "{zone}");
            }
        }
    }

    #[test]
    fn signing_time_is_the_clock_in_utc_and_not_the_issue_time() {
        let key = SigningKey::from_bytes((&[0x66; 32]).into()).unwrap();
        let signer = test_signer(&key);
        // Issued in 2022. The clock is in Riyadh, with a fraction of a second.
        let xml =
            include_str!("../../tests/fixtures/sdk-parity/cases/simplified-invoice/input.xml");
        let riyadh = chrono::FixedOffset::east_opt(3 * 3600).unwrap();
        let now = (signer.certificate().not_before() + chrono::Duration::milliseconds(1999))
            .with_timezone(&riyadh);
        let expected = now.to_utc().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let (signing, signed) =
            crate::clock::with_test_time(now, || signer.sign_xml_bundle(xml)).unwrap();
        assert_eq!(signing.signing_time().as_str(), expected);

        // Signing begins with `begin_signing`. The external signer can take its time.
        let pending = crate::clock::with_test_time(now, || {
            PendingXmlSignature::prepare(xml, signer.certificate(), None)
        })
        .unwrap();
        let signature = signer.sign_prehash(pending.prehash()).unwrap();
        assert_eq!(pending.finish(signature).unwrap(), signed);

        // XML that states a signing time keeps it.
        let later = now + chrono::Duration::minutes(30);
        let again = crate::clock::with_test_time(later, || signer.sign_xml(&signed)).unwrap();
        assert_eq!(again, signed);
    }

    fn test_signer(key: &SigningKey) -> InvoiceSigner {
        let cert = Certificate::from_der(&build_test_cert(key).to_der().unwrap()).unwrap();
        InvoiceSigner::new(cert, crate::csr::SigningKey::from_k256(key.clone())).unwrap()
    }

    fn build_test_cert(key: &SigningKey) -> x509_cert::Certificate {
        let serial_number = SerialNumber::from(1u32);
        let validity = Validity::from_now(std::time::Duration::new(3600, 0)).expect("validity");
        let subject = Name::from_str("CN=Test,O=Fatoora,C=SA").expect("subject");
        let profile = profile::cabf::Root::new(false, subject).expect("profile");
        let public_key = key.verifying_key();
        let spki_der = public_key.to_public_key_der().expect("public key der");
        let pub_key = SubjectPublicKeyInfo::try_from(spki_der.as_bytes()).expect("spki");
        let builder =
            CertificateBuilder::new(profile, serial_number, validity, pub_key).expect("builder");
        builder
            .build::<_, k256::ecdsa::DerSignature>(key)
            .expect("certificate")
    }
}

#[cfg(test)]
mod sdk_canonical_corpus {
    use crate::invoice::xml::canonicalize;
    #[test]
    fn canonical_bytes_match_pinned_sdk() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdk-parity");
        let manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
        let mut count = 0;
        for case in manifest["cases"].as_array().unwrap() {
            if case["kind"].as_str().unwrap().starts_with("csr") || case["kind"] == "malformed" {
                continue;
            }
            let id = case["id"].as_str().unwrap();
            let directory = root.join("cases").join(id);
            let xml = std::fs::read_to_string(directory.join("input.xml")).unwrap();
            let expected = std::fs::read_to_string(directory.join("canonical.xml")).unwrap();
            assert_eq!(
                String::from_utf8(canonicalize::prepare_invoice_digest_input(&xml).unwrap())
                    .unwrap(),
                expected,
                "SDK canonical bytes: {id}"
            );
            count += 1;
        }
        assert_eq!(count, 38, "required canonical cases missing");
    }
}

#[cfg(test)]
mod migration_canonical_corpus {
    use super::*;
    use crate::invoice::xml::canonicalize;

    #[test]
    fn corrected_dom_canonical_bytes_are_frozen() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/xml-migration");
        let manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
        let artifacts = manifest["artifacts"].as_object().unwrap();
        assert_eq!(artifacts.len(), 10);
        for (path, expected) in artifacts {
            let bytes = std::fs::read(root.join(path)).unwrap();
            assert_eq!(
                format!("{:x}", Sha256::digest(&bytes)),
                expected.as_str().unwrap(),
                "{path}"
            );
            if let Some(case) = path.strip_suffix("/input.xml") {
                let xml = std::str::from_utf8(&bytes).unwrap();
                let expected =
                    std::fs::read_to_string(root.join(case).join("canonical.xml")).unwrap();
                assert_eq!(
                    String::from_utf8(canonicalize::prepare_invoice_digest_input(xml).unwrap())
                        .unwrap(),
                    expected,
                    "{case}"
                );
            }
        }
    }
}
