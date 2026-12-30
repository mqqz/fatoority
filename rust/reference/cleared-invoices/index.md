# Cleared invoices

Source: https://docs.fatoority.com/rust/reference/cleared-invoices/

ZATCA sends a cleared invoice back with its own signature and QR code. Check that it is the invoice you sent, before
you give it to the buyer.

## Match it with your invoice

```rust
/// Returns the cleared XML, which is the invoice to give the buyer.
/// `None` means that ZATCA accepted the invoice, but did not return it.
/// Look for the cleared invoice in an earlier response. Do not give the
/// buyer the XML you sent.
pub async fn clear(
    client: &ZatcaClient,
    invoice: &SignedInvoice,
    credentials: &ProductionCsid,
) -> Result<Option<String>, ZatcaError> {
    let response = client
        .clear_standard_invoice(invoice, credentials, Some("en"))
        .await?;
    Ok(response.match_cleared_invoice(invoice)?.map(ClearedInvoice::into_xml))
}
```

You get the exact XML that ZATCA returned, with its UUID, invoice hash and QR code. **Store this XML
without changes, and print this QR code.**

`match_cleared_invoice` works for a [stored response](https://docs.fatoority.com/rust/reference/stored-responses/) too. It checks these things, in this order:

1. The response belongs to a clearance request, and ZATCA accepted the invoice or already had it.
2. If the response has an invoice, it is Base64 of readable XML. If it has none, you get `None`, and the other checks are left out.
3. It has your UUID, invoice number, issue time, counter, seller and buyer.
4. It has your [invoice hash](https://docs.fatoority.com/rust/reference/invoice-hash/), calculated again. So nothing else in the content changed either.
5. It has a signature that your key did not make, and a QR code with the values of the invoice, that hash and
   that signature.

To read its data, parse the XML as a finalized invoice. Parsing it as a signed invoice fails, because
that is for invoices with a taxpayer's signature.

The cleared invoice has:

| Method | Returns |
| --- | --- |
| `cleared.xml()` / `into_xml()` | `&str` / `String` |
| `cleared.uuid()` / `invoice_hash()` / `qr_code()` | `&InvoiceUuid` / `&InvoiceHash` / `&str` |
| `cleared.verify_signature()` | `Result<(), ZatcaError>` |
| `cleared.signer_certificate()` | `Result<Certificate, ZatcaError>`: see [who signed](https://docs.fatoority.com/rust/reference/cleared-invoices/#cleared-invoice-signer) |

## If there is no usable invoice

First store the response, so that you still have it after an error.

**ZATCA can accept an invoice without returning it.** You then get `None` and no error. Look for an earlier
response with the invoice. If there is none, you can send the same signed XML once more, within 24 hours of the
first time. If that does not return it either, ask ZATCA. Do not give the buyer the XML you sent.

If ZATCA did not accept the invoice, the error is the same as from
`ensure_accepted`. Any other error is `ZatcaError::ClearedInvoice` with a `ClearedInvoiceProblem`:

| Problem | Meaning | What to do |
| --- | --- | --- |
| `NotClearance` | The response is for a report or a compliance check | Fix your code |
| `UnreadableResponse` | ZATCA says that it already has the invoice (HTTP 208), but the body of the response cannot be read. The invoice may have been in it. | Keep the response, and do the same as for a response without the invoice |
| `InvalidBase64`, `InvalidText`, `InvalidXml` | The invoice cannot be read | Keep the response and ask ZATCA |
| `FieldMismatch`, `InvoiceHashMismatch` | It is another invoice, or it was changed. `FieldMismatch` has the field. | Check that you passed the invoice that belongs to this response |
| `MissingSignature`, `MissingQrCode`, `InvalidQrCode` | The new signature or QR code is missing or wrong | Do not give it to the buyer. Keep the response and ask ZATCA. |

**None of these means that ZATCA rejected the invoice**, so do not issue it again as a new one.

## Check the new signature

Matching only checks that the new signature is not made with your key. To check the signature itself, call
`verify_signature`. It fails with a
problem:

- `InvalidSignature`: the signature, the certificate, the QR code and the invoice do not belong together.
- `UnsupportedSignature`: this version cannot check this kind of signature, for example when there are two. The signature can still be good.

**In the sandbox this always fails**

The sandbox puts a sample certificate in the invoice that does not belong to its signature, so you
get `InvalidSignature`. Only check the signature in simulation and production.

## Who signed

`signer_certificate` gives the certificate that is next to the new
signature in the XML. Use it to record who signed, or to notice that ZATCA signs with another key
than before. It is read and not checked: checking the signature says whether its key made the
signature, and nothing says that the certificate is ZATCA's.

To compare two certificates, compare `public_key_spki_der`, the bytes of the key. It
works for every kind of key. The simulation signs with a P-256 key, for which
`public_key` on the certificate is an error, because the library only signs with secp256k1.

It fails with `UnsupportedSignature` if the XML does not have exactly one certificate that can
be read.

## What these checks do not prove

- That the certificate is ZATCA's. The library checks no issuer, expiry or revocation, because we know of
  no published certificate to compare with. Anyone can sign an invoice with a certificate of their own.
- That the response came from ZATCA. That depends on the `https` connection, and later on how you
  protect your storage.

## What we could not confirm

That production signs in the same way. We checked this with responses from the sandbox and the
simulation environment. [What we found](https://docs.fatoority.com/development/cleared-invoice-evidence/) has all the sources.
