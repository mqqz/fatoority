# Sign with an HSM or KMS

Source: https://docs.fatoority.com/rust/guides/external-signing/

Your private key can stay inside an HSM or a cloud KMS, where fatoority never sees it.
Your application passes 32 bytes to the key service, and the signature back:

```mermaid
%%{init: {"sequence": {"mirrorActors": false, "actorMargin": 24, "width": 120}, "themeVariables": {"signalColor": "#8a827d", "actorLineColor": "#8a827d"}}}%%
sequenceDiagram
    participant F as fatoority
    participant A as Your app
    participant K as HSM or KMS
    A->>F: 1. Begin: invoice, certificate
    F-->>A: 32 bytes, the prehash
    A->>K: 2. Sign the prehash
    K-->>A: Signature
    A->>F: 3. Finish: signature
    F-->>A: Signed invoice
```

Before it gives you the invoice, fatoority checks that the signature fits the certificate.

You do this for the CSR once, with the public key instead of a certificate, and then for every
invoice. The certificate comes from [your credentials](https://docs.fatoority.com/rust/guides/api/#use-the-certificate).

You need [a project with the package installed](https://docs.fatoority.com/rust/#set-up-a-project) and
these practice files:

```sh
curl -O https://docs.fatoority.com/assets/examples/csr.properties
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/public-key.pem
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

`private-key.pem` only plays the part of the HSM here.

## Sign

The stand-in signer needs one more crate:

```sh
cargo add k256 --features ecdsa,pkcs8
```

Save this as `src/main.rs` ([download](https://docs.fatoority.com/assets/examples/rust/external-signing.rs))
and replace `external_sign` with the call to your HSM or KMS:

```rust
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

```

```sh
cargo run
```

## The prehash

**Sign the 32 bytes as they are. Do not hash them again.** Most KMS services call
this signing a *digest*.

If the signature does not match, the finish step fails, and ZATCA never sees a badly
signed invoice. To try again, start from the begin step.

## Settings for your provider

The key must use the curve **secp256k1**. Each provider returns the signature in one
of two formats, so tell fatoority which one you have.

| Provider | Settings | Signature format |
| --- | --- | --- |
| AWS KMS | Key `ECC_SECG_P256K1`, `MessageType=DIGEST`, `ECDSA_SHA_256` | DER |
| Google Cloud KMS | `EC_SIGN_SECP256K1_SHA256`, send it as the SHA-256 digest | DER |
| Azure Key Vault | `ES256K`, sign the digest | raw |
| PKCS#11 HSM | `CKM_ECDSA` | raw |
| OpenSSL | `openssl pkeyutl -sign` | DER |

Use `finish_der` or `finish_raw`.

Only OpenSSL is part of our automated tests. Try the others with your account
before you rely on them.

## Public keys

The CSR needs the public half of your key.

| What your provider gives you | Load it with |
| --- | --- |
| DER bytes, as from AWS | `PublicKey::from_spki_der` |
| `BEGIN PUBLIC KEY` text, as from Google | `PublicKey::from_spki_pem` |
| The curve point (`04`, then X and Y) | `PublicKey::from_sec1` |

PKCS#11 wraps the point in an extra DER layer (an OCTET STRING); remove it first.
For an Azure JWK, join the byte `04`, `x` and `y`.

To check that a certificate belongs to your key,
[read its public key](https://docs.fatoority.com/rust/reference/invoice-signing/#public-key) and compare the two.

## Next

- [Validate the signed invoice](https://docs.fatoority.com/rust/guides/validation/)
- [Get credentials with the CSR](https://docs.fatoority.com/rust/guides/api/#get-credentials)
