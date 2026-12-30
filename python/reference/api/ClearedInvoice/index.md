[All types](https://docs.fatoority.com/python/reference/api/)

# ClearedInvoice

Source: https://docs.fatoority.com/python/reference/api/ClearedInvoice/

The invoice that ZATCA returned for a clearance request, matched with the submitted one.

It has the same content, with a new signature and QR code. Give the buyer `xml`, not the XML you submitted. Matching does not check the new signature, and nothing here proves that the invoice comes from ZATCA.

## Properties

| Property | Description |
| --- | --- |
| `xml: str` | The exact XML that ZATCA returned. Store it without changes. |
| `uuid: str` | The UUID, the same as in the submitted invoice. |
| `invoice_hash: str` | The invoice hash of the returned XML, the same as of the submitted invoice. |
| `qr_code: str` | The QR code to print on the invoice, in Base64. |
| `signer_certificate: Certificate` | The certificate that is next to the new signature in the XML, to record who signed or to notice that the key changed. It is read and not checked: `verify_signature` says whether its key made the signature, and nothing says that it is ZATCA's. Compare `public_key_spki_der` of the certificates: the simulation signs with a P-256 key, for which `public_key` raises. Raises `ClearedInvoiceError` (`unsupported_signature`) if the XML does not have exactly one certificate that can be read. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.

### `verify_signature`

```python
verify_signature() -> None
```

Verify the new signature with the certificate inside the XML.

Success does not mean that the certificate is from ZATCA: its issuer, expiry and revocation are not checked. Raises `ClearedInvoiceError` if the signature is wrong (`invalid_signature`) or of a kind that cannot be checked (`unsupported_signature`). This always fails for an invoice from the developer sandbox, whose sample certificate does not belong to the signature.
