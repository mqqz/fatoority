# Invoice signing

Source: https://docs.fatoority.com/rust/reference/invoice-signing/

For a walkthrough, see the [signing guide](https://docs.fatoority.com/rust/guides/invoice-signing/). For a key in an HSM or
a cloud key service, see [HSM and KMS signing](https://docs.fatoority.com/rust/guides/external-signing/).

## What each step does

| Step | Needs | Result |
| --- | --- | --- |
| Create a signer | A certificate and its secp256k1 private key in PKCS#8 format, without a password. Both as PEM text or both as DER bytes. | A signer you can use many times. A key that does not match the certificate is an error. |
| Sign an invoice | A finalized invoice | A signed invoice. It takes the finalized invoice by value. |
| Sign XML | Invoice XML as text | Signed XML. Everything outside the signature stays as it was. XML that is already signed can only be signed again with the same certificate. |
| Calculate the hash of XML | Invoice XML as text, signed or not | The [invoice hash](https://docs.fatoority.com/rust/reference/invoice-hash/) in Base64, which the next invoice needs |

Signing fails when the certificate has expired or is not valid yet. It does not check that the
certificate is trusted, and it does not check the invoice against the business rules. For that,
[validate the signed XML](https://docs.fatoority.com/rust/reference/invoice-validation/).

## Signed invoice values

| Value | Content |
| --- | --- |
| XML | The signed XML. Store it and send it unchanged. |
| QR code | The text to put in the QR image. See [QR codes](https://docs.fatoority.com/rust/reference/qr/). |
| Invoice hash | The [invoice hash](https://docs.fatoority.com/rust/reference/invoice-hash/) stored in the signed XML. The next invoice needs it. |
| Calculated hash | The same hash, calculated again from the XML |
| Signature, public key | DER, as Base64 text |
| ZATCA key signature | ZATCA's signature of the public key. Not in every certificate. |
| Issuer, serial number | Who issued the certificate, and its number |
| Certificate hash, signed properties hash | Hashes inside the XAdES signature. They are not hashes of the invoice. |
| Signing time | When signing began, in UTC. It is not the issue time. XML that already states a signing time keeps it. |

A certificate gives you its subject, issuer, serial number, dates, VAT number, and the invoice
types it allows, such as `1100`. The VAT number and invoice types can be missing. Then the
checks for standard and simplified invoices are both false.

### Certificates from a binary security token

The `binarySecurityToken` of compliance and production credentials holds the certificate. ZATCA
encodes the DER bytes in Base64 twice, and that is the only form accepted: a token that you
decoded once, a PEM text, or a line break at the end is an error.

| The token | Error |
| --- | --- |
| Is not Base64 | [`binary_security_token`](https://docs.fatoority.com/rust/reference/errors/#details), `invalid_base64` |
| Decodes to something that is not Base64 | [`binary_security_token`](https://docs.fatoority.com/rust/reference/errors/#details), `invalid_nested_base64` |
| Does not hold an X.509 certificate | [`certificate`](https://docs.fatoority.com/rust/reference/errors/#details) |

The error never shows the token. Reading a certificate does not check who issued it, whether it has
expired, or whether ZATCA revoked it. The key is checked when you create a signer or finish an
external signature.

### The public key of a certificate

Read it with `public_key` on the certificate. Use it to compare the certificate with the
key in your HSM or KMS, or to check signatures in another program. You get a `PublicKey`, which
writes three forms:

| Call | Form |
| --- | --- |
| `to_spki_der` | DER bytes (`SubjectPublicKeyInfo`) |
| `to_spki_pem` | The same as PEM text (`BEGIN PUBLIC KEY`) |
| `to_sec1` | The uncompressed point: the byte `04`, then X and Y. 65 bytes. |

Two `PublicKey` values with the same key are equal, so compare them with `==`.

If the certificate has a key that is not secp256k1, the kind that signs invoices, you get the
error [`unsupported_key`](https://docs.fatoority.com/rust/reference/errors/#details). You can still read the rest of that certificate.

A [signed invoice](https://docs.fatoority.com/rust/reference/invoice-signing/#signed-invoice-values) also has a public key. That one is not a `PublicKey` but
text: the DER form in Base64, copied from the certificate. The same key can be written in more than
one way there, so do not compare the text. Decode it, load it with `from_spki_der`, and
compare the keys.

## The invoice hash

The next invoice of the device needs the hash of this one. [The invoice hash](https://docs.fatoority.com/rust/reference/invoice-hash/) shows which call gives it
to you, and what changes it.

## Size limits

The library signs an invoice of up to about 2,000 lines. These are limits of the library,
not of ZATCA, and an invoice above one of them fails with an invalid-input error
(`SigningError::TooLarge`, or `InvoiceXmlError::TooLarge` when you only write the XML) that names the limit.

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

`fatoora_core::invoice::xml::XmlLimit` names the limits, and `XmlLimit::Nodes.max()` gives the value.
The limits for bytes, elements, depth, attributes and namespaces also hold when you read or check XML; there the
error is that of the function. [Validation](https://docs.fatoority.com/rust/reference/invoice-validation/#limits) has more limits of its own.

## Signing at a time that you give

Signing reads the clock once. The certificate must be valid at that time, and it is the signing time
that the invoice states. By default it is the clock of the system.

To decide the time yourself, use the calls that end in `_at`: for signing with a key in memory and for
[an external key](https://docs.fatoority.com/rust/guides/external-signing/). Use them when your application takes the time from another clock, such as its
database, so that signing and [the strict check](https://docs.fatoority.com/rust/reference/invoice-validation/#issuance) agree, and in tests, where
the same time gives the same signed invoice.

The invoice states the time in UTC and whole seconds, whatever offset you give. The certificate is checked at
the exact time, with its fraction of a second. If it is not valid then, signing fails and nothing is signed.

## Calls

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

`begin_signing` borrows the invoice. `finish_*` consumes the pending value, verifies the signature against the certificate's public key and returns the same output as software signing. See [HSM and KMS signing](https://docs.fatoority.com/rust/guides/external-signing/) for what to sign.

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
