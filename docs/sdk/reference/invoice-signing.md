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
| Calculate the hash of XML | Invoice XML as text, signed or not | The [invoice hash](#invoice-hash) in Base64, which the next invoice needs |

Signing fails when the certificate has expired or is not valid yet. {% if slug == "javascript" %}It uses the clock of the computer or browser it runs on. {% endif %}It does not check that the
certificate is trusted, and it does not check the invoice against the business rules. For that,
[validate the signed XML](invoice-validation.md).

## Signed invoice values

| Value | Content |
| --- | --- |
| XML | The signed XML. Store it and send it unchanged. |
| QR code | The text to put in the QR image. See [QR codes](qr.md). |
| Invoice hash | The [invoice hash](#invoice-hash) stored in the signed XML. The next invoice needs it. |
| Calculated hash | The same hash, calculated again from the XML |
| Signature, public key | DER, as Base64 text |
| ZATCA key signature | ZATCA's signature of the public key. Not in every certificate. |
| Issuer, serial number | Who issued the certificate, and its number |
| Certificate hash, signed properties hash | Hashes inside the XAdES signature. They are not hashes of the invoice. |
| Signing time | When signing began, in UTC. It is not the issue time. XML that already states a signing time keeps it. |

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

{% set signed = {"python": "signed.invoice_hash", "javascript": "signed.invoiceHash", "csharp": "signed.InvoiceHash", "kotlin": "signed.invoiceHash", "java": "signed.getInvoiceHash()", "dart": "signed.invoiceHash", "rust": "signed.invoice_hash()", "c": "fatoora_signed_invoice_invoice_hash"}[slug] %}
{% set recomputed = "fatoora_signed_invoice_compute_invoice_hash" if slug == "c" else "signed." ~ name("compute_invoice_hash") ~ "()" %}
{% set unsigned = "fatoora_finalized_invoice_compute_invoice_hash" if slug == "c" else "invoice." ~ name("compute_invoice_hash") ~ "()" %}
{% set from_text = {"python": "compute_invoice_hash(xml)", "rust": "compute_invoice_hash(xml)", "c": "fatoora_xml_compute_invoice_hash"}.get(slug, "Xml." ~ name("compute_invoice_hash") ~ "(xml)") %}
{% set read_signed = {"python": "SignedInvoice.from_xml(xml)", "csharp": "SignedInvoice.FromXml(xml)", "rust": "SignedInvoice::from_xml(xml)", "c": "fatoora_signed_invoice_from_xml"}.get(slug, "SignedInvoice.fromXml(xml)") %}
## The invoice hash { #invoice-hash }

ZATCA identifies an invoice by its UUID and a hash of its content, and the next invoice of the device
carries that hash. It leaves out the signature and the QR code, so it is **not** a checksum of the XML file.
[Schemas and licenses](xml-and-schemas.md#the-invoice-hash) explains how it is made and what
changes it.

| You need | Use | What it guarantees |
| --- | --- | --- |
| The hash of a signed invoice, for the next invoice | `{{ signed }}` | Reads the stored value. It matched the content when the invoice was signed or read. |
| To calculate that hash again | `{{ recomputed }}` | Always the same value. It costs a full pass over the XML, so you rarely need it. |
| The hash of an invoice that is not signed yet | `{{ unsigned }}` | The hash that the signed invoice will have. For an invoice read from XML, it is the hash of the XML written again, not of your text. |
| The hash of XML text | `{{ from_text }}` | The hash of exactly this text, signed or not. It does not look at the signature or at the stored hash. |
| To check stored signed XML | `{{ read_signed }}` | Fails unless the signature, the stored hash and the QR code match the content. It does not prove that ZATCA trusts the certificate or accepted the invoice. |
| To notice that a stored file changed | Your own SHA-256 of the file | Never use it as the previous invoice hash. |

Pass the hash on exactly as you got it: do not decode it, encode it again or change it to
hexadecimal. {% if slug == "rust" %}`InvoiceHash::parse`{% else %}The builder{% endif %} accepts any text that is not blank, and a wrong format only shows up as `PIH_FORMAT` when
you [validate the invoice](invoice-validation.md). A [chain position](invoice-model.md#chain-position) refuses it at once. The first invoice of a device has a fixed previous hash of 88 characters instead of 44.

## Size limits { #size-limits }

The library signs an invoice of up to about 2,000 lines. These are limits of the library,
not of ZATCA, and an invoice above one of them fails with an invalid-input error
{% if slug == "rust" %}(`SigningError::TooLarge`, or `InvoiceXmlError::TooLarge` when you only write the XML){% else %}of the details type [`invoice_too_large`](errors.md#details){% endif %} that names the limit.

| Limit | Largest value | Reached by |
| --- | --- | --- |
| `nodes` | 100,000 nodes: the elements, texts and comments of the invoice, without its signature and QR code | About 2,075 lines of an invoice that the library builds. A line with more fields uses more nodes. |
| `bytes` | 8 MiB of XML | Far more lines than the node limit allows, or very long texts |
| `elements` | 100,000 elements | Only when you write the XML without signing it: signing reaches the node limit first |
| `depth` | 128 nested elements | Only XML that you pass in yourself |
| `attributes` | 200,000 attributes | Only XML that you pass in yourself |
| `element_attributes` | 256 attributes of one element | Only XML that you pass in yourself |
| `namespaces` | 1,500,000 namespaces in scope, counted again at each element | Only XML that you pass in yourself. With 10 namespaces, `elements` comes first; 250 namespaces leave room for about 5,700 elements. |

An element with several namespace declarations or prefixed attributes counts its namespaces once for each of
them, and a declaration longer than 100 bytes counts more than once.

{% if slug == "rust" %}`fatoora_core::invoice::xml::XmlLimit` names the limits, and `XmlLimit::Nodes.max()` gives the value.{% else %}The details give the limit as `limit` and its value as `max`.{% endif %}
The limits for bytes, elements, depth, attributes and namespaces also hold when you read or check XML; there the
error is that of the function. [Validation](invoice-validation.md#limits) has more limits of its own.

## Signing at a time that you give { #signing-time }

Signing reads the clock once. The certificate must be valid at that time, and it is the signing time
that the invoice states. By default it is the clock of the system{% if slug == "javascript" %}, which JavaScript passes in because WASM has none{% endif %}.

To decide the time yourself, use the calls that end in `{% if slug in ("rust", "python", "c", "cpp") %}_at{% else %}At{% endif %}`: for signing with a key in memory and for
[an external key](../guides/external-signing.md). Use them when your application takes the time from another clock, such as its
database, so that signing and [the check before issuing](invoice-validation.md) agree, and in tests, where
the same time gives the same signed invoice.

The invoice states the time in UTC and whole seconds, whatever offset you give. The certificate is checked at
the exact time, with its fraction of a second. If it is not valid then, signing fails and nothing is signed.

## Calls

=== "Rust"

    Import `InvoiceSigner` and `SigningError` from `fatoora_core::invoice::sign`,
    and `compute_invoice_hash` from `fatoora_core::invoice`.

    ### Sign

    ```rust
    InvoiceSigner::new(certificate: Certificate, key: csr::SigningKey) -> Result<InvoiceSigner, SigningError>
    InvoiceSigner::from_pem(cert_pem: &str, key_pem: &str) -> Result<InvoiceSigner, SigningError>
    InvoiceSigner::from_der(cert_der: &[u8], key_der: &[u8]) -> Result<InvoiceSigner, SigningError>
    signer.certificate() -> &Certificate
    signer.sign_xml(xml: &str) -> Result<String, SigningError>
    signer.sign_xml_at(xml: &str, at: Timestamp) -> Result<String, SigningError>
    invoice.sign(signer: &InvoiceSigner) -> Result<SignedInvoice, SigningError>
    invoice.sign_at(signer: &InvoiceSigner, at: Timestamp) -> Result<SignedInvoice, SigningError>
    compute_invoice_hash(xml: &str) -> Result<InvoiceHash, SigningError>
    invoice.compute_invoice_hash() -> Result<InvoiceHash, SigningError> // also on a signed invoice
    signed.invoice_hash() -> &InvoiceHash
    ```

    ### Sign with an external key

    ```rust
    invoice.begin_signing(certificate: &Certificate) -> Result<PendingInvoiceSignature, SigningError>
    fatoora_core::invoice::xml::begin_signing(xml: &str, certificate: &Certificate) -> Result<PendingXmlSignature, SigningError>
    invoice.begin_signing_at(certificate: &Certificate, at: Timestamp) -> Result<PendingInvoiceSignature, SigningError>
    fatoora_core::invoice::xml::begin_signing_at(xml: &str, certificate: &Certificate, at: Timestamp) -> Result<PendingXmlSignature, SigningError>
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
    cert.public_key_spki_der() -> Vec<u8> // any kind of key, to compare two certificates
    cert.to_pem() -> String
    cert.to_der() -> Vec<u8>
    cert.subject() / issuer() / serial_number() -> &str
    cert.not_before() / not_after() -> Timestamp
    cert.vat_number() -> Option<&VatId>
    cert.invoice_types() -> Option<&str> // flags such as "1100"
    cert.permits_standard_invoices() / permits_simplified_invoices() -> bool
    ```

    `invoice.sign` takes a `FinalizedInvoice` by value. `SignedInvoice::xml`, `qr_code`, `signature` and `public_key` return borrowed `&str`; `invoice_hash` returns `&InvoiceHash` and `uuid` returns `&InvoiceUuid` (call `.as_str()` for text); `zatca_key_signature` returns `Option<&str>`. `to_xml_base64` returns `String`.

    Use `signed.signed_properties()` for `issuer()`, `serial()`, `cert_hash()` and `signed_props_hash()`, all borrowed `&str`, plus `invoice_hash() -> &InvoiceHash` and `signing_time() -> Timestamp`. The XAdES `SigningTime` element is in UTC without a zone suffix; `signing_time().to_utc_string()` returns the same clock value as `YYYY-MM-DDTHH:MM:SSZ`. Copy borrowed strings to retain them after dropping the invoice.

=== "Python"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.from_pem(cert_pem: str, key_pem: str)` | `InvoiceSigner` |
    | `InvoiceSigner.from_der(cert_der: bytes, key_der: bytes)` | `InvoiceSigner` |
    | `InvoiceSigner(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate` | `Certificate` (property) |
    | `signer.sign_xml(xml: str)` | `str` |
    | `finalized.sign(signer: InvoiceSigner)` | `SignedInvoice`; uses up the invoice |
    | `invoice.compute_invoice_hash()` | `str`; on signed and unsigned invoices |
    | `compute_invoice_hash(xml: str)` | `str` |
    | `finalized.begin_signing(certificate)` / `begin_signing_xml(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature`; the invoice stays usable |
    | `finalized.sign_at(signer, signing_time)` / `signer.sign_xml_at(xml, signing_time)` | As `sign` and `sign_xml`, [at a time that you give](#signing-time): an aware `datetime` or RFC 3339 text |
    | `finalized.begin_signing_at(certificate, signing_time)` / `begin_signing_xml_at(xml, certificate, signing_time)` | As `begin_signing` and `begin_signing_xml`, at a time that you give |
    | `pending.prehash` | `bytes` (property), the 32 bytes to sign |
    | `pending.finish_der(signature: bytes)` / `finish_raw(signature: bytes)` | `SignedInvoice` / `str`; works once |
    | `Certificate.from_pem(pem: str)` / `from_der(der: bytes)` | `Certificate` |
    | `credentials.certificate` / `Certificate.from_binary_security_token(token: str)` | `Certificate` (property) / `Certificate` |
    | `certificate.public_key` | [`PublicKey`](#public-key) (property) |
    | `certificate.public_key_spki_der` | `bytes` (property): the key of any kind, to compare two certificates |

    `Certificate` properties: `subject`, `issuer`, `serial_number` (`str`), `not_before` and `not_after` (aware UTC `datetime`), `vat_number` and `invoice_types` (`str | None`), `permits_standard_invoices` and `permits_simplified_invoices` (`bool`); `to_pem()` and `to_der()` are methods.

    `SignedInvoice` string properties are `xml`, `qr_code`, `invoice_hash`, `signature`, `public_key`, `issuer`, `serial`, `cert_hash` and `signed_props_hash`; `zatca_key_signature` is `str | None` and `signing_time` is a timezone-aware (UTC) `datetime`. `to_xml_base64()` and `compute_invoice_hash()` are methods.

=== "JavaScript"

    | Call | Return |
    | --- | --- |
    | `InvoiceSigner.fromPem(certPem: string, keyPem: string)` | `InvoiceSigner` |
    | `InvoiceSigner.fromDer(certDer: Uint8Array, keyDer: Uint8Array)` | `InvoiceSigner` |
    | `InvoiceSigner.create(certificate: Certificate, key: SigningKey)` | `InvoiceSigner`; rejects a mismatched key |
    | `signer.certificate()` | `Certificate` |
    | `signer.signXml(xml: string)` | `string` |
    | `signer.sign(invoice: FinalizedInvoice)` | `SignedInvoice`; uses up the invoice |
    | `Xml.computeInvoiceHash(xml: string)` / `invoice.computeInvoiceHash()` | `string` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `signer.signAt(invoice, signingTime)` / `signer.signXmlAt(xml, signingTime)` | As `sign` and `signXml`, [at a time that you give](#signing-time) |
    | `invoice.beginSigningAt(certificate, signingTime)` / `Xml.beginSigningAt(xml, certificate, signingTime)` | As `beginSigning`, at a time that you give |
    | `pending.prehash()` | `Uint8Array`, the 32 bytes to sign |
    | `pending.finishDer(signature)` / `finishRaw(signature)` | `SignedInvoice` / `string`; works once |
    | `Certificate.fromPem(pem: string)` / `fromDer(der: Uint8Array)` | `Certificate` |
    | `credentials.certificate()` / `Certificate.fromBinarySecurityToken(token: string)` | `Certificate` |
    | `certificate.publicKey()` | [`PublicKey`](#public-key) |
    | `certificate.publicKeySpkiDer()` | The key of any kind as bytes, to compare two certificates |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (RFC 3339 `string`), `vatNumber` and `invoiceTypes` (`string | null`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`boolean`); `toPem()` and `toDer()` are methods. Signing and `beginSigning` use the host clock for the certificate validity check.

    `SignedInvoice` string properties: `xml`, `qrCode`, `invoiceHash`, `signature`, `publicKey`, `issuer`, `serial`, `certHash`, `signedPropsHash`, `signingTime`; `zatcaKeySignature` is a `string` or `null`. `toXmlBase64()` is a method returning `string`.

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
    | `Xml.ComputeInvoiceHash(string xml)` / `invoice.ComputeInvoiceHash()` | `string` |
    | `invoice.BeginSigning(certificate)` / `Xml.BeginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `signer.SignAt(invoice, signingTime)` / `signer.SignXmlAt(xml, signingTime)` | As `Sign` and `SignXml`, [at a time that you give](#signing-time): a `DateTimeOffset` |
    | `invoice.BeginSigningAt(certificate, signingTime)` / `Xml.BeginSigningAt(xml, certificate, signingTime)` | As `BeginSigning`, at a time that you give |
    | `pending.Prehash()` | `byte[]`, the 32 bytes to sign |
    | `pending.FinishDer(byte[] signature)` / `FinishRaw(byte[] signature)` | `SignedInvoice` / `string`; works once |
    | `Certificate.FromPem(string pem)` / `FromDer(byte[] der)` | `Certificate` |
    | `credentials.Certificate()` / `Certificate.FromBinarySecurityToken(string token)` | `Certificate` |
    | `certificate.PublicKey()` | [`PublicKey`](#public-key). Dispose it. |
    | `certificate.PublicKeySpkiDer()` | `Bytes`: the key of any kind, to compare two certificates. Dispose it. |

    `Certificate` properties: `Subject`, `Issuer`, `SerialNumber`, `NotBefore`, `NotAfter` (RFC 3339 `string`), `VatNumber` and `InvoiceTypes` (`string?`), `PermitsStandardInvoices` and `PermitsSimplifiedInvoices` (`bool`); `ToPem()` and `ToDer()` are methods.

    `SignedInvoice` string properties: `Xml`, `QrCode`, `InvoiceHash`, `Signature`, `PublicKey`, `Issuer`, `Serial`, `CertHash`, `SignedPropsHash`, `SigningTime`; `ZatcaKeySignature` is `string?`. `ToXmlBase64()` is a method that returns `string`.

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
    | `Xml.computeInvoiceHash(xml: String)` / `invoice.computeInvoiceHash()` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `signer.signAt(invoice, signingTime)` / `signer.signXmlAt(xml, signingTime)` | As `sign` and `signXml`, [at a time that you give](#signing-time) |
    | `invoice.beginSigningAt(certificate, signingTime)` / `Xml.beginSigningAt(xml, certificate, signingTime)` | As `beginSigning`, at a time that you give |
    | `pending.prehash()` | `ByteArray`, the 32 bytes to sign |
    | `pending.finishDer(signature: ByteArray)` / `finishRaw(...)` | `SignedInvoice` / `String`; works once |
    | `Certificate.fromPem(pem: String)` / `fromDer(der: ByteArray)` | `Certificate` |
    | `credentials.certificate()` / `Certificate.fromBinarySecurityToken(token: String)` | `Certificate` |
    | `certificate.publicKey()` | [`PublicKey`](#public-key). Close it. |
    | `certificate.publicKeySpkiDer()` | `Bytes`: the key of any kind, to compare two certificates. Close it. |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (RFC 3339 `String`), `vatNumber` and `invoiceTypes` (`String?`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`Boolean`); `toPem()` and `toDer()` are methods.

    `SignedInvoice` text properties: `xml`, `qrCode`, `invoiceHash`, `signature`, `publicKey`, `issuer`, `serial`, `certHash`, `signedPropsHash`, `signingTime`, each a `String`; `zatcaKeySignature` is `String?`. `toXmlBase64()` returns `String`.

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
    | `Xml.computeInvoiceHash(String xml)` / `invoice.computeInvoiceHash()` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `signer.signAt(invoice, signingTime)` / `signer.signXmlAt(xml, signingTime)` | As `sign` and `signXml`, [at a time that you give](#signing-time) |
    | `invoice.beginSigningAt(certificate, signingTime)` / `Xml.beginSigningAt(xml, certificate, signingTime)` | As `beginSigning`, at a time that you give |
    | `pending.prehash()` | `byte[]`, the 32 bytes to sign |
    | `pending.finishDer(byte[])` / `finishRaw(byte[])` | `SignedInvoice` / `String`; works once |
    | `Certificate.fromPem(String)` / `fromDer(byte[])` | `Certificate`; getters such as `getVatNumber()` and `getPermitsSimplifiedInvoices()` |
    | `credentials.certificate()` / `Certificate.fromBinarySecurityToken(String token)` | `Certificate` |
    | `certificate.publicKey()` | [`PublicKey`](#public-key). Close it. |
    | `certificate.publicKeySpkiDer()` | `Bytes`: the key of any kind, to compare two certificates. Close it. |

    `SignedInvoice` text getters: `getXml()`, `toXmlBase64()`, `getQrCode()`, `getInvoiceHash()`, `getSignature()`, `getPublicKey()`, `getIssuer()`, `getSerial()`, `getCertHash()`, `getSignedPropsHash()`, `getSigningTime()`. Each returns `String`. `getZatcaKeySignature()` returns a nullable `String`.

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
    | `Xml.computeInvoiceHash(String xml)` / `invoice.computeInvoiceHash()` | `String` |
    | `invoice.beginSigning(certificate)` / `Xml.beginSigning(xml, certificate)` | `PendingInvoiceSignature` / `PendingXmlSignature` |
    | `signer.signAt(invoice, signingTime)` / `signer.signXmlAt(xml, signingTime)` | As `sign` and `signXml`, [at a time that you give](#signing-time) |
    | `invoice.beginSigningAt(certificate, signingTime)` / `Xml.beginSigningAt(xml, certificate, signingTime)` | As `beginSigning`, at a time that you give |
    | `pending.prehash` | `Uint8List`, the 32 bytes to sign |
    | `pending.finishDer(signature)` / `finishRaw(signature)` | `SignedInvoice` / `String`; works once |
    | `Certificate.fromPem(String pem)` / `fromDer(List<int> der)` | `Certificate` |
    | `credentials.certificate()` / `Certificate.fromBinarySecurityToken(String token)` | `Certificate` |
    | `certificate.publicKey()` | [`PublicKey`](#public-key) |
    | `certificate.publicKeySpkiDer()` | The key of any kind as bytes, to compare two certificates |

    `Certificate` properties: `subject`, `issuer`, `serialNumber`, `notBefore`, `notAfter` (UTC `DateTime`), `vatNumber` and `invoiceTypes` (`String?`), `permitsStandardInvoices` and `permitsSimplifiedInvoices` (`bool`); `toPem()` and `toDer()` are methods.

    `SignedInvoice` text properties: `xml`, `qrCode`, `invoiceHash`, `signature`, `publicKey`, `issuer`, `serialNumber`, `certificateHash`, `signedPropertiesHash` and `signingTime`, each a `String`; `zatcaKeySignature` is `String?`. `signingTime` has no time zone in the XML, so it stays text. `toXmlBase64()` returns `String`.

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
    FatooraStatus fatoora_certificate_public_key_spki_der(
        const FatooraCertificate *self, FatooraBytes **out, FatooraError **error);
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
    /* At a time that you give, as RFC 3339 text. There are also fatoora_invoice_signer_sign_at,
       fatoora_xml_begin_signing_at and fatoora_finalized_invoice_begin_signing_at, with
       signing_time before out. */
    FatooraStatus fatoora_invoice_signer_sign_xml_at(
        const FatooraInvoiceSigner *self, const char *xml, const char *signing_time, char **out,
        FatooraError **error);
    FatooraStatus fatoora_xml_compute_invoice_hash(
        const char *xml, char **out, FatooraError **error);
    FatooraStatus fatoora_finalized_invoice_compute_invoice_hash(
        const FatooraFinalizedInvoice *self, char **out, FatooraError **error);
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
    | `fatoora_signed_invoice_invoice_hash` | The invoice hash stored in the signed XML |
    | `fatoora_signed_invoice_compute_invoice_hash` | The invoice hash, calculated again |
    | `fatoora_signed_invoice_signature` | The signature |
    | `fatoora_signed_invoice_public_key` | The public key |
    | `fatoora_signed_invoice_zatca_key_signature` | ZATCA's signature of the key, or `NULL` |
    | `fatoora_signed_invoice_signed_props_hash` | The hash of the signed properties |
    | `fatoora_signed_invoice_cert_hash` | The hash of the certificate |
    | `fatoora_signed_invoice_signing_time` | The signing time |
    | `fatoora_signed_invoice_issuer`, `fatoora_signed_invoice_serial` | The certificate's issuer and serial number |

    Free text with `fatoora_string_free`.
