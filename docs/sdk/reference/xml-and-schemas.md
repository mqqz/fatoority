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

The hash is not the hash of the file. The signature, the QR code and a few other parts
are left out first, and the rest is brought into a standard form (C14N 1.1). That is
why two files that look different can have the same hash.

Do not rely on that when you store an invoice. Keep signed XML exactly as it is, because
reformatting it breaks the signature.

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
