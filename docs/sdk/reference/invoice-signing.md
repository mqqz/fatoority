---
title: ZATCA Invoice Signing Reference
description: Sign ZATCA invoices with fatoority for {{ language }}. Signers, certificates, external keys, hashes, and the values of a signed invoice.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Invoice signing

For a walkthrough, see the [signing guide](../guides/invoice-signing.md). For a key in an HSM or
a cloud key service, see [HSM and KMS signing](../guides/external-signing.md).

## What each step does

| Step | Needs | Result |
| --- | --- | --- |
| Create a signer | A certificate and its secp256k1 private key in PKCS#8 format, without a password. Both as PEM text or both as DER bytes. | A signer you can use many times. A key that does not match the certificate is an error. |
| Sign an invoice | A finalized invoice | A signed invoice. {% if slug == "rust" %}It takes the finalized invoice by value.{% else %}You cannot use the finalized invoice after that.{% endif %} |
| Sign XML | Invoice XML as text | Signed XML. Everything outside the signature stays as it was. XML that is already signed can only be signed again with the same certificate. |
| Hash XML | Invoice XML as text | The Base64 hash that the next invoice needs |

Signing fails when the certificate has expired or is not valid yet. {% if slug == "javascript" %}It uses the clock of the computer or browser it runs on. {% endif %}It does not check that the
certificate is trusted, and it does not check the invoice against the business rules. For that,
[validate the signed XML](invoice-validation.md).

## Signed invoice values

| Value | Content |
| --- | --- |
| XML | The signed XML. Store it and send it unchanged. |
| QR code | The text to put in the QR image. See [QR codes](qr.md). |
| Invoice hash | The hash stored in the signature |
| Calculated hash | The same hash, calculated again from the XML |
| Signature, public key | DER, as Base64 text |
| ZATCA key signature | ZATCA's signature of the public key. Not in every certificate. |
| Issuer, serial number | Who issued the certificate, and its number |
| Certificate hash, signed properties hash | Hashes inside the XAdES signature |
| Signing time | In UTC |

A certificate gives you its subject, issuer, serial number, dates, VAT number, and the invoice
types it allows, such as `1100`. The VAT number and invoice types can be missing. Then the
checks for standard and simplified invoices are both false.

### Certificates from a binary security token { #binary-security-token }

The `binarySecurityToken` of compliance and production credentials holds the certificate. ZATCA
encodes the DER bytes in Base64 twice, and that is the only form accepted: a token that you
decoded once, a PEM text, or a line break at the end is an error.

| The token | Error |
| --- | --- |
| Is not Base64 | [`binary_security_token`](errors.md#details), `invalid_base64` |
| Decodes to something that is not Base64 | [`binary_security_token`](errors.md#details), `invalid_nested_base64` |
| Does not hold an X.509 certificate | [`certificate`](errors.md#details) |

The error never shows the token. Reading a certificate does not check who issued it, whether it has
expired, or whether ZATCA revoked it. The key is checked when you create a signer or finish an
external signature.

### The public key of a certificate { #public-key }

Read it with `{{ name("public_key") }}` on the certificate. Use it to compare the certificate with the
key in your HSM or KMS, or to check signatures in another program. You get a `PublicKey`, which
writes three forms:

| Call | Form |
| --- | --- |
| `{{ name("to_spki_der") }}` | DER bytes (`SubjectPublicKeyInfo`) |
| `{{ name("to_spki_pem") }}` | The same as PEM text (`BEGIN PUBLIC KEY`) |
| `{{ name("to_sec1") }}` | The uncompressed point: the byte `04`, then X and Y. 65 bytes. |

{% if slug in ("rust", "python") %}Two `PublicKey` values with the same key are equal, so compare them with `==`.
{% elif slug == "c" %}To compare it with another key, load that one as a public key too, and compare their DER bytes.
{% else %}To compare it with another key, load that one as a `PublicKey` too, and compare the bytes of
`{{ name("to_spki_der") }}`. Two `PublicKey` objects are not equal, even when they hold the same key.
{% endif %}

If the certificate has a key that is not secp256k1, the kind that signs invoices, you get the
error [`unsupported_key`](errors.md#details). You can still read the rest of that certificate.

A [signed invoice](#signed-invoice-values) also has a public key. That one is not a `PublicKey` but
text: the DER form in Base64, copied from the certificate. The same key can be written in more than
one way there, so do not compare the text. Decode it, load it with `{{ name("from_spki_der") }}`, and
compare the keys.

## Calls

=== "Rust"

    Import `InvoiceSigner` and `SigningError` from `fatoora_core::invoice::sign`,
    and `hash_xml` from `fatoora_core::invoice`.

    ### Sign

    ```rust
    InvoiceSigner::new(certificate: Certificate, key: csr::SigningKey) -> Result<InvoiceSigner, SigningError>
    InvoiceSigner::from_pem(cert_pem: &str, key_pem: &str) -> Result<InvoiceSigner, SigningError>
    InvoiceSigner::from_der(cert_der: &[u8], key_der: &[u8]) -> Result<InvoiceSigner, SigningError>
    signer.certificate() -> &Certificate
    signer.sign_xml(xml: &str) -> Result<String, SigningError>
    invoice.sign(signer: &InvoiceSigner) -> Result<SignedInvoice, SigningError>
    hash_xml(xml: &str) -> Result<InvoiceHash, SigningError>
    ```

    ### Sign with an external key

    ```rust
    invoice.begin_signing(certificate: &Certificate) -> Result<PendingInvoiceSignature, SigningError>
    fatoora_core::invoice::xml::begin_signing(xml: &str, certificate: &Certificate) -> Result<PendingXmlSignature, SigningError>
    pending.prehash() -> &[u8; 32]
    pending.finish_der(signature: &[u8]) -> Result<SignedInvoice, SigningError> // String for XML
    pending.finish_raw(signature: &[u8]) -> Result<SignedInvoice, SigningError> // 64-byte r ‖ s
    ```

    `begin_signing` borrows the invoice. `finish_*` consumes the pending value, verifies the signature against the certificate's public key and returns the same output as software signing. See [HSM and KMS signing](../guides/external-signing.md) for what to sign.

    ### Certificates

    The type is in `fatoora_core::certificate`.

    ```rust
    Certificate::from_pem(pem: &str) -> Result<Certificate, CertificateError>
    Certificate::from_der(der: &[u8]) -> Result<Certificate, CertificateError>
    Certificate::from_binary_security_token(token: &str) -> Result<Certificate, CertificateError>
    credentials.certificate() -> Result<Certificate, CertificateError> // compliance or production
    cert.public_key() -> Result<PublicKey, CertificateError>
    cert.to_pem() -> String
    cert.to_der() -> Vec<u8>
    cert.subject() / issuer() / serial_number() -> &str
    cert.not_before() / not_after() -> DateTime<FixedOffset>
    cert.vat_number() -> Option<&VatId>
    cert.invoice_types() -> Option<&str> // flags such as "1100"
    cert.permits_standard_invoices() / permits_simplified_invoices() -> bool
    ```

    `hash_xml` returns the base64 SHA-256 invoice hash as an `InvoiceHash`, the value the next invoice carries as its previous invoice hash; use `as_str()` for the text.

    `invoice.sign` takes a `FinalizedInvoice` by value. `SignedInvoice::xml`, `qr_code`, `signature` and `public_key` return borrowed `&str`; `invoice_hash` returns `&InvoiceHash` and `uuid` returns `&InvoiceUuid` (call `.as_str()` for text); `zatca_key_signature` returns `Option<&str>`. `to_xml_base64` returns `String`; `hash` returns `Result<InvoiceHash, SigningError>`.

    Use `signed.signed_properties()` for `issuer()`, `serial()`, `cert_hash()` and `signed_props_hash()`, all borrowed `&str`, plus `invoice_hash() -> &InvoiceHash` and `signing_time() -> &InvoiceTimestamp`. The XAdES `SigningTime` element has no zone suffix; `signing_time().as_str()` returns the same clock value in canonical `YYYY-MM-DDTHH:MM:SSZ` form. Copy borrowed strings to retain them after dropping the invoice.

=== "Python"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.from_pem(cert_pem: str, key_pem: str)` | `InvoiceSigner` |
    | `InvoiceSigner.from_der(cert_der: bytes, key_der: bytes)` | `InvoiceSigner` |
    | `InvoiceSigner(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate` | `Certificate` (property) |
    | `signer.sign_xml(xml: str)` | `str` |
    | `finalized.sign(signer: InvoiceSigner)` | `SignedInvoice`; uses up the invoice |
    | `invoice.hash()` | `str`; recomputes the base64 invoice hash |
    | `hash_xml(xml: str)` | `str`; the same hash from XML text |
    | `finalized.begin_signing(certificate)` / `begin_signing_xml(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature`; the invoice stays usable |
    | `pending.prehash` | `bytes` (property), the 32 bytes to sign |
    | `pending.finish_der(signature: bytes)` / `finish_raw(signature: bytes)` | `SignedInvoice` / `str`; works once |
    | `Certificate.from_pem(pem: str)` / `from_der(der: bytes)` | `Certificate` |
    | `credentials.certificate` / `Certificate.from_binary_security_token(token: str)` | `Certificate` (property) / `Certificate` |
    | `certificate.public_key` | [`PublicKey`](#public-key) (property) |

    `Certificate` properties: `subject`, `issuer`, `serial_number` (`str`), `not_before` and `not_after` (aware UTC `datetime`), `vat_number` and `invoice_types` (`str | None`), `permits_standard_invoices` and `permits_simplified_invoices` (`bool`); `to_pem()` and `to_der()` are methods.

    `SignedInvoice` string properties are `xml`, `qr_code`, `invoice_hash` (the hash stored in the signature), `signature`, `public_key`, `issuer`, `serial`, `cert_hash` and `signed_props_hash`; `zatca_key_signature` is `str | None` and `signing_time` is a timezone-aware (UTC) `datetime`. `to_xml_base64()` and `hash()` are methods.

=== "JavaScript"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(certPem: string, keyPem: string)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(certDer: Uint8Array, keyDer: Uint8Array)` | `InvoiceSigner` |
    | `InvoiceSigner.create(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(xml: string)` | `string` |
    | `signer.sign(invoice: FinalizedInvoice)` | `SignedInvoice`; uses up the invoice |
    | `Xml.hash(xml: string)` | `string` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.prehash()` | `Uint8Array`, the 32 bytes to sign |
    | `pending.finishDer(signature)` / `finishRaw(signature)` | `SignedInvoice` / `string`; works once |
    | `Certificate.fromPem(pem: string)` / `fromDer(der: Uint8Array)` | `Certificate` |
    | `credentials.certificate()` / `Certificate.fromBinarySecurityToken(token: string)` | `Certificate` |
    | `certificate.publicKey()` | [`PublicKey`](#public-key) |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (RFC 3339 `string`), `vatNumber` and `invoiceTypes` (`string | null`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`boolean`); `toPem()` and `toDer()` are methods. Signing and `beginSigning` use the host clock for the certificate validity check.

    `SignedInvoice` string properties: `xml`, `qrCode`, `invoiceHash`, `hash`, `signature`, `publicKey`, `issuer`, `serial`, `certHash`, `signedPropsHash`, `signingTime`; `zatcaKeySignature` is a `string` or `null`. `toXmlBase64()` is a method returning `string`.

    `certificate.toDer()` returns `Bytes`; `toUint8Array()` copies it.

=== "C#"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.FromPem(string certPem, string keyPem)` | `InvoiceSigner` |
    | `InvoiceSigner.FromDer(byte[] certDer, byte[] keyDer)` | `InvoiceSigner` |
    | `InvoiceSigner.Create(Certificate certificate, SigningKey key)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.Certificate()` | `Certificate` |
    | `signer.SignXml(string xml)` | `string` |
    | `signer.Sign(FinalizedInvoice invoice)` | `SignedInvoice`; uses up the invoice |
    | `Xml.Hash(string xml)` | `string` |
    | `invoice.BeginSigning(certificate)` / `Xml.BeginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.Prehash()` | `byte[]`, the 32 bytes to sign |
    | `pending.FinishDer(byte[] signature)` / `FinishRaw(byte[] signature)` | `SignedInvoice` / `string`; works once |
    | `Certificate.FromPem(string pem)` / `FromDer(byte[] der)` | `Certificate` |
    | `credentials.Certificate()` / `Certificate.FromBinarySecurityToken(string token)` | `Certificate` |
    | `certificate.PublicKey()` | [`PublicKey`](#public-key). Dispose it. |

    `Certificate` properties: `Subject`, `Issuer`, `SerialNumber`, `NotBefore`, `NotAfter` (RFC 3339 `string`), `VatNumber` and `InvoiceTypes` (`string?`), `PermitsStandardInvoices` and `PermitsSimplifiedInvoices` (`bool`); `ToPem()` and `ToDer()` are methods.

    `SignedInvoice` string properties: `Xml`, `QrCode`, `InvoiceHash`, `Hash`, `Signature`, `PublicKey`, `Issuer`, `Serial`, `CertHash`, `SignedPropsHash`, `SigningTime`; `ZatcaKeySignature` is `string?`. `ToXmlBase64()` is a method that returns `string`.

    Dispose signers, keys, certificates, invoices, pending signatures and `Bytes`.
    `Bytes.ToArray()` copies the bytes into a `byte[]`.

=== "Kotlin"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(certPem: String, keyPem: String)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(certDer: ByteArray, keyDer: ByteArray)` | `InvoiceSigner` |
    | `InvoiceSigner.create(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(xml: String)` | `String` |
    | `signer.sign(invoice: FinalizedInvoice)` | `SignedInvoice`; uses up the invoice |
    | `Xml.hash(xml: String)` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.prehash()` | `ByteArray`, the 32 bytes to sign |
    | `pending.finishDer(signature: ByteArray)` / `finishRaw(...)` | `SignedInvoice` / `String`; works once |
    | `Certificate.fromPem(pem: String)` / `fromDer(der: ByteArray)` | `Certificate` |
    | `credentials.certificate()` / `Certificate.fromBinarySecurityToken(token: String)` | `Certificate` |
    | `certificate.publicKey()` | [`PublicKey`](#public-key). Close it. |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (RFC 3339 `String`), `vatNumber` and `invoiceTypes` (`String?`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`Boolean`); `toPem()` and `toDer()` are methods.

    `SignedInvoice` text properties: `xml`, `qrCode`, `invoiceHash`, `hash`, `signature`, `publicKey`, `issuer`, `serial`, `certHash`, `signedPropsHash`, `signingTime`, each a `String`; `zatcaKeySignature` is `String?`. `toXmlBase64()` returns `String`.

    Close signers, keys, certificates, invoices, pending signatures and `Bytes` with `use`.
    `Bytes.toByteArray()` copies the bytes into a `ByteArray`.

=== "Java"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(String certPem, String keyPem)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(byte[] certDer, byte[] keyDer)` | `InvoiceSigner` |
    | `InvoiceSigner.create(Certificate certificate, SigningKey key)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(String xml)` | `String` |
    | `signer.sign(FinalizedInvoice invoice)` | `SignedInvoice`; uses up the invoice |
    | `Xml.hash(String xml)` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.prehash()` | `byte[]`, the 32 bytes to sign |
    | `pending.finishDer(byte[])` / `finishRaw(byte[])` | `SignedInvoice` / `String`; works once |
    | `Certificate.fromPem(String)` / `fromDer(byte[])` | `Certificate`; getters such as `getVatNumber()` and `getPermitsSimplifiedInvoices()` |
    | `credentials.certificate()` / `Certificate.fromBinarySecurityToken(String token)` | `Certificate` |
    | `certificate.publicKey()` | [`PublicKey`](#public-key). Close it. |

    `SignedInvoice` text getters: `getXml()`, `toXmlBase64()`, `getQrCode()`, `getInvoiceHash()`, `getHash()`, `getSignature()`, `getPublicKey()`, `getIssuer()`, `getSerial()`, `getCertHash()`, `getSignedPropsHash()`, `getSigningTime()`. Each returns `String`. `getZatcaKeySignature()` returns a nullable `String`.

    Close signers, keys, certificates, invoices, pending signatures and `Bytes`.
    `Bytes.toByteArray()` copies the bytes into a `byte[]`.

=== "Dart"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(String certPem, String keyPem)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(List<int> certDer, List<int> keyDer)` | `InvoiceSigner` |
    | `InvoiceSigner(Certificate certificate, SigningKey key)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(String xml)` | `String` |
    | `signer.sign(FinalizedInvoice invoice)` | `SignedInvoice`; uses up the invoice |
    | `Xml.hash(String xml)` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `pending.prehash` | `Uint8List`, the 32 bytes to sign |
    | `pending.finishDer(signature)` / `finishRaw(signature)` | `SignedInvoice` / `String`; works once |
    | `Certificate.fromPem(String pem)` / `fromDer(List<int> der)` | `Certificate` |
    | `credentials.certificate()` / `Certificate.fromBinarySecurityToken(String token)` | `Certificate` |
    | `certificate.publicKey()` | [`PublicKey`](#public-key) |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (UTC `DateTime`), `vatNumber` and `invoiceTypes` (`String?`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`bool`); `toPem()` and `toDer()` are methods.

    `SignedInvoice` text properties: `xml`, `qrCode`, `hash`, `signedHash`, `signature`, `publicKey`, `issuer`, `serialNumber`, `certificateHash`, `signedPropertiesHash` and `signingTime`, each a `String`; `zatcaKeySignature` is `String?`. `signingTime` has no time zone in the XML, so it stays text. `hash` is calculated from the XML, and `signedHash` is the value stated in the signature. `toXmlBase64()` returns `String`.

    Call `dispose()` on signers, keys, certificates, invoices and pending signatures when you finish with them.

=== "C"

    ```c
    FatooraStatus fatoora_invoice_signer_from_pem(
        const char *cert_pem, const char *key_pem, FatooraInvoiceSigner **out,
        FatooraError **error);
    FatooraStatus fatoora_invoice_signer_from_der(
        const uint8_t *cert_der, size_t cert_der_len, const uint8_t *key_der, size_t key_der_len,
        FatooraInvoiceSigner **out, FatooraError **error);
    FatooraStatus fatoora_invoice_signer_new(
        const FatooraCertificate *certificate, const FatooraSigningKey *key,
        FatooraInvoiceSigner **out, FatooraError **error);
    FatooraStatus fatoora_invoice_signer_certificate(
        const FatooraInvoiceSigner *self, FatooraCertificate **out, FatooraError **error);
    FatooraStatus fatoora_certificate_from_der(
        const uint8_t *der, size_t der_len, FatooraCertificate **out, FatooraError **error);
    FatooraStatus fatoora_certificate_from_binary_security_token(
        const char *token, FatooraCertificate **out, FatooraError **error);
    FatooraStatus fatoora_compliance_csid_certificate(
        const FatooraComplianceCsid *self, FatooraCertificate **out, FatooraError **error);
    FatooraStatus fatoora_production_csid_certificate(
        const FatooraProductionCsid *self, FatooraCertificate **out, FatooraError **error);
    FatooraStatus fatoora_certificate_public_key(
        const FatooraCertificate *self, FatooraPublicKey **out, FatooraError **error);
    FatooraStatus fatoora_certificate_vat_number(
        const FatooraCertificate *self, char **out, FatooraError **error);
    FatooraStatus fatoora_xml_begin_signing(
        const char *xml, const FatooraCertificate *certificate, FatooraPendingXmlSignature **out,
        FatooraError **error);
    FatooraStatus fatoora_finalized_invoice_begin_signing(
        const FatooraFinalizedInvoice *self, const FatooraCertificate *certificate,
        FatooraPendingInvoiceSignature **out, FatooraError **error);
    FatooraStatus fatoora_pending_invoice_signature_prehash(
        const FatooraPendingInvoiceSignature *self, FatooraBytesView *out, FatooraError **error);
    FatooraStatus fatoora_pending_invoice_signature_finish_der(
        FatooraPendingInvoiceSignature *self, const uint8_t *signature, size_t signature_len,
        FatooraSignedInvoice **out, FatooraError **error);
    FatooraStatus fatoora_invoice_signer_sign(
        const FatooraInvoiceSigner *self, FatooraFinalizedInvoice *invoice,
        FatooraSignedInvoice **out, FatooraError **error);
    FatooraStatus fatoora_invoice_signer_sign_xml(
        const FatooraInvoiceSigner *self, const char *xml, char **out, FatooraError **error);
    FatooraStatus fatoora_xml_hash(const char *xml, char **out, FatooraError **error);
    ```

    Signing uses up the finalized invoice, but you still free it.

    The certificate also has `fatoora_certificate_from_pem`, `_to_pem`, `_to_der`, `_subject`,
    `_issuer`, `_serial_number`, `_not_before`, `_not_after`, `_invoice_types`,
    `_permits_standard_invoices` and `_permits_simplified_invoices`. For XML, the pending signature
    is a `FatooraPendingXmlSignature` with the same three steps, and finishing gives the signed text.
    `_finish_raw` takes a 64-byte signature.

    The prehash belongs to the pending signature, so use it before you free that. Free pending
    signatures whether or not you finished them.

    Read a signed invoice with these functions. Each takes the invoice, `char **out` and
    `FatooraError **error`:

    | Function | Text |
    | --- | --- |
    | `fatoora_signed_invoice_xml` | The signed XML |
    | `fatoora_signed_invoice_to_xml_base64` | The same XML in Base64 |
    | `fatoora_signed_invoice_qr_code` | The QR payload |
    | `fatoora_signed_invoice_invoice_hash` | The hash stored in the signature |
    | `fatoora_signed_invoice_hash` | The hash, calculated again |
    | `fatoora_signed_invoice_signature` | The signature |
    | `fatoora_signed_invoice_public_key` | The public key |
    | `fatoora_signed_invoice_zatca_key_signature` | ZATCA's signature of the key, or `NULL` |
    | `fatoora_signed_invoice_signed_props_hash` | The hash of the signed properties |
    | `fatoora_signed_invoice_cert_hash` | The hash of the certificate |
    | `fatoora_signed_invoice_signing_time` | The signing time |
    | `fatoora_signed_invoice_issuer`, `fatoora_signed_invoice_serial` | The certificate's issuer and serial number |

    Free text with `fatoora_string_free`.
