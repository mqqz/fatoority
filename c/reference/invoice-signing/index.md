# Invoice signing

Source: https://docs.fatoority.com/c/reference/invoice-signing/

For a walkthrough, see the [signing guide](https://docs.fatoority.com/c/guides/invoice-signing/). For a key in an HSM or
a cloud key service, see [HSM and KMS signing](https://docs.fatoority.com/c/guides/external-signing/).

## What each step does

| Step | Needs | Result |
| --- | --- | --- |
| Create a signer | A certificate and its secp256k1 private key in PKCS#8 format, without a password. Both as PEM text or both as DER bytes. | A signer you can use many times. A key that does not match the certificate is an error. |
| Sign an invoice | A finalized invoice | A signed invoice. You cannot use the finalized invoice after that. |
| Sign XML | Invoice XML as text | Signed XML. Everything outside the signature stays as it was. XML that is already signed can only be signed again with the same certificate. |
| Calculate the hash of XML | Invoice XML as text, signed or not | The [invoice hash](https://docs.fatoority.com/c/reference/invoice-hash/) in Base64, which the next invoice needs |

Signing fails when the certificate has expired or is not valid yet. It does not check that the
certificate is trusted, and it does not check the invoice against the business rules. For that,
[validate the signed XML](https://docs.fatoority.com/c/reference/invoice-validation/).

## Signed invoice values

| Value | Content |
| --- | --- |
| XML | The signed XML. Store it and send it unchanged. |
| QR code | The text to put in the QR image. See [QR codes](https://docs.fatoority.com/c/reference/qr/). |
| Invoice hash | The [invoice hash](https://docs.fatoority.com/c/reference/invoice-hash/) stored in the signed XML. The next invoice needs it. |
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
| Is not Base64 | [`binary_security_token`](https://docs.fatoority.com/c/reference/errors/#details), `invalid_base64` |
| Decodes to something that is not Base64 | [`binary_security_token`](https://docs.fatoority.com/c/reference/errors/#details), `invalid_nested_base64` |
| Does not hold an X.509 certificate | [`certificate`](https://docs.fatoority.com/c/reference/errors/#details) |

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

To compare it with another key, load that one as a public key too, and compare their DER bytes.

If the certificate has a key that is not secp256k1, the kind that signs invoices, you get the
error [`unsupported_key`](https://docs.fatoority.com/c/reference/errors/#details). You can still read the rest of that certificate.

A [signed invoice](https://docs.fatoority.com/c/reference/invoice-signing/#signed-invoice-values) also has a public key. That one is not a `PublicKey` but
text: the DER form in Base64, copied from the certificate. The same key can be written in more than
one way there, so do not compare the text. Decode it, load it with `from_spki_der`, and
compare the keys.

## The invoice hash

The next invoice of the device needs the hash of this one. [The invoice hash](https://docs.fatoority.com/c/reference/invoice-hash/) shows which call gives it
to you, and what changes it.

## Size limits

The library signs an invoice of up to about 2,000 lines. These are limits of the library,
not of ZATCA, and an invoice above one of them fails with an invalid-input error
of the details type [`invoice_too_large`](https://docs.fatoority.com/c/reference/errors/#details) that names the limit.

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

The details give the limit as `limit` and its value as `max`.
The limits for bytes, elements, depth, attributes and namespaces also hold when you read or check XML; there the
error is that of the function. [Validation](https://docs.fatoority.com/c/reference/invoice-validation/#limits) has more limits of its own.

## Signing at a time that you give

Signing reads the clock once. The certificate must be valid at that time, and it is the signing time
that the invoice states. By default it is the clock of the system.

To decide the time yourself, use the calls that end in `_at`: for signing with a key in memory and for
[an external key](https://docs.fatoority.com/c/guides/external-signing/). Use them when your application takes the time from another clock, such as its
database, so that signing and [the strict check](https://docs.fatoority.com/c/reference/invoice-validation/#issuance) agree, and in tests, where
the same time gives the same signed invoice.

The invoice states the time in UTC and whole seconds, whatever offset you give. The certificate is checked at
the exact time, with its fraction of a second. If it is not valid then, signing fails and nothing is signed.

## Calls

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
