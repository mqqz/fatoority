---
title: Migrate from fatoority 0.7 to 0.8
description: The breaking changes between fatoority 0.7 and 0.8 in every language - the signer's certificate accessor, key checks at construction and the pre-sign certificate validity check - plus the new HSM and KMS signing API.
---

# Migrate from 0.7 to 0.8

0.8 adds signing with keys held in an HSM, cloud KMS or other external signer
(see [HSM and KMS signing](external-signing.md)), and certificate inspection.
Four changes can break existing code in every language, and Rust has one more
(named CSR fields).

| Language | Package |
| --- | --- |
| Rust | `fatoora-core = "0.8.0"`, `fatoora-cli` 0.8.0 |
| Python | `pip install "fatoority==0.8.0"` |
| JavaScript / TypeScript | `fatoority@0.8.0` on npm |
| Kotlin / Java | `com.fatoority:fatoority:0.8.0` |
| C# / .NET | `Fatoority` 0.8.0 |
| Dart / Flutter (new) | `fatoority: ^0.8.0` on pub.dev; see the [Dart reference](../reference/bindings/dart.md) |
| C / C++ | `fatoora.h` and the C++ headers from the 0.8.0 release assets |

## The signer returns a `Certificate`

The certificate PEM and DER getters on `InvoiceSigner` are replaced by one
accessor that returns the new `Certificate` type. Encode it as before, or read
its subject, validity period, VAT number and invoice-type flags directly.

=== "Rust"
    ```rust
    // 0.7
    let pem = signer.certificate_pem()?;
    let der = signer.certificate_der()?;
    // 0.8: cannot fail
    let pem = signer.certificate().to_pem();
    let der = signer.certificate().to_der();
    ```

=== "Python"
    ```python
    # 0.7
    pem, der = signer.certificate_pem, signer.certificate_der
    # 0.8
    pem, der = signer.certificate.to_pem(), signer.certificate.to_der()
    ```

=== "JavaScript"
    ```javascript
    // 0.7
    const pem = signer.certificatePem;
    // 0.8
    const pem = signer.certificate().toPem();
    const der = signer.certificate().toDer().toUint8Array();
    ```

=== "C#"
    ```csharp
    // 0.7
    var pem = signer.CertificatePem;
    // 0.8
    using var certificate = signer.Certificate();
    var pem = certificate.ToPem();
    ```

=== "Kotlin"
    ```kotlin
    // 0.7
    val pem = signer.certificatePem
    // 0.8
    val pem = signer.certificate().use { it.toPem() }
    ```

=== "Java"
    ```java
    // 0.7
    String pem = signer.getCertificatePem();
    // 0.8
    try (Certificate certificate = signer.certificate()) {
        String pem = certificate.toPem();
    }
    ```

=== "C"
    `fatoora_invoice_signer_certificate_pem` and `_certificate_der` are replaced by:

    ```c
    FatooraCertificate *certificate = NULL;
    char *pem = NULL;
    if (fatoora_invoice_signer_certificate(signer, &certificate, &error) == FATOORA_OK &&
        fatoora_certificate_to_pem(certificate, &pem, &error) == FATOORA_OK) {
        /* use pem */
    }
    fatoora_string_free(pem);
    fatoora_certificate_free(certificate);
    ```

## A mismatched key fails when the signer is created

`InvoiceSigner.from_pem` / `fromPem` and `from_der` / `fromDer` (and the new
constructor) reject a private key that does not belong to the certificate, with
an invalid-input error. In 0.7 the mismatch surfaced at the first signature.
Code that already passed matching credentials is unaffected.

## Signing rejects an expired or not-yet-valid certificate

Every signing call, software or external, checks the certificate against the
current time before signing and fails with an invalid-input error when it is
outside its validity period. ZATCA rejects such signatures anyway; the check
now catches them locally. JavaScript passes the host clock automatically. The
raw WASM exports (`fatoora_InvoiceSigner_sign_at` and the other `*_at`
functions) take the current time explicitly.

Tests that sign with long-expired fixture certificates need certificates valid
today. The check uses the current time, not the invoice issue date, so
re-signing historical invoices with a current certificate keeps working.

## Duplicate submissions are an outcome, not an error

ZATCA answers a repeated invoice hash with HTTP 208 (clearance) or HTTP 409
(reporting). In 0.7 a reporting 409 raised an API error and a clearance 208
was classified from its body. In 0.8 both return a response whose outcome is
the new `Duplicate`, and `ensure_accepted` / `ensureAccepted` passes. Code that
caught the 409 error to detect duplicates should check the outcome instead.
Exhaustive matches on `InvoiceOutcome` (C#, Kotlin `when`, C `switch`) need the
new value.

Rust transport failures and timeouts are now `ZatcaError::NetworkError`
instead of `ZatcaError::Http`; `kind()` is still `ErrorKind::Network`, so the
bindings are unaffected. `Http` now only covers a client that could not be
built or a malformed request. CSID issuance now reports HTTP 5xx as a server
error and HTTP 429 as an API response error (an API error in the bindings,
previously a parse error), so both are transient. See
[Resubmission](../reference/api-client.md#resubmission).

## Rust: `CsrProperties::new` takes named fields

Rust only. `CsrProperties::new` takes a `CsrFields` struct instead of nine
positional strings, so two fields can no longer be swapped silently:

```rust
use fatoora_core::csr::{CsrFields, CsrProperties};

let properties = CsrProperties::new(CsrFields {
    common_name: "TST-886431145-399999999900003".into(),
    serial_number: "1-TST|2-TST|3-ed22f1d8-e6a2-1118-9b58-d9a8f11e445f".into(),
    organization_identifier: "399999999900003".into(),
    organization_unit_name: "Riyadh Branch".into(),
    organization_name: "Maximum Speed Tech Supply LTD".into(),
    country_name: "SA".into(),
    invoice_type: "1100".into(),
    location_address: "RRRD2929".into(),
    industry_business_category: "Supply activities".into(),
})?;
```

`CsrError::Validation` now carries `field` alongside `message`, and every
binding's `csr_validation` error details include it. The `fatoora-derive`
crate is gone; remove it if you depended on it directly.

## New in 0.8

- Two-phase signing: `begin_signing` / `beginSigning` on invoices, invoice XML
  and CSR properties returns a pending signature with the 32-byte prehash to
  sign externally, then `finish_der` / `finish_raw`. See
  [HSM and KMS signing](external-signing.md).
- `Certificate`: parse PEM or DER and read the subject, issuer, serial number,
  validity period, VAT number and invoice-type flags.
- `PublicKey`: build a CSR from an external key's public key (SPKI DER or PEM, or a SEC1 point).
- `InvoiceSigner` from a `Certificate` and a `SigningKey` (`InvoiceSigner(...)`
  in Python, `create` elsewhere).
- `InvoiceOutcome::Duplicate`, and a transient flag on API errors
  (`ZatcaError::is_transient()` in Rust, `transient` in the error details
  elsewhere) for deciding when to resend the same signed invoice.
- CLI: `fatoora prehash`, `--signature` / `--signature-format` on `sign` and
  `csr`, `csr --env` and `fatoora cert-info`.
