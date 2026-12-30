# Upgrade from 0.7 to 0.8

Source: https://docs.fatoority.com/c/upgrading/0.8/

Take the headers, `fatoora.c` and the library from the 0.8.0
[release](https://github.com/mqqz/fatoority/releases).

0.8 can sign with a key in [an HSM or a cloud key service](https://docs.fatoority.com/c/guides/external-signing/).
Four changes can affect your code.

## The signer returns a certificate

The signer now gives you a `FatooraCertificate`, which you can save as before. You can also read its
dates, VAT number and invoice types.

Replace `fatoora_invoice_signer_certificate_pem` and `fatoora_invoice_signer_certificate_der`:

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

## A wrong key fails earlier

A private key that does not belong to the certificate is now an error when you create the
signer. In 0.7 it was an error when you signed the first invoice.

## An expired certificate cannot sign

Signing now fails when the certificate has expired or is not valid yet. ZATCA rejects such
invoices anyway. The check uses today's date, not the date of the invoice.

If your tests sign with an expired certificate, they need a new one.

## A duplicate is no longer an error

When you send an invoice again, ZATCA answers with HTTP 409 for reporting and HTTP 208 for
clearance. In 0.7, the 409 was an error. Now both give you a response with the outcome
`FATOORA_OUTCOME_DUPLICATE`, and `fatoora_validation_response_ensure_accepted` passes.

If you caught that error, check the outcome instead.
A `switch` over every outcome needs the new value.
See [Sending an invoice again](https://docs.fatoority.com/c/reference/send-again/).

When you request credentials, HTTP 429 is now an API error instead of a parse error, and you can
try again after it and after HTTP 5xx.

## New

- [Sign with an HSM or a cloud key service](https://docs.fatoority.com/c/guides/external-signing/), for invoices and for
  the CSR.
- Read a certificate from PEM or DER, with its subject, issuer, serial number, dates, VAT number
  and invoice types.
- Create a signer from a certificate and a key.
- See if you can send the same invoice again after an error:
`transient` in the [error details](https://docs.fatoority.com/c/reference/errors/#details).
- The error for a wrong CSR property says which `field` it is.
