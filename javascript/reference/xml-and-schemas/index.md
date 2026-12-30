# Schemas and licenses

Source: https://docs.fatoority.com/javascript/reference/xml-and-schemas/

## Everything is included

The UBL 2.1 schema and the business rules of ZATCA's SDK `238-R3.4.8` are part of the
package. Nothing is downloaded, and you do not need ZATCA's SDK.

A schema check tells you the XML has the right structure. It does not check the
amounts or ZATCA's rules. See [validation](https://docs.fatoority.com/javascript/reference/invoice-validation/) for each check.

## The invoice hash

[The invoice hash](https://docs.fatoority.com/javascript/reference/invoice-hash/) has a page of its own: how it is made, what changes it, and the fixed hash
before the first invoice.

## Very large numbers

The schema check accepts decimal numbers of any size. The
[invoice model](https://docs.fatoority.com/javascript/reference/numbers/) and the business
rules have limits, so a document can pass the schema check and still contain an amount
that is too large to calculate with.

## Licenses

The project's own code is `MIT OR Apache-2.0`. The rules and messages come from ZATCA's SDK and
keep their own terms, and so do the UBL schemas. The package includes the notices, and you
can read them in [third-party notices](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md).

fatoority is not affiliated with ZATCA.
