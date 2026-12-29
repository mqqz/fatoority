---
title: "Sign ZATCA Invoices with an HSM or KMS{{ in_language }}"
description: Create the CSR and sign ZATCA invoices with a key that never leaves your HSM or cloud KMS, in {{ language }}.
---

# Sign with an HSM or KMS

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
invoice. The certificate comes from [your credentials](api.md#use-the-certificate).

You need [{{ "the command line installed" if slug == "cli" else "a project with the package installed" }}](../index.md#set-up-a-project) and
these practice files:

{{ files("csr.properties", "invoice.xml", "public-key.pem", "certificate.pem", "private-key.pem") }}

`private-key.pem` only plays the part of the HSM here.

## Sign

=== "CLI"

    The CSR, with OpenSSL standing in for the HSM:

    ```sh
    fatoora prehash --csr-config csr.properties --public-key public-key.pem --format raw > csr.prehash
    openssl pkeyutl -sign -inkey private-key.pem -in csr.prehash -out csr.sig
    fatoora csr --csr-config csr.properties --public-key public-key.pem \
      --signature csr.sig --signature-format der --generated-csr csr.pem --pem
    ```

    An invoice:

    ```sh
    fatoora prehash --invoice invoice.xml --cert certificate.pem --format raw > invoice.prehash
    openssl pkeyutl -sign -inkey private-key.pem -in invoice.prehash -out invoice.sig
    fatoora sign --invoice invoice.xml --cert certificate.pem \
      --signature invoice.sig --signature-format der --signed-invoice signed.xml
    ```

    The signature file holds bytes, so decode a base64 response from your KMS first.
    For simulation or production, add `--env` to both `prehash` and `csr`.

=== "Rust"

    The stand-in signer needs one more crate:

    ```sh
    cargo add k256 --features ecdsa,pkcs8
    ```

    Save this as `src/main.rs` ([download](/assets/examples/rust/external-signing.rs))
    and replace `external_sign` with the call to your HSM or KMS:

    ```rust
    --8<-- "docs/assets/examples/rust/external-signing.rs"
    ```

    ```sh
    cargo run
    ```

=== "Python"

    `kms_sign` is your call to the HSM or KMS. It takes and returns `bytes`.

    ```python
    --8<-- "bindings/python/examples/external_signing.py:example"
    ```

    For the CSR, start with `properties.begin_signing(public_key, environment)`. For an
    invoice you built, use `invoice.begin_signing(certificate)`.

=== "JavaScript"

    `kmsSign` is your call to the HSM or KMS. It takes and returns a `Uint8Array`.

    ```js
    --8<-- "bindings/js/examples/sdk.mjs:external-signing"
    ```

    For the CSR, start with `properties.beginSigning(publicKey, environment)`. For an
    invoice you built, use `invoice.beginSigning(certificate)`.

=== "C#"

    `kmsSign` is your call to the HSM or KMS. It takes and returns a `byte[]`.

    ```csharp
    --8<-- "bindings/dotnet/examples/SdkExamples.cs:external-signing"
    ```

    For the CSR, start with `properties.BeginSigning(publicKey, environment)`. For an
    invoice you built, use `invoice.BeginSigning(certificate)`.

=== "Kotlin"

    `kmsSign` is your call to the HSM or KMS. It takes and returns a `ByteArray`.

    ```kotlin
    --8<-- "bindings/kotlin/examples/SdkExamples.kt:external-signing"
    ```

    For the CSR, start with `properties.beginSigning(publicKey, environment)`. For an
    invoice you built, use `invoice.beginSigning(certificate)`.

=== "Java"

    `kmsSign` is your call to the HSM or KMS. It takes and returns a `byte[]`.

    ```java
    --8<-- "bindings/kotlin/examples/JavaExamples.java:external-signing"
    ```

    For the CSR, start with `properties.beginSigning(publicKey, environment)`. For an
    invoice you built, use `invoice.beginSigning(certificate)`.

=== "Dart"

    `kmsSign` is your call to the HSM or KMS. It takes and returns a `Uint8List`.

    ```dart
    --8<-- "bindings/dart/example/signing.dart:external-signing"
    ```

    For the CSR, start with `properties.beginSigning(publicKey, environment)`. For an
    invoice you built, use `invoice.beginSigning(certificate)`.

=== "C"

    This prints the prehash and stops, where your program would call the HSM or KMS
    ([full program](https://github.com/mqqz/fatoority/blob/main/bindings/c/examples/external_signing.c)).

    ```c
    --8<-- "bindings/c/examples/external_signing.c:example"
    ```

    For the CSR, start with `fatoora_csr_properties_begin_signing`. For an invoice you
    built, use `fatoora_finalized_invoice_begin_signing`.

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

=== "CLI"

    Pass `--signature-format der` or `--signature-format raw`.

=== "C"

    Use the `_finish_der` or the `_finish_raw` function of the pending object.

=== "Other languages"

    Use `{{ name("finish_der") }}` or `{{ name("finish_raw") }}`.

Only OpenSSL is part of our automated tests. Try the others with your account
before you rely on them.

## Public keys

The CSR needs the public half of your key.

=== "CLI"

    `--public-key` takes the `BEGIN PUBLIC KEY` file from your provider. For the DER form,
    which AWS returns, add `--public-key-format der`.

=== "Other languages"

    | What your provider gives you | Load it with |
    | --- | --- |
    | DER bytes, as from AWS | {{ api("PublicKey.from_spki_der") }} |
    | `BEGIN PUBLIC KEY` text, as from Google | {{ api("PublicKey.from_spki_pem") }} |
    | The curve point (`04`, then X and Y) | {{ api("PublicKey.from_sec1") }} |

    PKCS#11 wraps the point in an extra DER layer (an OCTET STRING); remove it first.
    For an Azure JWK, join the byte `04`, `x` and `y`.

    To check that a certificate belongs to your key,
    [read its public key](../reference/invoice-signing.md#public-key) and compare the two.

## Next

- [Validate the signed invoice](validation.md)
- [Get credentials with the CSR](api.md#get-credentials)
