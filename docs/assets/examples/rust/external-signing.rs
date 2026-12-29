use fatoora_core::certificate::{Certificate, PublicKey};
use fatoora_core::config::Environment;
use fatoora_core::csr::CsrProperties;
use fatoora_core::invoice::xml;

/// Replace with your HSM or KMS call. It must sign the 32 bytes as given,
/// without hashing them again, and return a DER ECDSA signature.
///
/// This stand-in signs with the demonstration key file.
fn external_sign(
    prehash: &[u8; 32],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    use k256::ecdsa::signature::hazmat::PrehashSigner;
    use k256::pkcs8::DecodePrivateKey;
    let key = k256::ecdsa::SigningKey::from_pkcs8_pem(
        &std::fs::read_to_string("private-key.pem")?,
    )?;
    let signature: k256::ecdsa::Signature = key.sign_prehash(prehash)?;
    Ok(signature.to_der().as_bytes().to_vec())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Onboarding: build a CSR from the external key's public key.
    let public_key = PublicKey::from_spki_pem(&std::fs::read_to_string(
        "public-key.pem",
    )?)?;
    let properties = CsrProperties::from_file("csr.properties")?;
    let pending =
        properties.begin_signing(&public_key, Environment::NonProduction)?;
    let signature = external_sign(pending.prehash())?;
    std::fs::write("csr.pem", pending.finish_der(&signature)?.to_pem()?)?;
    println!("Saved csr.pem");

    // Signing: the certificate ZATCA issued for that key.
    let certificate =
        Certificate::from_pem(&std::fs::read_to_string("certificate.pem")?)?;
    let unsigned = std::fs::read_to_string("invoice.xml")?;
    let pending = xml::begin_signing(&unsigned, &certificate)?;
    let signature = external_sign(pending.prehash())?;
    std::fs::write("signed.xml", pending.finish_der(&signature)?)?;
    println!("Saved signed.xml");
    Ok(())
}
