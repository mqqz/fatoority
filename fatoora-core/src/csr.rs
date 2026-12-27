//! CSR generation and helpers.
use crate::certificate::PublicKey;
use crate::config::Environment;
use base64ct::{Base64, Encoding};
use ecdsa;
use ecdsa::elliptic_curve::Generate;
use java_properties::PropertiesIter;
use k256::pkcs8::{DecodePrivateKey, EncodePrivateKey, LineEnding as KeyLineEnding};
use k256::{
    Secp256k1,
    ecdsa::{SigningKey as K256SigningKey, VerifyingKey},
};
use sha2::{Digest, Sha256};
use std::{
    io::Cursor,
    path::{self, PathBuf},
    str::FromStr,
    vec,
};
use thiserror::Error;
use x509_cert::{
    builder::{Builder, RequestBuilder},
    der::{
        AnyRef, Decode, Encode, EncodePem, Length, Result as DerResult, Writer, asn1::BitString,
        pem::LineEnding as CsrLineEnding,
    },
    ext::{
        Criticality, Extension,
        pkix::{SubjectAltName, name::GeneralName},
    },
    name,
    request::CertReq,
    spki::{AlgorithmIdentifier, SignatureAlgorithmIdentifier},
};

/// ecdsa-with-SHA256, the signature algorithm of a request.
const ECDSA_WITH_SHA256: x509_cert::der::asn1::ObjectIdentifier =
    x509_cert::der::asn1::ObjectIdentifier::new_unwrap("1.2.840.10045.4.3.2");

/// Errors that can occur while generating or validating CSRs.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CsrError {
    /// The CSR properties file could not be read.
    #[error("failed to open CSR config file '{path}': {source}")]
    Io {
        /// Path of the file that could not be read.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse CSR properties from '{path}': {source}")]
    /// The CSR properties text is not valid Java properties syntax.
    PropertiesRead {
        /// Source file path, or `<properties>` when parsing an in-memory string.
        path: PathBuf,
        /// Parser diagnostic, including the line number when known.
        #[source]
        source: crate::Diagnostic,
    },

    /// A required `csr.*` property key is absent.
    #[error("missing required CSR property '{key}' in file '{path}'")]
    MissingProperty {
        /// Source file path, or `<properties>` when parsing an in-memory string.
        path: PathBuf,
        /// The missing property key, e.g. `csr.common.name`.
        key: String,
    },

    /// The subject distinguished name built from the properties is invalid.
    #[error("invalid subject distinguished name constructed from provided fields: {message}")]
    InvalidSubject {
        /// Description of the failure.
        message: String,
    },

    /// The Subject Alternative Name built from the properties is invalid.
    #[error("invalid Subject Alternative Name (SAN) from fields: {message}")]
    InvalidSan {
        /// Description of the failure.
        message: String,
    },

    /// The CSR request builder could not be created.
    #[error("failed to construct CSR request: {message}")]
    RequestBuild {
        /// Description of the failure.
        message: String,
    },

    #[error("failed adding CSR extension '{which}': {message}")]
    /// A CSR extension could not be added to the request.
    AddExtension {
        /// Name of the extension: `TemplateName` or `SubjectAltName`.
        which: &'static str,
        /// Description of the failure.
        message: String,
    },

    /// Signing or assembling the final CSR failed.
    #[error("failed to build CSR: {message}")]
    CsrBuild {
        /// Description of the failure.
        message: String,
    },

    /// A signing key could not be decoded from PKCS#8 DER or PEM.
    #[error("failed to decode signing key: {message}")]
    KeyDecode {
        /// Description of the failure.
        message: String,
    },

    /// A signing key could not be encoded as PKCS#8 DER or PEM.
    #[error("failed to encode signing key: {message}")]
    KeyEncode {
        /// Description of the failure.
        message: String,
    },

    /// A saved certificate request could not be read from DER or PEM.
    #[error("failed to read certificate request: {0}")]
    Decode(#[source] crate::Diagnostic),

    #[error("failed DER encoding for {context}: {source}")]
    /// DER/PEM encoding of a certificate request failed.
    DerEncode {
        /// What was being encoded.
        context: &'static str,
        /// Encoder diagnostic.
        #[source]
        source: crate::Diagnostic,
    },

    /// An externally produced CSR signature is malformed or does not verify
    /// against the supplied public key.
    #[error("invalid CSR signature: {message}")]
    InvalidSignature {
        /// Description of the failure.
        message: String,
    },

    /// A CSR property value failed validation (empty, forbidden characters,
    /// non alpha-2 country code, or an invoice type that is not four binary digits).
    #[error("validation error: {message}")]
    Validation {
        /// The [`CsrFields`] field that failed, e.g. `"invoice_type"`.
        field: &'static str,
        /// Description of the failed rule.
        message: String,
    },
}

impl CsrError {
    /// Shared classification used by bindings.
    pub fn kind(&self) -> crate::ErrorKind {
        match self {
            Self::Io { .. } => crate::ErrorKind::Io,
            Self::PropertiesRead { .. } => crate::ErrorKind::Parse,
            Self::MissingProperty { .. } => crate::ErrorKind::InvalidInput,
            Self::InvalidSubject { .. } => crate::ErrorKind::InvalidInput,
            Self::InvalidSan { .. } => crate::ErrorKind::InvalidInput,
            Self::RequestBuild { .. } => crate::ErrorKind::Crypto,
            Self::AddExtension { .. } => crate::ErrorKind::Crypto,
            Self::CsrBuild { .. } => crate::ErrorKind::Crypto,
            Self::DerEncode { .. } => crate::ErrorKind::Crypto,
            Self::Decode(_) => crate::ErrorKind::InvalidInput,
            Self::KeyDecode { .. } => crate::ErrorKind::InvalidInput,
            Self::KeyEncode { .. } => crate::ErrorKind::Crypto,
            Self::Validation { .. } => crate::ErrorKind::Validation,
            Self::InvalidSignature { .. } => crate::ErrorKind::InvalidInput,
        }
    }
}

struct TemplateNameExtension(pub String);

impl const_oid::AssociatedOid for TemplateNameExtension {
    const OID: const_oid::ObjectIdentifier =
        const_oid::ObjectIdentifier::new_unwrap("1.3.6.1.4.1.311.20.2");
}

impl Encode for TemplateNameExtension {
    fn encoded_len(&self) -> DerResult<Length> {
        self.0.encoded_len()
    }
    fn encode(&self, encoder: &mut impl Writer) -> DerResult<()> {
        self.0.encode(encoder)
    }
}

impl Criticality for TemplateNameExtension {
    fn criticality(&self, _name: &name::Name, _exts: &[Extension]) -> bool {
        false
    }
}

impl Environment {
    const fn as_template_bytes(&self) -> &'static [u8] {
        match self {
            Environment::NonProduction => b"TSTZATCA-Code-Signing",
            Environment::Simulation => b"PREZATCA-Code-Signing",
            Environment::Production => b"ZATCA-Code-Signing",
        }
    }

    fn to_extension(self) -> Result<TemplateNameExtension, CsrError> {
        let bytes = self.as_template_bytes();
        // The SDK encodes the template's inner value as ASN.1 UTF8String.
        // Extension itself supplies the surrounding OCTET STRING.
        Ok(TemplateNameExtension(
            String::from_utf8(bytes.to_vec()).expect("ASCII template name"),
        ))
    }
}

/// Wrapper for CSR signing keys.
///
/// The key in this value is erased from memory when the value is dropped. What
/// [`to_der`](Self::to_der) and [`to_pem`](Self::to_pem) return is not: it is an ordinary
/// `Vec<u8>` or `String` with the private key, and erasing it, for example with the
/// `zeroize` crate, is up to you.
#[derive(Debug, Clone)]
pub struct SigningKey {
    inner: K256SigningKey,
}

impl SigningKey {
    /// Generate a new random secp256k1 signing key.
    pub fn generate() -> Self {
        Self {
            inner: ecdsa::SigningKey::<Secp256k1>::generate(),
        }
    }

    /// Decode a secp256k1 private key from PKCS#8 DER bytes.
    ///
    /// # Errors
    /// Returns [`CsrError::KeyDecode`] if the bytes are not a valid PKCS#8
    /// secp256k1 private key.
    pub fn from_der(der: &[u8]) -> Result<Self, CsrError> {
        let inner = K256SigningKey::from_pkcs8_der(der).map_err(|e| CsrError::KeyDecode {
            message: e.to_string(),
        })?;
        Ok(Self { inner })
    }

    /// Decode a secp256k1 private key from a PKCS#8 PEM string (`BEGIN PRIVATE KEY`).
    ///
    /// # Errors
    /// Returns [`CsrError::KeyDecode`] if the text is not a valid PKCS#8 PEM
    /// secp256k1 private key.
    pub fn from_pem(pem: &str) -> Result<Self, CsrError> {
        let inner = K256SigningKey::from_pkcs8_pem(pem).map_err(|e| CsrError::KeyDecode {
            message: e.to_string(),
        })?;
        Ok(Self { inner })
    }

    /// Encode the key as PKCS#8 DER bytes.
    ///
    /// # Errors
    /// Returns [`CsrError::KeyEncode`] if PKCS#8 encoding fails.
    pub fn to_der(&self) -> Result<Vec<u8>, CsrError> {
        let doc =
            self.inner
                .to_pkcs8_der()
                .map_err(|e: k256::pkcs8::Error| CsrError::KeyEncode {
                    message: e.to_string(),
                })?;
        Ok(doc.as_bytes().to_vec())
    }

    /// Encode the key as a PKCS#8 PEM string with LF line endings.
    ///
    /// # Errors
    /// Returns [`CsrError::KeyEncode`] if PKCS#8 encoding fails.
    pub fn to_pem(&self) -> Result<String, CsrError> {
        let pem = self
            .inner
            .to_pkcs8_pem(KeyLineEnding::LF)
            .map_err(|e: k256::pkcs8::Error| CsrError::KeyEncode {
                message: e.to_string(),
            })?;
        Ok(pem.to_string())
    }

    /// The public key of this private key. It is not secret.
    ///
    /// Compare it with [`Csr::public_key`] or with
    /// [`Certificate::public_key`](crate::certificate::Certificate::public_key) to see that a
    /// key that you saved belongs to a request or to a certificate.
    ///
    /// ```
    /// use fatoora_core::csr::SigningKey;
    ///
    /// let key = SigningKey::generate();
    /// let saved = SigningKey::from_pem(&key.to_pem()?)?;
    /// assert_eq!(saved.public_key(), key.public_key());
    /// assert_ne!(SigningKey::generate().public_key(), key.public_key());
    /// # Ok::<(), fatoora_core::csr::CsrError>(())
    /// ```
    pub fn public_key(&self) -> PublicKey {
        PublicKey::from_verifying_key(*self.inner.verifying_key())
    }

    pub(crate) fn inner(&self) -> &K256SigningKey {
        &self.inner
    }

    #[cfg(test)]
    pub(crate) fn from_k256(inner: K256SigningKey) -> Self {
        Self { inner }
    }
}

/// Wrapper for certificate signing requests.
#[derive(Debug, Clone)]
pub struct Csr {
    inner: CertReq,
}

impl Csr {
    /// Decode a PKCS#10 certificate request from DER bytes.
    ///
    /// # Errors
    /// Returns [`CsrError::Decode`] if the bytes are not a valid DER
    /// certificate request.
    pub fn from_der(der: &[u8]) -> Result<Self, CsrError> {
        let inner = CertReq::from_der(der)
            .map_err(|e| CsrError::Decode(crate::Diagnostic::new(e.to_string())))?;
        Ok(Self { inner })
    }

    /// Decode a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`), such as the
    /// one [`to_pem`](Self::to_pem) gives. Surrounding whitespace is ignored.
    ///
    /// # Errors
    /// Returns [`CsrError::Decode`] if the text is not a PEM certificate request.
    pub fn from_pem(pem: &str) -> Result<Self, CsrError> {
        let der = crate::certificate::decode_pem(pem, "CERTIFICATE REQUEST")
            .map_err(|message| CsrError::Decode(crate::Diagnostic::new(message)))?;
        Self::from_der(&der)
    }

    /// Encode the certificate request as DER bytes.
    ///
    /// # Errors
    /// Returns [`CsrError::DerEncode`] if DER encoding fails.
    pub fn to_der(&self) -> Result<Vec<u8>, CsrError> {
        let der_bytes = self.inner.to_der().map_err(|e| CsrError::DerEncode {
            context: "certificate request",
            source: crate::Diagnostic::new(e.to_string()),
        })?;
        Ok(der_bytes)
    }

    /// Encode the certificate request as PEM (`BEGIN CERTIFICATE REQUEST`) with LF line endings.
    ///
    /// # Errors
    /// Returns [`CsrError::DerEncode`] if PEM encoding fails.
    pub fn to_pem(&self) -> Result<String, CsrError> {
        let pem = self
            .inner
            .to_pem(CsrLineEnding::LF)
            .map_err(|e| CsrError::DerEncode {
                context: "certificate request (PEM)",
                source: crate::Diagnostic::new(e.to_string()),
            })?;
        Ok(pem)
    }

    /// Base64-encode the DER form of the certificate request.
    ///
    /// # Errors
    /// Returns [`CsrError::DerEncode`] if DER encoding fails.
    pub fn to_base64(&self) -> Result<String, CsrError> {
        let der_bytes = self.to_der()?;
        Ok(Base64::encode_string(&der_bytes))
    }

    /// Base64-encode the PEM text of the certificate request; this is the
    /// `csr` value expected by the ZATCA compliance CSID endpoint.
    ///
    /// # Errors
    /// Returns [`CsrError::DerEncode`] if PEM encoding fails.
    pub fn to_pem_base64(&self) -> Result<String, CsrError> {
        let pem = self.to_pem()?;
        Ok(Base64::encode_string(pem.as_bytes()))
    }

    /// The subject distinguished name in RFC 4514 string form.
    pub fn subject_string(&self) -> String {
        self.inner.info.subject.to_string()
    }

    /// DER encodings of every attribute value in the request (such as the
    /// extension request); values that fail to encode are skipped.
    pub fn extension_values_der(&self) -> Vec<Vec<u8>> {
        self.inner
            .info
            .attributes
            .iter()
            .flat_map(|attr| attr.values.iter())
            .filter_map(|value| value.to_der().ok())
            .collect()
    }

    /// The public key that the request asks a certificate for.
    ///
    /// Compare it with [`SigningKey::public_key`] before you send a request that you saved:
    /// ZATCA issues the certificate for this key, and a one-time password is used up by the
    /// request. [`from_der`](Self::from_der) and [`from_pem`](Self::from_pem) do not check
    /// the key or the signature; see [`verify`](Self::verify).
    ///
    /// # Errors
    /// Returns [`CertificateError::UnsupportedKey`](crate::certificate::CertificateError::UnsupportedKey)
    /// if the key is not secp256k1, and
    /// [`CertificateError::Invalid`](crate::certificate::CertificateError::Invalid) if it is
    /// malformed.
    pub fn public_key(&self) -> Result<PublicKey, crate::certificate::CertificateError> {
        use x509_cert::der::referenced::OwnedToRef;
        VerifyingKey::try_from(self.inner.info.public_key.owned_to_ref())
            .map(PublicKey::from_verifying_key)
            .map_err(crate::certificate::spki_error)
    }

    /// Checks that the request is signed by the private key of its
    /// [public key](Self::public_key), with ECDSA and SHA-256.
    ///
    /// A request that this library made always passes. A request that you read with
    /// [`from_der`](Self::from_der) or [`from_pem`](Self::from_pem) is not checked there, and
    /// fails here if it was changed, cut or signed with another key. It does not say that the
    /// fields are those that ZATCA wants.
    ///
    /// ```
    /// use fatoora_core::csr::{Csr, SigningKey};
    /// # fn check(saved_request: &str, saved_key: &str) -> Result<bool, fatoora_core::Error> {
    /// let request = Csr::from_pem(saved_request)?;
    /// let key = SigningKey::from_pem(saved_key)?;
    /// request.verify()?;
    /// let belong_together = request.public_key()? == key.public_key();
    /// # Ok(belong_together) }
    /// ```
    ///
    /// # Errors
    /// Returns [`CsrError::InvalidSignature`] if the signature does not verify, has another
    /// algorithm, or the public key cannot be used.
    pub fn verify(&self) -> Result<(), CsrError> {
        use k256::ecdsa::signature::Verifier;
        let invalid = |message: String| CsrError::InvalidSignature { message };
        let key = self
            .public_key()
            .map_err(|error| invalid(format!("the public key of the request: {error}")))?;
        if self.inner.algorithm.oid != ECDSA_WITH_SHA256 {
            return Err(invalid(format!(
                "the request is signed with the algorithm {}, not with ECDSA and SHA-256",
                self.inner.algorithm.oid
            )));
        }
        let signed = self.inner.info.to_der().map_err(|e| CsrError::DerEncode {
            context: "certificate request info",
            source: crate::Diagnostic::new(e.to_string()),
        })?;
        let signature = self
            .inner
            .signature
            .as_bytes()
            .and_then(|der| k256::ecdsa::Signature::from_der(der).ok())
            .ok_or_else(|| invalid("the signature of the request is malformed".to_owned()))?;
        // Another signer, such as ZATCA's SDK, can write the high form of `s`, which is as
        // valid in a request and which k256 only accepts in the low form.
        key.verifying_key()
            .verify(&signed, &signature.normalize_s())
            .map_err(|_| invalid("the request is not signed by the key that it names".to_owned()))
    }

    #[allow(dead_code)]
    pub(crate) fn inner(&self) -> &CertReq {
        &self.inner
    }
}

/// A CSR prepared for signing by an external signer.
///
/// Created by [`CsrProperties::begin_signing`]. Sign [`prehash`](Self::prehash)
/// with the private key matching the supplied public key, without hashing it
/// again, then pass the signature to [`finish_der`](Self::finish_der) or
/// [`finish_raw`](Self::finish_raw).
pub struct PendingCsrSignature {
    builder: RequestBuilder,
    key: PublicKeyOnly,
    prehash: [u8; 32],
}

impl std::fmt::Debug for PendingCsrSignature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingCsrSignature")
            .field("prehash", &self.prehash)
            .finish_non_exhaustive()
    }
}

impl PendingCsrSignature {
    /// The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
    pub fn prehash(&self) -> &[u8; 32] {
        &self.prehash
    }

    /// Complete the CSR with a DER-encoded ECDSA signature (AWS KMS, Google Cloud KMS).
    ///
    /// The signature is verified against the public key before the CSR is assembled.
    ///
    /// # Errors
    /// Returns [`CsrError::InvalidSignature`] if the signature is malformed or does not verify.
    pub fn finish_der(self, signature: &[u8]) -> Result<Csr, CsrError> {
        let signature = crate::invoice::sign::parse_der_signature(signature)
            .map_err(|message| CsrError::InvalidSignature { message })?;
        self.finish(signature)
    }

    /// Complete the CSR with a raw 64-byte `r ‖ s` ECDSA signature (PKCS#11, Azure Key Vault).
    ///
    /// # Errors
    /// Returns [`CsrError::InvalidSignature`] if the signature is malformed or does not verify.
    pub fn finish_raw(self, signature: &[u8]) -> Result<Csr, CsrError> {
        let signature = crate::invoice::sign::parse_raw_signature(signature)
            .map_err(|message| CsrError::InvalidSignature { message })?;
        self.finish(signature)
    }

    fn finish(self, signature: k256::ecdsa::Signature) -> Result<Csr, CsrError> {
        let signature = crate::invoice::sign::verify_prehash(&self.key.0, &self.prehash, signature)
            .map_err(|message| CsrError::InvalidSignature { message })?;
        let signature =
            BitString::from_bytes(signature.to_der().as_bytes()).map_err(build_error)?;
        let inner = self
            .builder
            .assemble(signature, &self.key)
            .map_err(build_error)?;
        Ok(Csr { inner })
    }
}

fn build_error(error: impl std::fmt::Display) -> CsrError {
    CsrError::CsrBuild {
        message: error.to_string(),
    }
}

// Lets the x509-cert request builder serialize CertificationRequestInfo from a
// public key alone; the signature is produced outside this library.
#[derive(Clone)]
struct PublicKeyOnly(VerifyingKey);

impl k256::ecdsa::signature::Keypair for PublicKeyOnly {
    type VerifyingKey = VerifyingKey;
    fn verifying_key(&self) -> VerifyingKey {
        self.0
    }
}

impl SignatureAlgorithmIdentifier for PublicKeyOnly {
    type Params = AnyRef<'static>;
    const SIGNATURE_ALGORITHM_IDENTIFIER: AlgorithmIdentifier<AnyRef<'static>> =
        <VerifyingKey as SignatureAlgorithmIdentifier>::SIGNATURE_ALGORITHM_IDENTIFIER;
}

/// CSR properties parsed from the SDK properties file.
///
/// # Examples
/// ```rust,no_run
/// use fatoora_core::config::Environment;
/// use fatoora_core::csr::CsrProperties;
///
/// let props: CsrProperties = "csr.common.name=example".parse()?;
/// let key = fatoora_core::csr::SigningKey::generate();
/// let csr = props.build(&key, Environment::NonProduction)?;
/// # let _ = csr;
/// use fatoora_core::csr::CsrError;
/// # Ok::<(), CsrError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CsrProperties {
    common_name: String,
    serial_number: String,
    organization_identifier: String,
    organization_unit_name: String,
    organization_name: String,
    country_name: String,
    invoice_type: String,
    location_address: String,
    industry_business_category: String,
}

/// Named inputs for [`CsrProperties::new`].
///
/// Each field corresponds to a `csr.*` key in the ZATCA SDK properties file.
///
/// # Examples
/// ```rust
/// use fatoora_core::csr::{CsrFields, CsrProperties};
///
/// let props = CsrProperties::new(CsrFields {
///     common_name: "TST-886431145-399999999900003".into(),
///     serial_number: "1-TST|2-TST|3-ed22f1d8-e6a2-1118-9b58-d9a8f11e445f".into(),
///     organization_identifier: "399999999900003".into(),
///     organization_unit_name: "Riyadh Branch".into(),
///     organization_name: "Maximum Speed Tech Supply LTD".into(),
///     country_name: "SA".into(),
///     invoice_type: "1100".into(),
///     location_address: "RRRD2929".into(),
///     industry_business_category: "Supply activities".into(),
/// })?;
/// # let _ = props;
/// # Ok::<(), fatoora_core::csr::CsrError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CsrFields {
    /// `csr.common.name`: the EGS unit name.
    pub common_name: String,
    /// `csr.serial.number`: `1-<solution>|2-<model>|3-<serial>`.
    pub serial_number: String,
    /// `csr.organization.identifier`: the 15-digit VAT registration number.
    pub organization_identifier: String,
    /// `csr.organization.unit.name`: the branch name, or the 10-digit TIN for VAT groups.
    pub organization_unit_name: String,
    /// `csr.organization.name`: the taxpayer name.
    pub organization_name: String,
    /// `csr.country.name`: an ISO 3166-1 alpha-2 country code, e.g. `SA`.
    pub country_name: String,
    /// `csr.invoice.type`: four binary flags (standard, simplified, and two reserved), e.g. `1100`.
    pub invoice_type: String,
    /// `csr.location.address`: the branch address.
    pub location_address: String,
    /// `csr.industry.business.category`: the industry or business category.
    pub industry_business_category: String,
}

const FORBIDDEN_CHARS: &[char] = &['!', '@', '#', '$', '%', '&', '*', '_', '<'];

fn invalid(field: &'static str, message: String) -> CsrError {
    CsrError::Validation { field, message }
}

fn check_text(field: &'static str, value: &str) -> Result<(), CsrError> {
    if value.trim().is_empty() {
        return Err(invalid(field, format!("{field} must be non-empty")));
    }
    if value.chars().any(|c| FORBIDDEN_CHARS.contains(&c)) {
        return Err(invalid(
            field,
            format!(
                "Invalid {field}, The {field} should only contain alphanumeric characters, whitespace, dashes, Arabic letters, and special characters except these: !@#$%&*_<"
            ),
        ));
    }
    Ok(())
}

fn check_country(field: &'static str, value: &str) -> Result<(), CsrError> {
    if value.len() != 2 || !value.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(invalid(
            field,
            format!("{field} must be a valid 2-letter ISO-3166-1 alpha-2 country code"),
        ));
    }
    Ok(())
}

fn check_invoice_type(field: &'static str, value: &str) -> Result<(), CsrError> {
    check_text(field, value)?;
    if value.len() != 4 || !value.bytes().all(|byte| matches!(byte, b'0' | b'1')) {
        return Err(invalid(
            field,
            format!("{field} must contain exactly four binary digits"),
        ));
    }
    // The first digit permits standard documents, the second simplified ones.
    if !value.starts_with('1') && !value[1..].starts_with('1') {
        return Err(invalid(
            field,
            format!("{field} permits no invoice: the first or the second digit must be 1"),
        ));
    }
    Ok(())
}

/// The VAT registration number: 15 digits that start and end with 3.
fn check_vat_number(field: &'static str, value: &str) -> Result<(), CsrError> {
    check_text(field, value)?;
    if !crate::identifier::is_vat_number(value) {
        return Err(invalid(
            field,
            format!(
                "{field} must be the 15-digit VAT registration number, which starts and ends with 3"
            ),
        ));
    }
    Ok(())
}

/// `1-<solution>|2-<model>|3-<serial>`, with something in each part.
fn check_serial_number(field: &'static str, value: &str) -> Result<(), CsrError> {
    check_text(field, value)?;
    let parts = value
        .strip_prefix("1-")
        .and_then(|rest| rest.split_once("|2-"))
        .and_then(|(solution, rest)| Some((solution, rest.split_once("|3-")?)));
    let filled = |part: &str| !part.trim().is_empty();
    match parts {
        Some((solution, (model, serial)))
            if filled(solution) && filled(model) && filled(serial) =>
        {
            Ok(())
        }
        _ => Err(invalid(
            field,
            format!(
                "{field} must have the form 1-<solution name>|2-<model or version>|3-<serial number>"
            ),
        )),
    }
}

/// A member of a VAT group, whose VAT number has 1 as its 11th digit, states its own
/// 10-digit TIN as the unit.
fn check_unit_name(field: &'static str, value: &str, vat_number: &str) -> Result<(), CsrError> {
    check_text(field, value)?;
    let in_group = vat_number.as_bytes()[10] == b'1';
    if in_group && !crate::identifier::is_tin(value) {
        return Err(invalid(
            field,
            format!(
                "{field} must be the 10-digit TIN of the group member, because the 11th digit of the VAT number is 1"
            ),
        ));
    }
    Ok(())
}

// Encode values as hex escapes before embedding them in a DN. Delimiters and
// backslashes supplied by callers must remain attribute data, including in SANs.
fn dn_value(value: &str) -> String {
    use std::fmt::Write;
    let mut escaped = String::with_capacity(value.len() * 3);
    for byte in value.bytes() {
        write!(escaped, "\\{byte:02x}").expect("writing to String");
    }
    escaped
}

impl CsrProperties {
    /// Validate named CSR inputs.
    ///
    /// Text fields must be non-empty and free of `!@#$%&*_<`, and these have a format,
    /// from section 3.3.3 of ZATCA's Detailed Technical Guideline:
    ///
    /// | Field | Rule |
    /// | --- | --- |
    /// | `country_name` | Two ASCII letters |
    /// | `invoice_type` | Four binary digits, of which the first (standard) or the second (simplified) is 1 |
    /// | `organization_identifier` | The VAT registration number: 15 digits that start and end with 3 |
    /// | `serial_number` | `1-<solution>\|2-<model>\|3-<serial>`, with something in each part |
    /// | `organization_unit_name` | The 10-digit TIN of the group member, if the 11th digit of the VAT number is 1 |
    ///
    /// ZATCA refuses a request that breaks one of them, which costs a one-time password.
    ///
    /// # Errors
    /// Returns [`CsrError::Validation`] naming the first field that fails.
    pub fn new(fields: CsrFields) -> Result<Self, CsrError> {
        let CsrFields {
            common_name,
            serial_number,
            organization_identifier,
            organization_unit_name,
            organization_name,
            country_name,
            invoice_type,
            location_address,
            industry_business_category,
        } = fields;
        check_text("common_name", &common_name)?;
        check_serial_number("serial_number", &serial_number)?;
        check_vat_number("organization_identifier", &organization_identifier)?;
        check_unit_name(
            "organization_unit_name",
            &organization_unit_name,
            &organization_identifier,
        )?;
        check_text("organization_name", &organization_name)?;
        check_country("country_name", &country_name)?;
        check_invoice_type("invoice_type", &invoice_type)?;
        check_text("location_address", &location_address)?;
        check_text("industry_business_category", &industry_business_category)?;
        Ok(Self {
            common_name,
            serial_number,
            organization_identifier,
            organization_unit_name,
            organization_name,
            country_name,
            invoice_type,
            location_address,
            industry_business_category,
        })
    }

    fn generate_subject(&self) -> Result<name::Name, CsrError> {
        name::Name::from_str(&format!(
            "CN={},O={},OU={},C={}",
            dn_value(&self.common_name),
            dn_value(&self.organization_name),
            dn_value(&self.organization_unit_name),
            dn_value(&self.country_name)
        ))
        .map_err(|e| CsrError::InvalidSubject {
            message: e.to_string(),
        })
    }

    fn generate_template_name_extension(
        &self,
        env: Environment,
    ) -> Result<TemplateNameExtension, CsrError> {
        env.to_extension()
    }

    fn generate_san_extension(&self) -> Result<SubjectAltName, CsrError> {
        let name = name::Name::from_str(&format!(
            "businessCategory={},registeredAddress={},title={},uid={},sn={}",
            dn_value(&self.industry_business_category),
            dn_value(&self.location_address),
            dn_value(&self.invoice_type),
            dn_value(&self.organization_identifier),
            dn_value(&self.serial_number)
        ))
        .map_err(|e| CsrError::InvalidSan {
            message: e.to_string(),
        })?;
        let dir_name = GeneralName::DirectoryName(name);
        Ok(SubjectAltName::from(vec![dir_name]))
    }

    /// Build a CSR signed with an in-memory key.
    ///
    /// # Errors
    /// Returns [`CsrError`] when subject or extension generation fails.
    pub fn build(&self, signer: &SigningKey, env: Environment) -> Result<Csr, CsrError> {
        use k256::ecdsa::signature::hazmat::PrehashSigner;
        let public_key = PublicKey::from_verifying_key(*signer.inner().verifying_key());
        let pending = self.begin_signing(&public_key, env)?;
        let signature = signer
            .inner()
            .sign_prehash(pending.prehash())
            .map_err(build_error)?;
        pending.finish(signature)
    }

    /// Prepare a CSR for a key held by an external signer (HSM, KMS, ...).
    ///
    /// No private key is needed. Sign the returned
    /// [`prehash`](PendingCsrSignature::prehash), `SHA-256(DER(CertificationRequestInfo))`,
    /// with the key matching `public_key`, then call `finish_der` or `finish_raw`.
    ///
    /// # Examples
    /// ```rust,no_run
    /// # fn kms_public_key() -> Vec<u8> { unimplemented!() }
    /// # fn kms_sign(prehash: &[u8; 32]) -> Vec<u8> { unimplemented!() }
    /// use fatoora_core::{certificate::PublicKey, config::Environment, csr::CsrProperties};
    ///
    /// let props = CsrProperties::from_file("csr.properties")?;
    /// let public_key = PublicKey::from_spki_der(&kms_public_key())?;
    /// let pending = props.begin_signing(&public_key, Environment::Production)?;
    /// let signature = kms_sign(pending.prehash()); // DER ECDSA over the prehash
    /// let csr = pending.finish_der(&signature)?;
    /// # let _ = csr;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns [`CsrError`] when subject or extension generation fails.
    pub fn begin_signing(
        &self,
        public_key: &PublicKey,
        env: Environment,
    ) -> Result<PendingCsrSignature, CsrError> {
        let subject = self.generate_subject()?;
        let asn1_extension = self.generate_template_name_extension(env)?;
        let san_extension = self.generate_san_extension()?;

        let mut csr_builder = RequestBuilder::new(subject).map_err(|e| CsrError::RequestBuild {
            message: e.to_string(),
        })?;
        csr_builder
            .add_extension(&asn1_extension)
            .map_err(|e| CsrError::AddExtension {
                which: "TemplateName",
                message: e.to_string(),
            })?;
        csr_builder
            .add_extension(&san_extension)
            .map_err(|e| CsrError::AddExtension {
                which: "SubjectAltName",
                message: e.to_string(),
            })?;
        let key = PublicKeyOnly(*public_key.verifying_key());
        let info = csr_builder.finalize(&key).map_err(build_error)?;
        Ok(PendingCsrSignature {
            prehash: Sha256::digest(&info).into(),
            builder: csr_builder,
            key,
        })
    }

    /// Parse a CSR properties file (the ZATCA SDK `csr-config` format).
    ///
    /// # Errors
    /// Returns [`CsrError::Io`] when the file cannot be read, and otherwise the same
    /// errors as [`str::parse`] (via [`FromStr`]), with their path set to `path`.
    pub fn from_file(path: impl AsRef<path::Path>) -> Result<Self, CsrError> {
        let path = path.as_ref();
        let pathbuf = path.to_path_buf();
        let contents = std::fs::read_to_string(path).map_err(|e| CsrError::Io {
            path: pathbuf.clone(),
            source: e,
        })?;
        contents.parse::<CsrProperties>().map_err(|mut error| {
            match &mut error {
                CsrError::PropertiesRead { path, .. } | CsrError::MissingProperty { path, .. } => {
                    *path = pathbuf
                }
                _ => {}
            }
            error
        })
    }
}

/// Parses CSR properties text (the ZATCA SDK `csr-config` format).
///
/// # Errors
/// Returns [`CsrError::PropertiesRead`] when the text is not a valid properties
/// document, [`CsrError::MissingProperty`] when a required `csr.*` key is absent,
/// and [`CsrError::Validation`] when a value fails validation. Errors report the
/// path as `<properties>`.
impl FromStr for CsrProperties {
    type Err = CsrError;

    fn from_str(properties: &str) -> Result<Self, CsrError> {
        let pathbuf = path::PathBuf::from("<properties>");
        let cursor = Cursor::new(properties.as_bytes());
        let mut dst_map = std::collections::HashMap::new();
        PropertiesIter::new_with_encoding(cursor, encoding_rs::UTF_8)
            .read_into(|key, value| {
                dst_map.insert(key, value);
            })
            .map_err(|e| CsrError::PropertiesRead {
                path: pathbuf.clone(),
                source: crate::Diagnostic::from_properties(e),
            })?;

        let req = |key: &str| -> Result<String, CsrError> {
            dst_map
                .get(key)
                .map(|s| s.to_string())
                .ok_or_else(|| CsrError::MissingProperty {
                    path: pathbuf.clone(),
                    key: key.to_string(),
                })
        };

        CsrProperties::new(CsrFields {
            common_name: req("csr.common.name")?,
            serial_number: req("csr.serial.number")?,
            organization_identifier: req("csr.organization.identifier")?,
            organization_unit_name: req("csr.organization.unit.name")?,
            organization_name: req("csr.organization.name")?,
            country_name: req("csr.country.name")?,
            invoice_type: req("csr.invoice.type")?,
            location_address: req("csr.location.address")?,
            industry_business_category: req("csr.industry.business.category")?,
        })
    }
}

#[cfg(test)]
mod external_signing_tests {
    #[test]
    fn unexpected_build_failures_classify_as_crypto() {
        assert_eq!(super::build_error("boom").kind(), crate::ErrorKind::Crypto);
    }
}
