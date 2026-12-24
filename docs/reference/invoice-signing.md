---
title: Invoice signing and signature metadata reference
description: Certificate and key requirements, signing methods, return values, ownership and signed invoice metadata for every supported language.
---

# Invoice signing reference

Create a signer from an X.509 certificate and an unencrypted secp256k1 private key in PKCS#8 format. Use it to sign a finalized invoice or existing XML. For a complete workflow, see the [signing guide](../guides/invoice-signing.md). For a key held in an HSM or KMS, see [HSM and KMS signing](../guides/external-signing.md).

## Inputs and behavior

| Operation | Expected input | Result and behavior |
| --- | --- | --- |
| Create from PEM | Certificate PEM and private-key PEM text | A reusable signer; rejects invalid encodings and a key that does not match the certificate |
| Create from DER | Certificate DER bytes and private-key PKCS#8 DER bytes | A reusable signer with the same behavior as PEM construction |
| Export certificate | Live signer | Certificate as PEM text or DER bytes |
| Sign finalized invoice | A finalized invoice and a live signer | A signed invoice; consumes the finalized invoice's state |
| Sign existing XML | UBL invoice XML text | Signed XML text; preserves bytes outside the signing structures it owns. Re-signing requires the same certificate |
| Hash existing XML | XML text | Base64 invoice digest after invoice-specific exclusions and canonicalization |

Signer construction parses the certificate and key and rejects a key that does not match the certificate. Signing rejects a certificate that is expired or not yet valid at the current time, before any signature is made; JavaScript supplies the host's clock, as WASM has none. Signing does not establish that the certificate is trusted or unrevoked, and it does not run the complete invoice validator. Validate the resulting XML separately when you need a local compliance report.

Keep signed XML unchanged for storage and submission. Signing existing XML does not construct an invoice model or run all model-import checks.

## Signed invoice values

All getters below leave the signed invoice usable. Signed imports verify local signature and QR consistency with the embedded certificate; certificate trust and clearance remain separate.

| Value | Returned content |
| --- | --- |
| XML | Original stored signed XML text |
| XML Base64 | Base64 of that stored XML text |
| QR code | Base64 TLV payload for rendering; see [QR reference](qr.md) |
| Invoice hash | Embedded invoice digest from signature metadata |
| Computed hash | `hash()` recomputes the digest of the stored signed XML using ZATCA exclusions |
| Signature | Encoded invoice signature |
| Public key | Encoded public-key material |
| ZATCA key signature | Optional encoded certificate-signature material |
| Issuer / serial | Certificate issuer and serial from signed properties |
| Certificate hash | Encoded certificate digest |
| Signed properties hash | Encoded signed-properties digest |
| Signing time | UTC text in `YYYY-MM-DDTHH:MM:SS` format |

The signed computed hash equals the XML hash operation on `xml()`. Signed imports reject altered digests, signatures and inconsistent QR data. Local integrity checks do not establish certificate issuer trust. See [XML reference](xml.md) for parsing and consuming XML access.

## Methods by language

<span id="invoicesigner-signer"></span>
<span id="finalizedinvoice"></span>
<span id="signedinvoice"></span>
<span id="from_pem"></span>
<span id="from_der"></span>
<span id="certificate"></span>
<span id="begin_signing"></span>
<span id="sign_xml"></span>
<span id="sign"></span>
<span id="xml"></span>
<span id="to_xml_base64"></span>
<span id="qr_code"></span>
<span id="invoice_hash"></span>
<span id="hash"></span>
<span id="hash_base64"></span>
<span id="signature"></span>
<span id="public_key"></span>
<span id="zatca_key_signature"></span>
<span id="signed_props_hash"></span>
<span id="cert_hash"></span>
<span id="signing_time"></span>
<span id="issuer"></span>
<span id="serial"></span>
<span id="invoice_hash_base64_from_xml_str"></span>
<span id="hash_xml"></span>
<span id="hash-from-xml"></span>

=== "Rust"

    Import `InvoiceSigner` and `SigningError` from `fatoora_core::invoice::sign`,
    and `hash_xml` from `fatoora_core::invoice`.

    **Construct, export and sign**

    ```rust
    InvoiceSigner::new(certificate: Certificate, key: csr::SigningKey) -> Result<InvoiceSigner, SigningError>
    InvoiceSigner::from_pem(cert_pem: &str, key_pem: &str) -> Result<InvoiceSigner, SigningError>
    InvoiceSigner::from_der(cert_der: &[u8], key_der: &[u8]) -> Result<InvoiceSigner, SigningError>
    signer.certificate() -> &Certificate
    signer.sign_xml(xml: &str) -> Result<String, SigningError>
    invoice.sign(signer: &InvoiceSigner) -> Result<SignedInvoice, SigningError>
    hash_xml(xml: &str) -> Result<InvoiceHash, SigningError>
    ```

    **Sign with an external key**

    ```rust
    invoice.begin_signing(certificate: &Certificate) -> Result<PendingInvoiceSignature, SigningError>
    fatoora_core::invoice::xml::begin_signing(xml: &str, certificate: &Certificate) -> Result<PendingXmlSignature, SigningError>
    pending.prehash() -> &[u8; 32]
    pending.finish_der(signature: &[u8]) -> Result<SignedInvoice, SigningError> // String for XML
    pending.finish_raw(signature: &[u8]) -> Result<SignedInvoice, SigningError> // 64-byte r ‖ s
    ```

    `begin_signing` borrows the invoice. `finish_*` consumes the pending value, verifies the signature against the certificate's public key and returns the same output as software signing. See [HSM and KMS signing](../guides/external-signing.md) for the prehash contract.

    **Certificates** (`fatoora_core::certificate`)

    ```rust
    Certificate::from_pem(pem: &str) -> Result<Certificate, CertificateError>
    Certificate::from_der(der: &[u8]) -> Result<Certificate, CertificateError>
    cert.to_pem() -> String
    cert.to_der() -> Vec<u8>
    cert.subject() / issuer() / serial_number() -> &str
    cert.not_before() / not_after() -> DateTime<FixedOffset>
    cert.vat_number() -> Option<&VatId>
    cert.invoice_types() -> Option<&str> // flags such as "1100"
    cert.permits_standard_invoices() / permits_simplified_invoices() -> bool
    ```

    Names are RFC 4514 strings and the serial number is decimal. The VAT number and invoice-type flags come from the SAN directory name (`UID` and `title`) and are `None` when absent or ambiguous; the `permits_*` methods are false in that case.

    `hash_xml` returns the base64 SHA-256 invoice hash as an `InvoiceHash`, the value the next invoice carries as its previous invoice hash; use `as_str()` for the text.

    `invoice.sign` takes a `FinalizedInvoice` by value. `SignedInvoice::xml`, `qr_code`, `signature` and `public_key` return borrowed `&str`; `invoice_hash` returns `&InvoiceHash` and `uuid` returns `&InvoiceUuid` (call `.as_str()` for text); `zatca_key_signature` returns `Option<&str>`. `to_xml_base64` returns `String`; `hash` returns `Result<InvoiceHash, SigningError>`.

    Use `signed.signed_properties()` for `issuer()`, `serial()`, `cert_hash()` and `signed_props_hash()`, all borrowed `&str`, plus `invoice_hash() -> &InvoiceHash` and `signing_time() -> &InvoiceTimestamp`. The XAdES `SigningTime` element has no zone suffix; `signing_time().as_str()` returns the same clock value in canonical `YYYY-MM-DDTHH:MM:SSZ` form. Copy borrowed strings to retain them after dropping the invoice. Failures expose `SigningError::kind()` and structured details through the shared error type.

=== "Python"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.from_pem(cert_pem: str, key_pem: str)` | `InvoiceSigner` |
    | `InvoiceSigner.from_der(cert_der: bytes, key_der: bytes)` | `InvoiceSigner` |
    | `InvoiceSigner(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate` | `Certificate` (property) |
    | `signer.sign_xml(xml: str)` | `str` |
    | `finalized.sign(signer: InvoiceSigner)` | `SignedInvoice`; consumes finalized state |
    | `invoice.hash()` | `str`; recomputes the base64 invoice hash |
    | `hash_xml(xml: str)` | `str`; the same hash from XML text |
    | `finalized.begin_signing(certificate)` / `begin_signing_xml(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature`; the invoice stays usable |
    | `pending.prehash` | `bytes` (property), the 32 bytes to sign |
    | `pending.finish_der(signature: bytes)` / `finish_raw(signature: bytes)` | `SignedInvoice` / `str`; consumes the pending object |
    | `Certificate.from_pem(pem: str)` / `from_der(der: bytes)` | `Certificate` |

    `Certificate` properties: `subject`, `issuer`, `serial_number` (`str`), `not_before` and `not_after` (aware UTC `datetime`), `vat_number` and `invoice_types` (`str | None`), `permits_standard_invoices` and `permits_simplified_invoices` (`bool`); `to_pem()` and `to_der()` are methods. See [HSM and KMS signing](../guides/external-signing.md).

    `SignedInvoice` string properties are `xml`, `qr_code`, `invoice_hash` (the hash stored in the signature), `signature`, `public_key`, `issuer`, `serial`, `cert_hash` and `signed_props_hash`; `zatca_key_signature` is `str | None` and `signing_time` is a timezone-aware (UTC) `datetime`. `to_xml_base64()` and `hash()` are methods. Strings and bytes are independent copies. Use context managers or `close()` for owners; errors raise the typed exceptions in [errors](errors.md).

=== "JavaScript"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(certPem: string, keyPem: string)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(certDer: Uint8Array, keyDer: Uint8Array)` | `InvoiceSigner` |
    | `InvoiceSigner.create(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(xml: string)` | `string` |
    | `signer.sign(invoice: FinalizedInvoice)` | `SignedInvoice`; consumes invoice state |
    | `Xml.hash(xml: string)` | `string` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.prehash()` | `Uint8Array`, the 32 bytes to sign |
    | `pending.finishDer(signature)` / `finishRaw(signature)` | `SignedInvoice` / `string`; consumes the pending object |
    | `Certificate.fromPem(pem: string)` / `fromDer(der: Uint8Array)` | `Certificate` |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (RFC 3339 `string`), `vatNumber` and `invoiceTypes` (`string | null`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`boolean`); `toPem()` and `toDer()` are methods. Signing and `beginSigning` use the host clock for the certificate validity check.

    `SignedInvoice` string properties: `xml`, `qrCode`, `invoiceHash`, `hash`, `signature`, `publicKey`, `issuer`, `serial`, `certHash`, `signedPropsHash`, `signingTime`; `zatcaKeySignature` is a `string` or `null`. `toXmlBase64()` is a method returning `string`.

    Objects use garbage-collected cleanup. `Bytes.toUint8Array()` returns a copied `Uint8Array`. Native failures throw a `FatooraError` subclass; see [error handling](errors.md).

=== "C#"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.FromPem(certPem: string, keyPem: string)` | `InvoiceSigner` |
    | `InvoiceSigner.FromDer(certDer: byte[], keyDer: byte[])` | `InvoiceSigner` |
    | `InvoiceSigner.Create(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.Certificate()` | `Certificate` |
    | `signer.SignXml(xml: string)` | `string` |
    | `signer.Sign(invoice: FinalizedInvoice)` | `SignedInvoice`; consumes invoice state |
    | `Xml.Hash(xml: string)` | `string` |
    | `invoice.BeginSigning(certificate)` / `Xml.BeginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.Prehash()` | `byte[]`, the 32 bytes to sign |
    | `pending.FinishDer(signature: byte[])` / `FinishRaw(signature: byte[])` | `SignedInvoice` / `string`; consumes the pending object |
    | `Certificate.FromPem(pem: string)` / `FromDer(der: byte[])` | `Certificate` |

    `Certificate` properties: `Subject`, `Issuer`, `SerialNumber`, `NotBefore`, `NotAfter` (RFC 3339 `string`), `VatNumber` and `InvoiceTypes` (`string?`), `PermitsStandardInvoices` and `PermitsSimplifiedInvoices` (`bool`); `ToPem()` and `ToDer()` are methods.

    `SignedInvoice` string properties: `Xml`, `QrCode`, `InvoiceHash`, `Hash`, `Signature`, `PublicKey`, `Issuer`, `Serial`, `CertHash`, `SignedPropsHash`, `SigningTime`; `ZatcaKeySignature` is `string?`. `ToXmlBase64()` remains a method returning `string`.

    Dispose native owners, including certificate `Bytes`; `Bytes.ToArray()` copies the bytes into a `byte[]`. Native failures throw `FatooraException` subclasses such as `CryptoException`.

=== "Kotlin"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(certPem: String, keyPem: String)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(certDer: ByteArray, keyDer: ByteArray)` | `InvoiceSigner` |
    | `InvoiceSigner.create(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(xml: String)` | `String` |
    | `signer.sign(invoice: FinalizedInvoice)` | `SignedInvoice`; consumes invoice state |
    | `Xml.hash(xml: String)` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.prehash()` | `ByteArray`, the 32 bytes to sign |
    | `pending.finishDer(signature: ByteArray)` / `finishRaw(...)` | `SignedInvoice` / `String`; consumes the pending object |
    | `Certificate.fromPem(pem: String)` / `fromDer(der: ByteArray)` | `Certificate` |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (RFC 3339 `String`), `vatNumber` and `invoiceTypes` (`String?`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`Boolean`); `toPem()` and `toDer()` are methods.

    `SignedInvoice` text properties: `xml`, `qrCode`, `invoiceHash`, `hash`, `signature`, `publicKey`, `issuer`, `serial`, `certHash`, `signedPropsHash`, `signingTime`, each a `String`; `zatcaKeySignature` is `String?`. `toXmlBase64()` returns `String`.

    Use `use` or `close()` for native owners, including certificate `Bytes`. `Bytes.toByteArray()` returns a copied `ByteArray`. Failures throw `FatooraException`.

=== "Java"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(certPem: String, keyPem: String)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(certDer: byte[], keyDer: byte[])` | `InvoiceSigner` |
    | `InvoiceSigner.create(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(xml: String)` | `String` |
    | `signer.sign(invoice: FinalizedInvoice)` | `SignedInvoice`; consumes invoice state |
    | `Xml.hash(xml: String)` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.prehash()` | `byte[]`, the 32 bytes to sign |
    | `pending.finishDer(byte[])` / `finishRaw(byte[])` | `SignedInvoice` / `String`; consumes the pending object |
    | `Certificate.fromPem(String)` / `fromDer(byte[])` | `Certificate`; getters such as `getVatNumber()` and `getPermitsSimplifiedInvoices()` |

    `SignedInvoice` text getters: `getXml()`, `toXmlBase64()`, `getQrCode()`, `getInvoiceHash()`, `getHash()`, `getSignature()`, `getPublicKey()`, `getIssuer()`, `getSerial()`, `getCertHash()`, `getSignedPropsHash()`, `getSigningTime()`. Each returns `String`. `getZatcaKeySignature()` returns a nullable `String`.

    Use try-with-resources for native owners, including certificate `Bytes`. `Bytes.toByteArray()` returns a copied `byte[]`. Failures throw `FatooraException`.

=== "Dart"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(certPem: String, keyPem: String)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(certDer: List<int>, keyDer: List<int>)` | `InvoiceSigner` |
    | `InvoiceSigner(Certificate certificate, SigningKey key)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(String xml)` | `String` |
    | `signer.sign(FinalizedInvoice invoice)` | `SignedInvoice`; consumes invoice state |
    | `Xml.hash(String xml)` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.prehash` | `Uint8List`, the 32 bytes to sign |
    | `pending.finishDer(signature)` / `finishRaw(signature)` | `SignedInvoice` / `String`; consumes the pending object |
    | `Certificate.fromPem(String pem)` / `fromDer(List<int> der)` | `Certificate` |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (UTC `DateTime`), `vatNumber` and `invoiceTypes` (`String?`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`bool`); `toPem()` and `toDer()` are methods.

    `SignedInvoice` text properties: `xml`, `qrCode`, `hash`, `signedHash`, `signature`, `publicKey`, `issuer`, `serialNumber`, `certificateHash`, `signedPropertiesHash` and `signingTime`, each a `String`; `zatcaKeySignature` is `String?`. `signingTime` has no time zone in the XML, so it stays text. `hash` is calculated from the XML, and `signedHash` is the value stated in the signature. `toXmlBase64()` returns `String`.

    Call `dispose()` on signers, keys, certificates, invoices and pending signatures when you finish with them.

=== "C"

    Include `fatoora.h`. All functions return `FatooraStatus`; inspect outputs only after `FATOORA_OK`. Inputs are borrowed for the call. Release strings with `fatoora_string_free`, bytes with `fatoora_bytes_free`, errors with `fatoora_error_free` and objects with their corresponding free function. Optional text is `NULL` when absent. A prehash `FatooraBytesView` stays valid while its pending signature is alive; free pending signatures with `fatoora_pending_*_free`, finished or not.

    ```c
    #include "fatoora.h"

    FatooraStatus fatoora_invoice_signer_from_pem(const char *cert_pem,
        const char *key_pem,
        FatooraInvoiceSigner **out,
        FatooraError **error);

    FatooraStatus fatoora_invoice_signer_from_der(const uint8_t *cert_der,
        size_t cert_der_len,
        const uint8_t *key_der,
        size_t key_der_len,
        FatooraInvoiceSigner **out,
        FatooraError **error);

    FatooraStatus fatoora_invoice_signer_new(const FatooraCertificate *certificate,
        const FatooraSigningKey *key,
        FatooraInvoiceSigner **out,
        FatooraError **error);

    FatooraStatus fatoora_invoice_signer_certificate(const FatooraInvoiceSigner *self,
        FatooraCertificate **out,
        FatooraError **error);

    FatooraStatus fatoora_certificate_from_der(const uint8_t *der,
        size_t der_len,
        FatooraCertificate **out,
        FatooraError **error);

    FatooraStatus fatoora_certificate_vat_number(const FatooraCertificate *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_xml_begin_signing(const char *xml,
        const FatooraCertificate *certificate,
        FatooraPendingXmlSignature **out,
        FatooraError **error);

    FatooraStatus fatoora_finalized_invoice_begin_signing(const FatooraFinalizedInvoice *self,
        const FatooraCertificate *certificate,
        FatooraPendingInvoiceSignature **out,
        FatooraError **error);

    FatooraStatus fatoora_pending_invoice_signature_prehash(const FatooraPendingInvoiceSignature *self,
        FatooraBytesView *out,
        FatooraError **error);

    FatooraStatus fatoora_pending_invoice_signature_finish_der(FatooraPendingInvoiceSignature *self,
        const uint8_t *signature,
        size_t signature_len,
        FatooraSignedInvoice **out,
        FatooraError **error);

    FatooraStatus fatoora_invoice_signer_sign(const FatooraInvoiceSigner *self,
        FatooraFinalizedInvoice *invoice,
        FatooraSignedInvoice **out,
        FatooraError **error);

    FatooraStatus fatoora_invoice_signer_sign_xml(const FatooraInvoiceSigner *self,
        const char *xml,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_xml_hash(const char *xml,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_xml(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_to_xml_base64(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_qr_code(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_invoice_hash(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_hash(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_signature(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_public_key(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_zatca_key_signature(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_signed_props_hash(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_cert_hash(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_signing_time(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_issuer(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);

    FatooraStatus fatoora_signed_invoice_serial(const FatooraSignedInvoice *self,
        char **out,
        FatooraError **error);
    ```

    Signing consumes the finalized invoice state; its outer handle still needs `fatoora_finalized_invoice_free`.
