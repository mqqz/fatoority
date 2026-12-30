# Cleared invoices

Source: https://docs.fatoority.com/c/reference/cleared-invoices/

ZATCA sends a cleared invoice back with its own signature and QR code. Check that it is the invoice you sent, before
you give it to the buyer.

## Match it with your invoice

```c
/* Sets *xml to the cleared XML, which is the invoice to give the buyer. NULL means that ZATCA
   accepted the invoice, but did not return it. Look for the cleared invoice in an earlier
   response. Do not give the buyer the XML you sent.
   Free *xml with fatoora_string_free. */
FatooraStatus clear_invoice(const FatooraZatcaClient *client, const FatooraSignedInvoice *invoice,
                            const FatooraProductionCsid *credentials, char **xml, FatooraError **error) {
    FatooraValidationResponse *response = NULL;
    FatooraStatus status = fatoora_zatca_client_clear_standard_invoice(
        client, invoice, credentials, "en", &response, error);
    FatooraClearedInvoice *cleared = NULL;
    *xml = NULL;
    if (status == FATOORA_OK)
        status = fatoora_validation_response_match_cleared_invoice(response, invoice, &cleared, error);
    if (status == FATOORA_OK && cleared) status = fatoora_cleared_invoice_xml(cleared, xml, error);
    fatoora_cleared_invoice_free(cleared);
    fatoora_validation_response_free(response);
    return status;
}
```

You get the exact XML that ZATCA returned, with its UUID, invoice hash and QR code. **Store this XML
without changes, and print this QR code.**

`fatoora_validation_response_match_cleared_invoice` works for a [stored response](https://docs.fatoority.com/c/reference/stored-responses/) too. It checks these things, in this order:

1. The response belongs to a clearance request, and ZATCA accepted the invoice or already had it.
2. If the response has an invoice, it is Base64 of readable XML. If it has none, you get `FATOORA_OK` with `NULL`, and the other checks are left out.
3. It has your UUID, invoice number, issue time, counter, seller and buyer.
4. It has your [invoice hash](https://docs.fatoority.com/c/reference/invoice-hash/), calculated again. So nothing else in the content changed either.
5. It has a signature that your key did not make, and a QR code with the values of the invoice, that hash and
   that signature.

To read its data, parse the XML as a finalized invoice. Parsing it as a signed invoice fails, because
that is for invoices with a taxpayer's signature.

The cleared invoice has:

`fatoora_validation_response_match_cleared_invoice` takes the submitted `FatooraSignedInvoice` and writes a
`FatooraClearedInvoice`. It is yours: free it with
`fatoora_cleared_invoice_free`. It stays valid after you free the response. Its functions use
the prefix `fatoora_cleared_invoice_`:

| Suffix | Output |
| --- | --- |
| `xml`, `uuid`, `invoice_hash`, `qr_code` | `char **out` |
| `verify_signature` | None. It takes only `self` and `error`. |
| `signer_certificate` | `FatooraCertificate **out` that you free: see [who signed](https://docs.fatoority.com/c/reference/cleared-invoices/#cleared-invoice-signer) |

## If there is no usable invoice

First store the response, so that you still have it after an error.

**ZATCA can accept an invoice without returning it.** You then get `FATOORA_OK` with `NULL` and no error. Look for an earlier
response with the invoice. If there is none, you can send the same signed XML once more, within 24 hours of the
first time. If that does not return it either, ask ZATCA. Do not give the buyer the XML you sent.

If ZATCA did not accept the invoice, the error is the same as from
`fatoora_validation_response_ensure_accepted`. Any other error is `FATOORA_PARSE` with the type [`api_cleared_invoice`](https://docs.fatoority.com/c/reference/errors/#details) and a `reason`:

| Reason | Meaning | What to do |
| --- | --- | --- |
| `not_clearance` | The response is for a report or a compliance check | Fix your code |
| `unreadable_response` | ZATCA says that it already has the invoice (HTTP 208), but the body of the response cannot be read. The invoice may have been in it. | Keep the response, and do the same as for a response without the invoice |
| `invalid_base64`, `invalid_text`, `invalid_xml` | The invoice cannot be read | Keep the response and ask ZATCA |
| `field_mismatch`, `invoice_hash_mismatch` | It is another invoice, or it was changed. For `field_mismatch`, `field` is `uuid`, `id`, `issue_date_time`, `invoice_counter`, `seller` or `buyer`. For `invoice_hash_mismatch` it is null, because the difference is somewhere else. | Check that you passed the invoice that belongs to this response |
| `missing_signature`, `missing_qr_code`, `invalid_qr_code` | The new signature or QR code is missing or wrong | Do not give it to the buyer. Keep the response and ask ZATCA. |

**None of these means that ZATCA rejected the invoice**, so do not issue it again as a new one.

## Check the new signature

Matching only checks that the new signature is not made with your key. To check the signature itself, call
`fatoora_cleared_invoice_verify_signature`. It fails with a
`reason`:

- `invalid_signature`: the signature, the certificate, the QR code and the invoice do not belong together.
- `unsupported_signature`: this version cannot check this kind of signature, for example when there are two. The signature can still be good.

**In the sandbox this always fails**

The sandbox puts a sample certificate in the invoice that does not belong to its signature, so you
get `invalid_signature`. Only check the signature in simulation and production.

## Who signed

`fatoora_cleared_invoice_signer_certificate` gives the certificate that is next to the new
signature in the XML. Use it to record who signed, or to notice that ZATCA signs with another key
than before. It is read and not checked: checking the signature says whether its key made the
signature, and nothing says that the certificate is ZATCA's.

To compare two certificates, compare `fatoora_certificate_public_key_spki_der`, the bytes of the key. It
works for every kind of key. The simulation signs with a P-256 key, for which
`public_key` on the certificate is an error, because the library only signs with secp256k1.

It fails with `unsupported_signature` if the XML does not have exactly one certificate that can
be read.

## What these checks do not prove

- That the certificate is ZATCA's. The library checks no issuer, expiry or revocation, because we know of
  no published certificate to compare with. Anyone can sign an invoice with a certificate of their own.
- That the response came from ZATCA. That depends on the `https` connection, and later on how you
  protect your storage.

## What we could not confirm

That production signs in the same way. We checked this with responses from the sandbox and the
simulation environment. [What we found](https://docs.fatoority.com/development/cleared-invoice-evidence/) has all the sources.
