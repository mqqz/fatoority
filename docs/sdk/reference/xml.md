---
title: ZATCA Invoice XML Reference
description: Read ZATCA invoice XML into an invoice and write it back with fatoority for {{ language }}, and keep signed XML unchanged.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# Invoice XML

| Operation | Result |
| --- | --- |
| Read an unsigned invoice | A finalized invoice. The totals are calculated again, and any total in the XML must match. |
| Read a signed invoice | A signed invoice that keeps your exact text. Its signature, hashes and QR code must match its content. |
| Write an unsigned invoice | New XML, made from the fields the library knows and indented with two spaces |
| Get the XML of a signed invoice | The exact text that was signed or read |

Pass XML text, not Base64. Reading a signed invoice does not prove that its certificate is
trusted or that ZATCA cleared the invoice.

## Calls

=== "Rust"

    The types and `ParseError` are in `fatoora_core::invoice`, and `XmlFormat` is in
    `fatoora_core::invoice::xml`.

    ```rust
    FinalizedInvoice::from_xml(xml: &str) -> Result<FinalizedInvoice, ParseError>
    FinalizedInvoice::from_file(path: impl AsRef<Path>) -> Result<FinalizedInvoice, ParseError>
    SignedInvoice::from_xml(xml: &str) -> Result<SignedInvoice, ParseError>
    SignedInvoice::from_file(path: impl AsRef<Path>) -> Result<SignedInvoice, ParseError>

    FinalizedInvoice::to_xml(&self) -> Result<String, InvoiceXmlError>
    FinalizedInvoice::to_xml_with_format(&self, format: XmlFormat) -> Result<String, InvoiceXmlError>

    SignedInvoice::xml(&self) -> &str
    SignedInvoice::into_xml(self) -> String
    SignedInvoice::to_xml_base64(&self) -> String
    SignedInvoice::to_submission_json(&self) -> String
    SignedInvoice::from_submission_json(json: &str) -> Result<SignedInvoice, ParseError>
    ```

    `to_xml` indents with two spaces, and `sign` and `compute_invoice_hash` of the invoice use this
    XML. For anything else, pass `XmlFormat::Compact` or
    `XmlFormat::Pretty { indent_char: ' ', indent_size: 4 }`. That XML has another
    [invoice hash](xml-and-schemas.md#the-invoice-hash). `into_xml` hands over the stored text
    without a copy.

=== "Python"

    ```python
    FinalizedInvoice.from_xml(xml: str) -> FinalizedInvoice
    FinalizedInvoice.from_file(path: str | os.PathLike) -> FinalizedInvoice
    SignedInvoice.from_xml(xml: str) -> SignedInvoice
    SignedInvoice.from_file(path: str | os.PathLike) -> SignedInvoice

    invoice.xml                       # str, on both types
    signed.to_xml_base64() -> str
    signed.to_submission_json() -> str
    SignedInvoice.from_submission_json(json: str) -> SignedInvoice
    ```

=== "JavaScript"

    ```javascript
    FinalizedInvoice.fromXml(xml)  // FinalizedInvoice
    SignedInvoice.fromXml(xml)     // SignedInvoice

    finalized.xml                  // string
    signed.xml                     // string
    signed.toXmlBase64()           // string
    signed.toSubmissionJson()      // string
    SignedInvoice.fromSubmissionJson(json)  // SignedInvoice
    signed.intoXml()               // string
    ```

    There are no functions for files: read the file yourself and pass its text. You cannot use the
    signed invoice after `intoXml()`.

=== "C#"

    ```csharp
    FinalizedInvoice FinalizedInvoice.FromXml(string xml)
    FinalizedInvoice FinalizedInvoice.FromFile(string path)
    SignedInvoice SignedInvoice.FromXml(string xml)
    SignedInvoice SignedInvoice.FromFile(string path)

    string FinalizedInvoice.Xml { get; }
    string SignedInvoice.Xml { get; }
    string SignedInvoice.ToXmlBase64()
    string SignedInvoice.ToSubmissionJson()
    SignedInvoice SignedInvoice.FromSubmissionJson(string json)
    string SignedInvoice.IntoXml()
    ```

    After `IntoXml()` you can only dispose the signed invoice.

=== "Kotlin"

    ```kotlin
    FinalizedInvoice.fromXml(xml: String): FinalizedInvoice
    FinalizedInvoice.fromFile(path: String): FinalizedInvoice
    SignedInvoice.fromXml(xml: String): SignedInvoice
    SignedInvoice.fromFile(path: String): SignedInvoice

    FinalizedInvoice.xml: String
    SignedInvoice.xml: String
    SignedInvoice.toXmlBase64(): String
    SignedInvoice.toSubmissionJson(): String
    SignedInvoice.fromSubmissionJson(json: String): SignedInvoice
    SignedInvoice.intoXml(): String
    ```

    After `intoXml()` you can only close the signed invoice.

=== "Java"

    ```java
    FinalizedInvoice FinalizedInvoice.fromXml(String xml)
    FinalizedInvoice FinalizedInvoice.fromFile(String path)
    SignedInvoice SignedInvoice.fromXml(String xml)
    SignedInvoice SignedInvoice.fromFile(String path)

    String FinalizedInvoice.getXml()
    String SignedInvoice.getXml()
    String SignedInvoice.toXmlBase64()
    String SignedInvoice.toSubmissionJson()
    SignedInvoice SignedInvoice.fromSubmissionJson(String json)
    String SignedInvoice.intoXml()
    ```

    After `intoXml()` you can only close the signed invoice.

=== "Dart"

    ```dart
    FinalizedInvoice.fromXml(String xml)
    FinalizedInvoice.fromFile(String path)
    SignedInvoice.fromXml(String xml)
    SignedInvoice.fromFile(String path)

    String get FinalizedInvoice.xml
    String get SignedInvoice.xml
    String SignedInvoice.toXmlBase64()
    String SignedInvoice.toSubmissionJson()
    SignedInvoice.fromSubmissionJson(String json)
    ```

=== "C"

    ```c
    FatooraStatus fatoora_finalized_invoice_from_xml(const char *value,
        FatooraFinalizedInvoice **out, FatooraError **error);
    FatooraStatus fatoora_finalized_invoice_from_file(const char *value,
        FatooraFinalizedInvoice **out, FatooraError **error);
    FatooraStatus fatoora_signed_invoice_from_xml(const char *value,
        FatooraSignedInvoice **out, FatooraError **error);
    FatooraStatus fatoora_signed_invoice_from_file(const char *value,
        FatooraSignedInvoice **out, FatooraError **error);

    FatooraStatus fatoora_finalized_invoice_xml(const FatooraFinalizedInvoice *self,
        char **out, FatooraError **error);
    FatooraStatus fatoora_signed_invoice_xml(const FatooraSignedInvoice *self,
        char **out, FatooraError **error);
    FatooraStatus fatoora_signed_invoice_into_xml(FatooraSignedInvoice *self,
        char **out, FatooraError **error);
    FatooraStatus fatoora_signed_invoice_to_xml_base64(const FatooraSignedInvoice *self,
        char **out, FatooraError **error);
    FatooraStatus fatoora_signed_invoice_to_submission_json(const FatooraSignedInvoice *self,
        char **out, FatooraError **error);
    FatooraStatus fatoora_signed_invoice_from_submission_json(const char *json,
        FatooraSignedInvoice **out, FatooraError **error);
    ```

    `_from_file` takes a path. Free the invoices with `fatoora_finalized_invoice_free` and
    `fatoora_signed_invoice_free`, and the text with `fatoora_string_free`. After
    `fatoora_signed_invoice_into_xml` you can only free the invoice.

## Keep signed XML unchanged

Store and send signed XML exactly as you got it. Formatting it, or building it again from the
invoice, breaks the signature.

Reading an unsigned invoice and writing it again can change it, because only the fields the
library knows are kept. See [which fields it supports](/development/invoice-model/).

## The JSON that ZATCA receives { #submission-json }

ZATCA does not take the XML itself. Reporting, clearance and the compliance check all take the same
JSON, and the [API client](api-client.md) writes it for you:

| Field | Content |
| --- | --- |
| `invoiceHash` | The [invoice hash](xml-and-schemas.md#the-invoice-hash) stored in the signed XML |
| `uuid` | The UUID of the invoice |
| `invoice` | The exact signed XML, in Base64 |

{% set to_json = "fatoora_signed_invoice_to_submission_json" if slug == "c" else name("to_submission_json") -%}
{% set from_json = "fatoora_signed_invoice_from_submission_json" if slug == "c" else name("from_submission_json") -%}
`{{ to_json }}` gives you that JSON, for a program of your own that adds the credentials and sends
it. The JSON has no credentials in it, but it does have the whole invoice, so do not log it.

`{{ from_json }}` reads it back into a signed invoice. It takes the
file of `fatoora invoice-request` too, and both can be from version 0.5.0 or later. The signed invoice keeps the
XML in the JSON byte for byte. You get an error if the signature, the hash or the QR code does not match the
content of the invoice, or if the UUID or the hash in the JSON belongs to another invoice. Changes that the hash leaves
out, such as comments, are [not noticed](api-client.md#stored-file):

| Problem with the JSON | `reason` in the [details](errors.md#details) of the type `submission_json` |
| --- | --- |
| It is not a JSON object, or it has a missing, repeated or extra field | `malformed` |
| `invoice` is not Base64 of UTF-8 text | `invalid_invoice_encoding` |
| `uuid` is not the one in the XML | `uuid_mismatch` |
| `invoiceHash` is not the hash of the XML | `invoice_hash_mismatch` |

If the XML itself cannot be used, the error is the same as when you read that XML.

The order of the fields and the spacing can change between versions of the library, so do not compare the JSON
as text. To store an invoice until you send it, [the signed XML is enough](api-client.md#store-and-send).
