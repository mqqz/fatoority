---
title: ZATCA Schemas and Licenses
description: The UBL schema and ZATCA rules that come with fatoority, how the invoice hash is made, and the license terms.
canonical: python
---

# Schemas and licenses

## Everything is included

The UBL 2.1 schema and the business rules of ZATCA's SDK `238-R3.4.8` are part of the
package. Nothing is downloaded, and you do not need ZATCA's SDK.

A schema check tells you the XML has the right structure. It does not check the
amounts or ZATCA's rules. See [validation](invoice-validation.md) for each check.

## The invoice hash

The hash is not the hash of the file. Three parts are left out first: `ext:UBLExtensions`, which
holds the signature, `cac:Signature`, and the `cac:AdditionalDocumentReference` with the ID `QR`.
The rest is brought into a standard form (C14N 1.1), and the hash is the Base64 of its 32-byte
SHA-256.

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

The next invoice of the device carries this hash as its previous invoice hash. It is always the hash
of the invoice that you issued just before, standard or simplified, even if ZATCA rejected it. You do
not have to wait for clearance, because clearance does not change the hash.

The first invoice has no predecessor. Its previous hash is a fixed value,
`NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==`. It is
the Base64 of the SHA-256 of `0` written in hexadecimal, so it has 88 characters. Every other hash is
the Base64 of 32 bytes and has 44.

## Very large numbers

The schema check accepts decimal numbers of any size. The
{% if exists("reference/numbers.md") %}[invoice model](numbers.md){% else %}invoice model{% endif %} and the business
rules have limits, so a document can pass the schema check and still contain an amount
that is too large to calculate with.

## Licenses

The project's own code is `MIT OR Apache-2.0`. The rules and messages come from ZATCA's SDK and
keep their own terms, and so do the UBL schemas. The package includes the notices, and you
can read them in [third-party notices](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md).

fatoority is not affiliated with ZATCA.
