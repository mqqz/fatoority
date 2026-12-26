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

    The functions are in `fatoora_core::invoice::xml::parse`, and `XmlFormat` is in
    `fatoora_core::invoice::xml`.

    ```rust
    parse_finalized_invoice_xml(xml: &str) -> Result<FinalizedInvoice, ParseError>
    parse_finalized_invoice_xml_file(path: impl AsRef<Path>) -> Result<FinalizedInvoice, ParseError>
    parse_signed_invoice_xml(xml: &str) -> Result<SignedInvoice, ParseError>
    parse_signed_invoice_xml_file(path: impl AsRef<Path>) -> Result<SignedInvoice, ParseError>

    FinalizedInvoice::to_xml(&self) -> Result<String, InvoiceXmlError>
    FinalizedInvoice::to_xml_with_format(&self, format: XmlFormat) -> Result<String, InvoiceXmlError>

    SignedInvoice::xml(&self) -> &str
    SignedInvoice::into_xml(self) -> String
    SignedInvoice::to_xml_base64(&self) -> String
    ```

    `to_xml` indents with two spaces. For anything else, pass `XmlFormat::Compact` or
    `XmlFormat::Pretty { indent_char: ' ', indent_size: 4 }`. `into_xml` hands over the stored text
    without a copy.

=== "Python"

    ```python
    FinalizedInvoice.from_xml(xml: str) -> FinalizedInvoice
    FinalizedInvoice.from_file(path: str | os.PathLike) -> FinalizedInvoice
    SignedInvoice.from_xml(xml: str) -> SignedInvoice
    SignedInvoice.from_file(path: str | os.PathLike) -> SignedInvoice

    invoice.xml                       # str, on both types
    signed.to_xml_base64() -> str
    ```

=== "JavaScript"

    ```javascript
    FinalizedInvoice.fromXml(xml)  // FinalizedInvoice
    SignedInvoice.fromXml(xml)     // SignedInvoice

    finalized.xml                  // string
    signed.xml                     // string
    signed.toXmlBase64()           // string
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
    ```

    `_from_file` takes a path. Free the invoices with `fatoora_finalized_invoice_free` and
    `fatoora_signed_invoice_free`, and the text with `fatoora_string_free`. After
    `fatoora_signed_invoice_into_xml` you can only free the invoice.

## Keep signed XML unchanged

Store and send signed XML exactly as you got it. Formatting it, or building it again from the
invoice, breaks the signature.

Reading an unsigned invoice and writing it again can change it, because only the fields the
library knows are kept. See [which fields it supports](/development/invoice-model/).
