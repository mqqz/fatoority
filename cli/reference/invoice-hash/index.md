# The invoice hash

Source: https://docs.fatoority.com/cli/reference/invoice-hash/

ZATCA identifies an invoice by its UUID and a hash of its content, and the next invoice of the device carries that hash
as its previous invoice hash. It leaves out the signature and the QR code, so it is **not** a checksum of the XML file.

## Get it

```sh
fatoora generate-hash --invoice signed.xml
```

It prints the hash of this XML, signed or not. The command does not check the signature or the hash stored in the file.

To notice that a stored file changed, keep your own SHA-256 of the file. Never use that as the previous invoice hash.

## Pass it to the next invoice

The previous invoice hash is always the hash of the invoice that you issued just before, standard or simplified, even if
ZATCA rejected it. You do not have to wait for clearance, because clearance does not change the hash.

Pass the hash on exactly as you got it: do not decode it, encode it again or change it to hexadecimal.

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
