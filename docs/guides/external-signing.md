---
title: Sign with an HSM or KMS
description: Generate the CSR and sign ZATCA invoices with a private key that never leaves an HSM, cloud KMS or other external signer, using fatoority's two-phase signing.
---

# Sign with an HSM or KMS

ZATCA requires the private key to be non-exportable. With two-phase signing, the
key stays in your HSM, cloud KMS or signing service for the whole lifecycle:
the CSR that proves possession during onboarding, and every invoice signature after it.

Each operation has the same three steps:

1. **Begin.** fatoority prepares the document and returns a 32-byte *prehash*.
2. **Sign.** Your signer signs the prehash with ECDSA secp256k1.
3. **Finish.** fatoority verifies the signature against the expected public key, then assembles the CSR or signed invoice.

fatoority never sees the private key, needs no callbacks and makes no network
calls. Asynchronous KMS clients, approval workflows and other languages fit
between the steps.

## The prehash contract

The prehash is the exact 32 bytes passed to ECDSA. **Sign it as given; do not hash it again.**

| Operation | Prehash |
| --- | --- |
| Invoice or XML | `SHA-256(invoice hash)`, where the invoice hash is the SHA-256 of the canonical invoice. It is not the invoice hash itself. |
| CSR | `SHA-256(DER(CertificationRequestInfo))` |

Hashing the prehash again, or signing the invoice hash instead, produces a valid
ECDSA signature that ZATCA rejects. `finish` checks every signature and reports
this mistake immediately instead of producing a rejected invoice.

Pass the signature to the method for its encoding. fatoority never guesses the encoding:

| Signer | Send the prehash as | Signature encoding | Finish with |
| --- | --- | --- | --- |
| PKCS#11 (`CKM_ECDSA`) | data to sign | raw `r ‖ s` (64 bytes) | `finish_raw` |
| AWS KMS (`ECC_SECG_P256K1`, `MessageType=DIGEST`, `ECDSA_SHA_256`) | the digest | DER | `finish_der` |
| Google Cloud KMS (`EC_SIGN_SECP256K1_SHA256`) | the SHA-256 digest | DER | `finish_der` |
| Azure Key Vault (`ES256K`) | the digest | raw `r ‖ s` | `finish_raw` |
| OpenSSL (`openssl pkeyutl -sign`) | input file | DER | `finish_der` |

The OpenSSL row is exercised in this project's checks. Confirm the other rows
against your provider's SDK before production use; each provider must support secp256k1.

High-S signatures are normalized. A failed `finish` consumes the pending
operation; call `begin_signing` again to retry. The prehash is deterministic, so
a delayed signature, such as one awaiting approval, still applies.

## Before signing

Begin rejects a certificate that is expired or not yet valid at the current
time, before your signer is called. It does not check issuer trust or
revocation; that is your responsibility before using a certificate.

## Run the example

The example builds a CSR from a public key, then signs `invoice.xml` with the
certificate issued for that key. Save these files in one folder:

- [csr.properties](../assets/examples/csr.properties) and [invoice.xml](../assets/examples/invoice.xml)
- [public-key.pem](../assets/examples/public-key.pem) and [certificate.pem](../assets/examples/certificate.pem), the demonstration key's public key and certificate
- [private-key.pem](../assets/examples/private-key.pem), used only by the example's stand-in signer

=== "Rust"
    Create a project and add the library. The stand-in signer also needs `k256`:

    ```sh
    cargo new fatoority-hsm
    cd fatoority-hsm
    cargo add fatoora-core
    cargo add k256 --features ecdsa,pkcs8
    ```

    Save the code as `src/main.rs`, put the input files in the project root, and run `cargo run`.
    Replace `external_sign` with your HSM or KMS call.

    [Download this example](../assets/examples/rust/external-signing.rs).

    ```rust
    --8<-- "docs/assets/examples/rust/external-signing.rs"
    ```

    | Call | Returns |
    | --- | --- |
    | `props.begin_signing(&public_key, env)` | `PendingCsrSignature` |
    | `invoice.begin_signing(&certificate)` | `PendingInvoiceSignature`; the invoice stays usable |
    | `xml::begin_signing(xml, &certificate)` | `PendingXmlSignature` |
    | `pending.prehash()` | `&[u8; 32]` |
    | `pending.finish_der(&signature)` / `finish_raw(&signature)` | `Csr`, `SignedInvoice` or `String` |

    `finish_*` takes the pending value by value, so obtain the signature first:

    ```rust
    let signature = external_sign(pending.prehash())?;
    let signed_xml = pending.finish_raw(&signature)?;
    ```

=== "CLI"
    `fatoora prehash` prints the prehash; `sign` and `csr` accept the external signature.
    With OpenSSL standing in for the external signer:

    ```sh
    # Onboarding
    fatoora prehash --csr-config csr.properties --public-key public-key.pem --format raw > csr.prehash
    openssl pkeyutl -sign -inkey private-key.pem -in csr.prehash -out csr.sig
    fatoora csr --csr-config csr.properties --public-key public-key.pem \
      --signature csr.sig --signature-format der --generated-csr csr.pem --pem

    # Signing
    fatoora prehash --invoice invoice.xml --cert certificate.pem --format raw > invoice.prehash
    openssl pkeyutl -sign -inkey private-key.pem -in invoice.prehash -out invoice.sig
    fatoora sign --invoice invoice.xml --cert certificate.pem \
      --signature invoice.sig --signature-format der --signed-invoice signed.xml
    ```

    `--format` is `base64` (default), `hex` or `raw`. The signature file holds
    binary DER or raw bytes; decode base64 output from a KMS first. Use
    `--env simulation` or `--env production` on both `prehash` and `csr` for those environments.

## In other languages

Every binding has the same three steps and the same names, in each language's
style. The prehash is a native byte array, and finishing takes one. These
excerpts sign invoice XML with a `kmsSign` callback you supply; the binding
tests run or compile each one.

| Language | Begin | Prehash | Finish |
| --- | --- | --- | --- |
| Python | `begin_signing_xml(xml, certificate)`, `invoice.begin_signing(certificate)`, `properties.begin_signing(public_key, env)` | `pending.prehash` (`bytes`) | `finish_der(bytes)` / `finish_raw(bytes)` |
| JavaScript | `Xml.beginSigning(xml, certificate)`, `invoice.beginSigning(certificate)`, `properties.beginSigning(publicKey, env)` | `pending.prehash()` (`Uint8Array`) | `finishDer` / `finishRaw` |
| C# | `Xml.BeginSigning(xml, certificate)`, `invoice.BeginSigning(certificate)`, `properties.BeginSigning(publicKey, env)` | `pending.Prehash()` (`byte[]`) | `FinishDer` / `FinishRaw` |
| Kotlin / Java | `Xml.beginSigning(xml, certificate)`, `invoice.beginSigning(certificate)`, `properties.beginSigning(publicKey, env)` | `pending.prehash()` (`ByteArray` / `byte[]`) | `finishDer` / `finishRaw` |
| Dart | `Xml.beginSigning(xml, certificate)`, `invoice.beginSigning(certificate)`, `properties.beginSigning(publicKey, environment)` | `pending.prehash` (`Uint8List`) | `finishDer` / `finishRaw` |
| C | `fatoora_xml_begin_signing`, `fatoora_finalized_invoice_begin_signing`, `fatoora_csr_properties_begin_signing` | `fatoora_pending_*_prehash` (`FatooraBytesView`) | `fatoora_pending_*_finish_der` / `_finish_raw` |

Load the certificate with `Certificate.from_pem` / `fromPem` (or the DER form) and
public keys with the `PublicKey` constructors below. `finish` consumes the
pending object, even when it fails; begin again to retry. In JavaScript the
facade supplies the host clock for the certificate validity check.

=== "Python"
    ```python
    --8<-- "bindings/python/examples/external_signing.py:example"
    ```

=== "JavaScript"
    ```javascript
    --8<-- "bindings/js/examples/sdk.mjs:external-signing"
    ```

=== "C#"
    ```csharp
    --8<-- "bindings/dotnet/examples/SdkExamples.cs:external-signing"
    ```

=== "Kotlin"
    ```kotlin
    --8<-- "bindings/kotlin/examples/SdkExamples.kt:external-signing"
    ```

=== "Java"
    ```java
    --8<-- "bindings/kotlin/examples/JavaExamples.java:external-signing"
    ```

=== "Dart"

    ```dart
    --8<-- "bindings/dart/example/signing.dart:external-signing"
    ```

=== "C"
    [Download this example](https://github.com/mqqz/fatoority/blob/main/bindings/c/examples/external_signing.c). It prints the prehash to send to your signer.

    ```c
    --8<-- "bindings/c/examples/external_signing.c:example"
    ```

## Provide public keys

Begin a CSR with a `PublicKey`:

| Source | Constructor |
| --- | --- |
| `SubjectPublicKeyInfo` DER (AWS KMS `GetPublicKey`) | `from_spki_der` / `fromSpkiDer` / `FromSpkiDer` |
| `SubjectPublicKeyInfo` PEM, `BEGIN PUBLIC KEY` (Google Cloud KMS `getPublicKey`) | `from_spki_pem` / `fromSpkiPem` / `FromSpkiPem` |
| SEC1 point, `04 ‖ X ‖ Y` or compressed | `from_sec1` / `fromSec1` / `FromSec1` |

PKCS#11 `CKA_EC_POINT` wraps the SEC1 point in a DER OCTET STRING; remove that
wrapper first. For an Azure JWK, concatenate `0x04`, `x` and `y`.

Continue with [validation](validation.md) to check the signed invoice locally.
