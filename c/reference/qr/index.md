# QR payload

Source: https://docs.fatoority.com/c/reference/qr/

Signing puts the QR code into the invoice as text. Give that text to any QR library to
draw the image; [the guide](https://docs.fatoority.com/c/guides/qr/) shows how.

## What it contains

The text is Base64. Decoded, it is a list of numbered fields (TLV: tag, length, value).

| Tag | Field |
| --- | --- |
| 1 | Seller name |
| 2 | Seller VAT number |
| 3 | Issue time |
| 4 | Total with VAT |
| 5 | VAT total |
| 6 | Invoice hash |
| 7 | Signature |
| 8 | Public key |
| 9 | ZATCA's signature on the certificate; simplified invoices only |

A field can hold 255 bytes, and an Arabic letter takes two. The whole text can have 700
characters. A seller name that is too long makes signing fail.

## Simplified and standard invoices

The QR code of a simplified invoice is final when you sign. For a standard invoice, ZATCA
adds its own stamp during clearance, so print the QR code of the cleared invoice it returns.

## Read the text

`fatoora_signed_invoice_qr_code(invoice, &out, &error)` writes the text to `out`, a
`char *` you own. Release it with `fatoora_string_free(out)`.

## What is checked

Reading a signed invoice checks that the QR code matches the invoice and its signature.
A mismatch is an error; the code is never silently replaced.
The [ZATCA check](https://docs.fatoority.com/c/reference/invoice-validation/) also checks the exact format of the amounts.
