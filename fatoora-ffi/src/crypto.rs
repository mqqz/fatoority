//! Owned configuration, CSR, key, and signing bindings.

#[diplomat::bridge]
#[diplomat::abi_rename = "fatoora_{0}"]
#[diplomat::attr(cpp, namespace = "fatoora")]
pub mod ffi {
    use super::utc;
    use crate::common::ffi::{BindingError, Environment};
    use crate::common::{
        boundary, core_error, environment_to_ffi, local_error, text, timestamp, write,
        write_optional,
    };
    use crate::invoice::ffi::{FinalizedInvoice, SignedInvoice};
    use diplomat_runtime::{DiplomatStr, DiplomatWrite};

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    #[diplomat::attr(
        nanobind,
        custom_extra_code(file = "bytes_bindings.cpp", location = "init_block")
    )]
    pub struct Bytes(pub(crate) Vec<u8>);

    impl Bytes {
        /// The view is valid while this immutable owner remains alive.
        #[allow(clippy::needless_lifetimes)] // Diplomat requires an explicit return lifetime.
        #[diplomat::attr(dotnet, disable)]
        pub fn as_slice<'a>(&'a self) -> &'a [u8] {
            &self.0
        }

        /// Copy of the bytes, independent of this owner.
        // .NET only: `Bytes` is manually disposable there and Diplomat rejects
        // views that borrow from such owners. The facade returns a `byte[]`.
        #[diplomat::attr(not(dotnet), disable)]
        #[diplomat::attr(dotnet, rename = "ToArray")]
        pub fn to_owned_slice(&self) -> Box<[u8]> {
            self.0.clone().into_boxed_slice()
        }
    }

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct BytesList(pub(crate) Vec<Vec<u8>>);

    impl BytesList {
        pub fn len(&self) -> usize {
            self.0.len()
        }
        pub fn is_empty(&self) -> bool {
            self.0.is_empty()
        }
        pub fn get(&self, index: usize) -> Result<Box<Bytes>, Box<BindingError>> {
            boundary(|| {
                self.0
                    .get(index)
                    .cloned()
                    .map(|v| Box::new(Bytes(v)))
                    .ok_or_else(|| local_error(1, "byte list index out of bounds"))
            })
        }
    }

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct Config(pub(crate) fatoora_core::config::Config);

    impl Config {
        pub fn new(env: Environment) -> Result<Box<Config>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(fatoora_core::config::Config::new(
                    env.into(),
                ))))
            })
        }
        pub fn env(&self) -> Result<Environment, Box<BindingError>> {
            boundary(|| environment_to_ffi(self.0.env()))
        }
    }

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct SigningKey(pub(crate) fatoora_core::csr::SigningKey);

    impl SigningKey {
        pub fn generate() -> Result<Box<SigningKey>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Self(fatoora_core::csr::SigningKey::generate()))))
        }
        pub fn from_pem(pem: &DiplomatStr) -> Result<Box<SigningKey>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    fatoora_core::csr::SigningKey::from_pem(text(pem)?).map_err(core_error)?,
                )))
            })
        }
        pub fn from_der(der: &[u8]) -> Result<Box<SigningKey>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    fatoora_core::csr::SigningKey::from_der(der).map_err(core_error)?,
                )))
            })
        }
        pub fn to_pem(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(&self.0.to_pem().map_err(core_error)?, out))
        }
        pub fn to_der(&self) -> Result<Box<Bytes>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Bytes(self.0.to_der().map_err(core_error)?))))
        }
        /// The public key of this private key. It is not secret. Compare it with the public
        /// key of a certificate request or of a certificate to see that they belong to this
        /// key: two keys are the same when their DER bytes are.
        pub fn public_key(&self) -> Result<Box<PublicKey>, Box<BindingError>> {
            boundary(|| Ok(Box::new(PublicKey(self.0.public_key()))))
        }
    }

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct CsrProperties(pub(crate) fatoora_core::csr::CsrProperties);

    impl CsrProperties {
        #[allow(clippy::too_many_arguments)]
        pub fn new(
            common_name: &DiplomatStr,
            serial_number: &DiplomatStr,
            organization_identifier: &DiplomatStr,
            organization_unit_name: &DiplomatStr,
            organization_name: &DiplomatStr,
            country_name: &DiplomatStr,
            invoice_type: &DiplomatStr,
            location_address: &DiplomatStr,
            industry_business_category: &DiplomatStr,
        ) -> Result<Box<CsrProperties>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    fatoora_core::csr::CsrProperties::new(fatoora_core::csr::CsrFields {
                        common_name: text(common_name)?.to_owned(),
                        serial_number: text(serial_number)?.to_owned(),
                        organization_identifier: text(organization_identifier)?.to_owned(),
                        organization_unit_name: text(organization_unit_name)?.to_owned(),
                        organization_name: text(organization_name)?.to_owned(),
                        country_name: text(country_name)?.to_owned(),
                        invoice_type: text(invoice_type)?.to_owned(),
                        location_address: text(location_address)?.to_owned(),
                        industry_business_category: text(industry_business_category)?.to_owned(),
                    })
                    .map_err(core_error)?,
                )))
            })
        }
        /// Parse `csr.*` properties text, mirroring core `CsrProperties::from_str`.
        #[allow(clippy::should_implement_trait)] // Diplomat exports inherent methods only.
        pub fn from_str(properties: &DiplomatStr) -> Result<Box<CsrProperties>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    text(properties)?
                        .parse::<fatoora_core::csr::CsrProperties>()
                        .map_err(core_error)?,
                )))
            })
        }
        /// Load a `csr.*` properties file, mirroring core `CsrProperties::from_file`.
        #[diplomat::attr(js, disable)]
        pub fn from_file(path: &DiplomatStr) -> Result<Box<CsrProperties>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    fatoora_core::csr::CsrProperties::from_file(text(path)?).map_err(core_error)?,
                )))
            })
        }
        pub fn build(
            &self,
            key: &SigningKey,
            env: Environment,
        ) -> Result<Box<Csr>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Csr(self
                    .0
                    .build(&key.0, env.into())
                    .map_err(core_error)?)))
            })
        }
        /// Prepare a CSR for a key held by an external signer (HSM, KMS, ...).
        pub fn begin_signing(
            &self,
            public_key: &PublicKey,
            env: Environment,
        ) -> Result<Box<PendingCsrSignature>, Box<BindingError>> {
            boundary(|| {
                let pending = self.0.begin_signing(&public_key.0, env.into());
                Ok(Box::new(PendingCsrSignature(
                    pending.map_err(core_error)?.into(),
                )))
            })
        }
    }

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct Csr(pub(crate) fatoora_core::csr::Csr);

    impl Csr {
        pub fn from_der(der: &[u8]) -> Result<Box<Csr>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    fatoora_core::csr::Csr::from_der(der).map_err(core_error)?,
                )))
            })
        }
        /// Read a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`).
        pub fn from_pem(pem: &DiplomatStr) -> Result<Box<Csr>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    fatoora_core::csr::Csr::from_pem(text(pem)?).map_err(core_error)?,
                )))
            })
        }
        pub fn to_der(&self) -> Result<Box<Bytes>, Box<BindingError>> {
            boundary(|| Ok(Box::new(Bytes(self.0.to_der().map_err(core_error)?))))
        }
        pub fn to_pem(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(&self.0.to_pem().map_err(core_error)?, out))
        }
        pub fn to_base64(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(&self.0.to_base64().map_err(core_error)?, out))
        }
        pub fn to_pem_base64(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(&self.0.to_pem_base64().map_err(core_error)?, out))
        }
        pub fn subject_string(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.subject_string(), out))
        }
        pub fn extension_values_der(&self) -> Result<Box<BytesList>, Box<BindingError>> {
            boundary(|| Ok(Box::new(BytesList(self.0.extension_values_der()))))
        }
        /// The public key that the request asks a certificate for. Compare it with the public
        /// key of your signing key before you send a request that you saved: a one-time
        /// password is used up by the request. An error if it is not a secp256k1 key.
        pub fn public_key(&self) -> Result<Box<PublicKey>, Box<BindingError>> {
            boundary(|| {
                let key = self.0.public_key().map_err(core_error)?;
                Ok(Box::new(PublicKey(key)))
            })
        }
        /// Checks that the request is signed by the private key of its public key. Reading a
        /// request from DER or PEM does not check this. An error if the request was changed,
        /// cut or signed with another key. It does not check the fields.
        pub fn verify(&self) -> Result<(), Box<BindingError>> {
            boundary(|| self.0.verify().map_err(core_error))
        }
    }

    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct InvoiceSigner(pub(crate) fatoora_core::invoice::sign::InvoiceSigner);

    impl InvoiceSigner {
        pub fn from_pem(
            cert_pem: &DiplomatStr,
            key_pem: &DiplomatStr,
        ) -> Result<Box<InvoiceSigner>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    fatoora_core::invoice::sign::InvoiceSigner::from_pem(
                        text(cert_pem)?,
                        text(key_pem)?,
                    )
                    .map_err(core_error)?,
                )))
            })
        }
        pub fn from_der(
            cert_der: &[u8],
            key_der: &[u8],
        ) -> Result<Box<InvoiceSigner>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Self(
                    fatoora_core::invoice::sign::InvoiceSigner::from_der(cert_der, key_der)
                        .map_err(core_error)?,
                )))
            })
        }
        /// Combine a certificate with its private key; rejects a key that does not match.
        pub fn new(
            certificate: &Certificate,
            key: &SigningKey,
        ) -> Result<Box<InvoiceSigner>, Box<BindingError>> {
            boundary(|| {
                let signer = fatoora_core::invoice::sign::InvoiceSigner::new(
                    certificate.0.clone(),
                    key.0.clone(),
                );
                Ok(Box::new(Self(signer.map_err(core_error)?)))
            })
        }
        /// The signing certificate.
        pub fn certificate(&self) -> Box<Certificate> {
            Box::new(Certificate(self.0.certificate().clone()))
        }
        #[diplomat::attr(js, disable)]
        pub fn sign(
            &self,
            invoice: &mut FinalizedInvoice,
        ) -> Result<Box<SignedInvoice>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(SignedInvoice(Some(
                    invoice
                        .0
                        .take()
                        .ok_or_else(|| local_error(1, "invoice has been consumed"))?
                        .sign(&self.0)
                        .map_err(core_error)?,
                ))))
            })
        }
        /// `sign` at a time that you give (RFC 3339) instead of the time of the system
        /// clock. The certificate must be valid at that time, and it is the signing time in
        /// the invoice. For an application that decides with another clock, such as its
        /// database, and for tests. JavaScript's `sign` passes the time of the host,
        /// because WASM has no clock.
        pub fn sign_at(
            &self,
            invoice: &mut FinalizedInvoice,
            signing_time: &DiplomatStr,
        ) -> Result<Box<SignedInvoice>, Box<BindingError>> {
            boundary(|| {
                let at = timestamp(signing_time, "signing_time")?;
                Ok(Box::new(SignedInvoice(Some(
                    invoice
                        .0
                        .take()
                        .ok_or_else(|| local_error(1, "invoice has been consumed"))?
                        .sign_at(&self.0, at)
                        .map_err(core_error)?,
                ))))
            })
        }
        #[diplomat::attr(js, disable)]
        pub fn sign_xml(
            &self,
            xml: &DiplomatStr,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| write(&self.0.sign_xml(text(xml)?).map_err(core_error)?, out))
        }
        /// `sign_xml` at a time that you give (RFC 3339) instead of the time of the system
        /// clock. The certificate must be valid at that time, and it is the signing time in
        /// the invoice. For an application that decides with another clock, such as its
        /// database, and for tests. JavaScript's `sign_xml` passes the time of the host,
        /// because WASM has no clock.
        pub fn sign_xml_at(
            &self,
            xml: &DiplomatStr,
            signing_time: &DiplomatStr,
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                let at = timestamp(signing_time, "signing_time")?;
                write(
                    &self.0.sign_xml_at(text(xml)?, at).map_err(core_error)?,
                    out,
                )
            })
        }
    }

    /// One X.509 certificate, such as a ZATCA CSID.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct Certificate(pub(crate) fatoora_core::certificate::Certificate);

    impl Certificate {
        pub fn from_pem(pem: &DiplomatStr) -> Result<Box<Certificate>, Box<BindingError>> {
            boundary(|| {
                let certificate = fatoora_core::certificate::Certificate::from_pem(text(pem)?);
                Ok(Box::new(Self(certificate.map_err(core_error)?)))
            })
        }
        pub fn from_der(der: &[u8]) -> Result<Box<Certificate>, Box<BindingError>> {
            boundary(|| {
                let certificate = fatoora_core::certificate::Certificate::from_der(der);
                Ok(Box::new(Self(certificate.map_err(core_error)?)))
            })
        }
        /// Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in
        /// Base64 twice. Any other form is an error. With credentials, use their `certificate`.
        pub fn from_binary_security_token(
            token: &DiplomatStr,
        ) -> Result<Box<Certificate>, Box<BindingError>> {
            boundary(|| {
                let certificate =
                    fatoora_core::certificate::Certificate::from_binary_security_token(text(
                        token,
                    )?);
                Ok(Box::new(Self(certificate.map_err(core_error)?)))
            })
        }
        pub fn to_der(&self) -> Box<Bytes> {
            Box::new(Bytes(self.0.to_der()))
        }
        pub fn to_pem(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.to_pem(), out))
        }
        /// Subject distinguished name (RFC 4514).
        pub fn subject(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.subject(), out))
        }
        /// Issuer distinguished name (RFC 4514).
        pub fn issuer(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.issuer(), out))
        }
        /// Serial number in decimal.
        pub fn serial_number(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.serial_number(), out))
        }
        /// Start of the validity period, RFC 3339 in UTC.
        pub fn not_before(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(utc(self.0.not_before()), out))
        }
        /// End of the validity period (inclusive), RFC 3339 in UTC.
        pub fn not_after(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(utc(self.0.not_after()), out))
        }
        /// VAT registration number from the SAN directory name `UID`, if present.
        pub fn vat_number(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.vat_number().map(|vat| vat.as_str()), out)
        }
        /// Invoice-type flags from the SAN directory name `title`, such as `1100`, if present.
        pub fn invoice_types(&self, out: &mut DiplomatWrite) -> Option<()> {
            write_optional(self.0.invoice_types(), out)
        }
        pub fn permits_standard_invoices(&self) -> bool {
            self.0.permits_standard_invoices()
        }
        pub fn permits_simplified_invoices(&self) -> bool {
            self.0.permits_simplified_invoices()
        }
        /// The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two
        /// certificates have the same key when these bytes are the same. `public_key` only
        /// reads a secp256k1 key; the certificate on a cleared invoice can have another kind.
        pub fn public_key_spki_der(&self) -> Box<Bytes> {
            Box::new(Bytes(self.0.public_key_spki_der()))
        }
        /// The public key. An error if it is not a secp256k1 key.
        pub fn public_key(&self) -> Result<Box<PublicKey>, Box<BindingError>> {
            boundary(|| {
                let key = self.0.public_key().map_err(core_error)?;
                Ok(Box::new(PublicKey(key)))
            })
        }
    }

    /// A secp256k1 public key, from a certificate or for building a CSR for an external key.
    #[diplomat::opaque]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct PublicKey(pub(crate) fatoora_core::certificate::PublicKey);

    impl PublicKey {
        /// DER `SubjectPublicKeyInfo`, as returned by AWS KMS.
        pub fn from_spki_der(der: &[u8]) -> Result<Box<PublicKey>, Box<BindingError>> {
            boundary(|| {
                let key = fatoora_core::certificate::PublicKey::from_spki_der(der);
                Ok(Box::new(Self(key.map_err(core_error)?)))
            })
        }
        /// PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).
        pub fn from_spki_pem(pem: &DiplomatStr) -> Result<Box<PublicKey>, Box<BindingError>> {
            boundary(|| {
                let key = fatoora_core::certificate::PublicKey::from_spki_pem(text(pem)?);
                Ok(Box::new(Self(key.map_err(core_error)?)))
            })
        }
        /// SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).
        pub fn from_sec1(point: &[u8]) -> Result<Box<PublicKey>, Box<BindingError>> {
            boundary(|| {
                let key = fatoora_core::certificate::PublicKey::from_sec1(point);
                Ok(Box::new(Self(key.map_err(core_error)?)))
            })
        }
        /// DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.
        pub fn to_spki_der(&self) -> Box<Bytes> {
            Box::new(Bytes(self.0.to_spki_der()))
        }
        /// PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).
        pub fn to_spki_pem(&self, out: &mut DiplomatWrite) -> Result<(), Box<BindingError>> {
            boundary(|| write(self.0.to_spki_pem(), out))
        }
        /// Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).
        pub fn to_sec1(&self) -> Box<Bytes> {
            Box::new(Bytes(self.0.to_sec1()))
        }
    }

    /// An invoice prepared for an external signer. Sign `prehash` as-is, then finish.
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct PendingInvoiceSignature(
        pub(crate) crate::common::Pending<fatoora_core::invoice::sign::PendingInvoiceSignature>,
    );

    impl PendingInvoiceSignature {
        /// The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
        #[allow(clippy::needless_lifetimes)] // Diplomat requires an explicit return lifetime.
        #[diplomat::attr(any(dotnet, nanobind), disable)]
        pub fn prehash<'a>(&'a self) -> &'a [u8] {
            &self.0.prehash
        }
        #[diplomat::attr(not(dotnet), disable)]
        #[diplomat::attr(dotnet, rename = "Prehash")]
        pub fn prehash_copy(&self) -> Box<[u8]> {
            Box::new(self.0.prehash)
        }
        #[diplomat::attr(not(nanobind), disable)]
        pub fn prehash_bytes(&self) -> Box<Bytes> {
            Box::new(Bytes(self.0.prehash.to_vec()))
        }
        /// Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.
        pub fn finish_der(
            &mut self,
            signature: &[u8],
        ) -> Result<Box<SignedInvoice>, Box<BindingError>> {
            boundary(|| {
                let signed = self.0.take()?.finish_der(signature);
                Ok(Box::new(SignedInvoice(Some(signed.map_err(core_error)?))))
            })
        }
        /// Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
        pub fn finish_raw(
            &mut self,
            signature: &[u8],
        ) -> Result<Box<SignedInvoice>, Box<BindingError>> {
            boundary(|| {
                let signed = self.0.take()?.finish_raw(signature);
                Ok(Box::new(SignedInvoice(Some(signed.map_err(core_error)?))))
            })
        }
    }

    /// Invoice XML prepared for an external signer. Sign `prehash` as-is, then finish.
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct PendingXmlSignature(
        pub(crate) crate::common::Pending<fatoora_core::invoice::sign::PendingXmlSignature>,
    );

    impl PendingXmlSignature {
        /// The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
        #[allow(clippy::needless_lifetimes)] // Diplomat requires an explicit return lifetime.
        #[diplomat::attr(any(dotnet, nanobind), disable)]
        pub fn prehash<'a>(&'a self) -> &'a [u8] {
            &self.0.prehash
        }
        #[diplomat::attr(not(dotnet), disable)]
        #[diplomat::attr(dotnet, rename = "Prehash")]
        pub fn prehash_copy(&self) -> Box<[u8]> {
            Box::new(self.0.prehash)
        }
        #[diplomat::attr(not(nanobind), disable)]
        pub fn prehash_bytes(&self) -> Box<Bytes> {
            Box::new(Bytes(self.0.prehash.to_vec()))
        }
        /// Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.
        pub fn finish_der(
            &mut self,
            signature: &[u8],
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                write(
                    self.0.take()?.finish_der(signature).map_err(core_error)?,
                    out,
                )
            })
        }
        /// Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.
        pub fn finish_raw(
            &mut self,
            signature: &[u8],
            out: &mut DiplomatWrite,
        ) -> Result<(), Box<BindingError>> {
            boundary(|| {
                write(
                    self.0.take()?.finish_raw(signature).map_err(core_error)?,
                    out,
                )
            })
        }
    }

    /// A CSR prepared for an external signer. Sign `prehash` as-is, then finish.
    #[diplomat::opaque_mut]
    #[diplomat::attr(dotnet, manually_disposable)]
    pub struct PendingCsrSignature(
        pub(crate) crate::common::Pending<fatoora_core::csr::PendingCsrSignature>,
    );

    impl PendingCsrSignature {
        /// The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.
        #[allow(clippy::needless_lifetimes)] // Diplomat requires an explicit return lifetime.
        #[diplomat::attr(any(dotnet, nanobind), disable)]
        pub fn prehash<'a>(&'a self) -> &'a [u8] {
            &self.0.prehash
        }
        #[diplomat::attr(not(dotnet), disable)]
        #[diplomat::attr(dotnet, rename = "Prehash")]
        pub fn prehash_copy(&self) -> Box<[u8]> {
            Box::new(self.0.prehash)
        }
        #[diplomat::attr(not(nanobind), disable)]
        pub fn prehash_bytes(&self) -> Box<Bytes> {
            Box::new(Bytes(self.0.prehash.to_vec()))
        }
        /// Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.
        pub fn finish_der(&mut self, signature: &[u8]) -> Result<Box<Csr>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Csr(self
                    .0
                    .take()?
                    .finish_der(signature)
                    .map_err(core_error)?)))
            })
        }
        /// Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
        pub fn finish_raw(&mut self, signature: &[u8]) -> Result<Box<Csr>, Box<BindingError>> {
            boundary(|| {
                Ok(Box::new(Csr(self
                    .0
                    .take()?
                    .finish_raw(signature)
                    .map_err(core_error)?)))
            })
        }
    }
}

/// The bindings have the validity period of a certificate with the offset `+00:00`.
fn utc(time: fatoora_core::Timestamp) -> String {
    time.to_utc_string().replace('Z', "+00:00")
}

#[cfg(test)]
mod tests {
    use super::ffi::{BytesList, Config, Csr, CsrProperties, InvoiceSigner, SigningKey};
    use crate::common::ffi::Environment;

    #[test]
    fn configuration_round_trips_environment() {
        for env in [
            Environment::NonProduction,
            Environment::Simulation,
            Environment::Production,
        ] {
            let config = Config::new(env).unwrap_or_else(|_| panic!("operation should succeed"));
            assert_eq!(config.env().ok(), Some(env));
        }
    }

    #[test]
    fn signing_key_der_roundtrip_preserves_private_key() {
        let key = SigningKey::generate().unwrap_or_else(|_| panic!("operation should succeed"));
        let der = key
            .to_der()
            .unwrap_or_else(|_| panic!("operation should succeed"));
        let parsed = SigningKey::from_der(der.as_slice())
            .unwrap_or_else(|_| panic!("operation should succeed"));
        assert_eq!(
            parsed
                .to_der()
                .unwrap_or_else(|_| panic!("operation should succeed"))
                .as_slice(),
            der.as_slice()
        );
    }

    #[test]
    fn invalid_keys_and_certificates_return_errors() {
        assert!(SigningKey::from_der(&[]).is_err());
        assert!(SigningKey::from_pem(b"invalid pem").is_err());
        assert!(SigningKey::from_pem(b"invalid\0pem").is_err());
        assert!(SigningKey::from_pem(&[0xff]).is_err());
        assert!(Csr::from_der(&[]).is_err());
        assert!(InvoiceSigner::from_der(&[], &[]).is_err());
        assert!(InvoiceSigner::from_pem(b"invalid", b"invalid").is_err());
        assert!(CsrProperties::from_str(b"bad=1").is_err());
        assert!(CsrProperties::from_file(b"bad\0path").is_err());
    }

    /// Issue 164. The time is given, so two signings are the same byte for byte.
    #[test]
    fn signing_at_a_time_uses_that_time() {
        use crate::common::test_support::written;
        use crate::invoice::ffi::FinalizedInvoice;
        let root = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../fatoora-core/tests/fixtures/sdk-parity"
        );
        let cert = std::fs::read(format!("{root}/credentials/certificate.der")).unwrap();
        let key = std::fs::read(format!("{root}/credentials/private-key.der")).unwrap();
        let xml =
            std::fs::read_to_string(format!("{root}/cases/simplified-invoice/input.xml")).unwrap();
        let signer = InvoiceSigner::from_der(&cert, &key).unwrap_or_else(|_| panic!("signer"));
        let at = b"2026-12-23T12:00:00+03:00";
        let sign = |time: &[u8]| {
            let mut failure = None;
            let signed = written(|out| {
                failure = signer.sign_xml_at(xml.as_bytes(), time, out).err();
            });
            (signed, failure.map(|error| error.code()))
        };

        let (signed, failure) = sign(at);
        assert_eq!(failure, None);
        assert!(signed.contains("2026-12-23T09:00:00"));
        assert_eq!(sign(at).0, signed);
        // The same instant with another offset: the signing time is written in UTC.
        assert_eq!(sign(b"2026-12-23T09:00:00Z").0, signed);
        assert_ne!(sign(b"2026-12-23T12:00:01+03:00").0, signed);
        assert_eq!(sign(b"yesterday"), (String::new(), Some(1)));
        // The certificate is not valid then: nothing is signed.
        let (early, failure) = sign(b"1999-01-01T00:00:00Z");
        assert!(early.is_empty() && failure.is_some());

        let mut invoice =
            FinalizedInvoice::from_xml(xml.as_bytes()).unwrap_or_else(|_| panic!("invoice"));
        assert!(signer.sign_at(&mut invoice, b"not a time").is_err());
        let signed = signer.sign_at(&mut invoice, at).ok();
        assert!(signed.is_some_and(|signed| signed.0.is_some()));
        assert!(
            signer.sign_at(&mut invoice, at).is_err(),
            "invoice consumed"
        );
    }

    #[test]
    fn byte_list_returns_independent_owned_values_and_checks_bounds() {
        let list = BytesList(vec![vec![0, 255, 1], vec![]]);
        assert_eq!(list.len(), 2);
        assert!(!list.is_empty());
        let bytes = list
            .get(0)
            .unwrap_or_else(|_| panic!("operation should succeed"));
        assert!(
            list.get(1)
                .unwrap_or_else(|_| panic!("operation should succeed"))
                .as_slice()
                .is_empty()
        );
        assert!(list.get(2).is_err());
        assert!(list.get(usize::MAX).is_err());
        drop(list);
        assert_eq!(bytes.as_slice(), &[0, 255, 1]);
    }
}
