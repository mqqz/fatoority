//! Onboards and signs with a secp256k1 key that never leaves a PKCS#11 token.
//!
//! Run against SoftHSM2 with an initialized token:
//!
//! ```sh
//! softhsm2-util --init-token --free --label fatoority --so-pin 0000 --pin 1234
//! FATOORA_PKCS11_MODULE=/usr/lib/softhsm/libsofthsm2.so FATOORA_PKCS11_PIN=1234 cargo run --locked
//! ```
use cryptoki::context::{CInitializeArgs, CInitializeFlags, Pkcs11};
use cryptoki::mechanism::Mechanism;
use cryptoki::object::{Attribute, AttributeType, ObjectHandle};
use cryptoki::session::{Session, UserType};
use cryptoki::types::AuthPin;
use fatoora_core::certificate::{Certificate, PublicKey};
use fatoora_core::config::Environment;
use fatoora_core::csr::CsrProperties;
use fatoora_core::invoice::xml;
use std::str::FromStr;
use x509_cert::der::{Decode, Encode};

/// DER OID of secp256k1, the `CKA_EC_PARAMS` value.
const SECP256K1: &[u8] = &[0x06, 0x05, 0x2b, 0x81, 0x04, 0x00, 0x0a];

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let module = std::env::var("FATOORA_PKCS11_MODULE")?;
    let pin = AuthPin::new(std::env::var("FATOORA_PKCS11_PIN")?.into());
    let pkcs11 = Pkcs11::new(module)?;
    pkcs11.initialize(CInitializeArgs::new(CInitializeFlags::OS_LOCKING_OK))?;
    let slot = *pkcs11
        .get_slots_with_token()?
        .first()
        .ok_or("no PKCS#11 token")?;
    let session = pkcs11.open_rw_session(slot)?;
    session.login(UserType::User, Some(&pin))?;

    let (public_handle, private_handle) = session.generate_key_pair(
        &Mechanism::EccKeyPairGen,
        &[
            Attribute::EcParams(SECP256K1.to_vec()),
            Attribute::Verify(true),
            Attribute::Token(false),
        ],
        &[
            Attribute::Sign(true),
            Attribute::Private(true),
            Attribute::Token(false),
        ],
    )?;
    let public_key = public_key(&session, public_handle)?;
    // CKM_ECDSA signs the data as the digest: exactly the prehash contract.
    let sign = |prehash: &[u8; 32]| session.sign(&Mechanism::Ecdsa, private_handle, prehash);

    // Onboarding: a CSR whose proof of possession comes from the token.
    let properties = CsrProperties::from_str(&std::fs::read_to_string(fixture(
        "csr-configs/csr-config-example-EN.properties",
    ))?)?;
    let pending = properties.begin_signing(&public_key.0, Environment::Production)?;
    let signature = sign(pending.prehash())?;
    let csr = pending.finish_raw(&signature)?;
    let request = x509_cert::request::CertReq::from_der(&csr.to_der()?)?;
    let csr_signature = k256::ecdsa::Signature::from_der(request.signature.raw_bytes())?;
    use k256::ecdsa::signature::Verifier;
    public_key
        .1
        .verify(&request.info.to_der()?, &csr_signature)?;
    println!("CSR signed by the token: {} bytes", csr.to_der()?.len());

    // Signing: a certificate for the token's key (issued here by a test key in
    // place of ZATCA's CA), then an invoice signed by the token.
    let certificate = issue_certificate(&public_key.1)?;
    let unsigned =
        std::fs::read_to_string(fixture("sdk-parity/cases/simplified-invoice/input.xml"))?;
    let pending = xml::begin_signing(&unsigned, &certificate)?;
    let signature = sign(pending.prehash())?;
    let signed = pending.finish_raw(&signature)?;
    let parsed = fatoora_core::invoice::xml::parse::parse_signed_invoice_xml(&signed)?;
    assert!(!parsed.signed_properties().public_key().is_empty());
    println!(
        "Invoice signed by the token: {}",
        parsed.signed_properties().invoice_hash().as_str()
    );
    Ok(())
}

fn fixture(path: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fatoora-core/tests/fixtures")
        .join(path)
}

/// `CKA_EC_POINT` is a DER OCTET STRING wrapping the SEC1 point.
fn public_key(
    session: &Session,
    handle: ObjectHandle,
) -> Result<(PublicKey, k256::ecdsa::VerifyingKey)> {
    let attributes = session.get_attributes(handle, &[AttributeType::EcPoint])?;
    let Some(Attribute::EcPoint(point)) = attributes.into_iter().next() else {
        return Err("token returned no EC point".into());
    };
    let point = x509_cert::der::asn1::OctetString::from_der(&point)?;
    let verifying = k256::ecdsa::VerifyingKey::from_sec1_bytes(point.as_bytes())?;
    Ok((PublicKey::from_sec1(point.as_bytes())?, verifying))
}

fn issue_certificate(subject_key: &k256::ecdsa::VerifyingKey) -> Result<Certificate> {
    use x509_cert::builder::{Builder, CertificateBuilder, profile};
    let ca = k256::ecdsa::SigningKey::from_slice(&[0x5a; 32])?;
    let name = x509_cert::name::Name::from_str("CN=Interop EGS,O=Fatoority,C=SA")?;
    let builder = CertificateBuilder::new(
        profile::cabf::Root::new(false, name)?,
        x509_cert::serial_number::SerialNumber::from(1u32),
        x509_cert::time::Validity::from_now(std::time::Duration::from_secs(3600))?,
        x509_cert::spki::SubjectPublicKeyInfo::from_key(subject_key)?,
    )?;
    let certificate = builder.build::<_, k256::ecdsa::DerSignature>(&ca)?;
    Ok(Certificate::from_der(&certificate.to_der()?)?)
}
