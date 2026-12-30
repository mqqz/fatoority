# The invoice hash

Source: https://docs.fatoority.com/c/reference/invoice-hash/

ZATCA identifies an invoice by its UUID and a hash of its content, and the next invoice of the device carries that hash
as its previous invoice hash. It leaves out the signature and the QR code, so it is **not** a checksum of the XML file.

## Get it

| You need | Use | What it guarantees |
| --- | --- | --- |
| The hash of a signed invoice, for the next invoice | `fatoora_signed_invoice_invoice_hash` | Reads the stored value. It matched the content when the invoice was signed or read. |
| To calculate that hash again | `fatoora_signed_invoice_compute_invoice_hash` | Always the same value. It costs a full pass over the XML, so you rarely need it. |
| The hash of an invoice that is not signed yet | `fatoora_finalized_invoice_compute_invoice_hash` | The hash that the signed invoice will have. For an invoice read from XML, it is the hash of the XML written again, not of your text. |
| The hash of XML text | `fatoora_xml_compute_invoice_hash` | The hash of exactly this text, signed or not. It does not look at the signature or at the stored hash. |
| To check stored signed XML | `fatoora_signed_invoice_from_xml` | Fails unless the signature, the stored hash and the QR code match the content. It does not prove that ZATCA trusts the certificate or accepted the invoice. |

To notice that a stored file changed, keep your own SHA-256 of the file. Never use that as the previous invoice hash.

## Pass it to the next invoice

The previous invoice hash is always the hash of the invoice that you issued just before, standard or simplified, even if
ZATCA rejected it. You do not have to wait for clearance, because clearance does not change the hash.

Pass the hash on exactly as you got it: do not decode it, encode it again or change it to hexadecimal.
A [chain position](https://docs.fatoority.com/c/reference/invoice-model/#chain-position) refuses a wrong format at once. The builder alone accepts any text that is
not blank, and the wrong format only shows up as `PIH_FORMAT` when you [validate the invoice](https://docs.fatoority.com/c/reference/invoice-validation/).

The first invoice of a device has no predecessor. Its previous hash is a fixed value,
`NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==`. It is
the Base64 of the SHA-256 of `0` written in hexadecimal, so it has 88 characters. Every other hash is
the Base64 of 32 bytes and has 44.

## How it is made

1. Leave out three parts: `ext:UBLExtensions`, which holds the signature, `cac:Signature`, and the
   `cac:AdditionalDocumentReference` with the ID `QR`.
2. Bring the rest into a standard form (C14N 1.1).
3. Take its SHA-256, and write the 32 bytes in Base64.

| What happens to the XML | Does the hash change? |
| --- | --- |
| It is signed, or signed again | No |
| The QR code is added or replaced | No |
| ZATCA clears it and adds its own stamp and QR code | No |
| It is reformatted or indented | Yes, and the signature is no longer valid |
| Any other field changes, such as the ID, the UUID, the time or the previous hash | Yes |
| You build the invoice again with a new ID, UUID or time | Yes, it is a new invoice |

So two files with different signatures can have the same hash. Do not rely on that when you store an
invoice: keep signed XML exactly as it is.
