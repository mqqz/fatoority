# Invoice XML

Source: https://docs.fatoority.com/c/reference/xml/

| Operation | Result |
| --- | --- |
| Read an unsigned invoice | A finalized invoice. The totals are calculated again, and any total in the XML must match. |
| Read a signed invoice | A signed invoice that keeps your exact text. Its signature, hashes and QR code must match its content. |
| Write an unsigned invoice | New XML, made from the fields the library knows and indented with two spaces |
| Get the XML of a signed invoice | The exact text that was signed or read |

Pass XML text, not Base64. Reading a signed invoice does not prove that its certificate is
trusted or that ZATCA cleared the invoice.

## Calls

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
library knows are kept. See [which fields it supports](https://docs.fatoority.com/development/invoice-model/).

## The JSON that ZATCA receives

ZATCA does not take the XML itself. Reporting, clearance and the compliance check all take the same
JSON, and the [API client](https://docs.fatoority.com/c/reference/api-client/) writes it for you:

| Field | Content |
| --- | --- |
| `invoiceHash` | The [invoice hash](https://docs.fatoority.com/c/reference/invoice-hash/) stored in the signed XML |
| `uuid` | The UUID of the invoice |
| `invoice` | The exact signed XML, in Base64 |

`fatoora_signed_invoice_to_submission_json` gives you that JSON, for a program of your own that adds the credentials and sends
it. The JSON has no credentials in it, but it does have the whole invoice, so do not log it.

`fatoora_signed_invoice_from_submission_json` reads it back into a signed invoice. It takes the
file of `fatoora invoice-request` too. The signed invoice keeps the
XML in the JSON byte for byte. You get an error if the signature, the hash or the QR code does not match the
content of the invoice, or if the UUID or the hash in the JSON belongs to another invoice. Changes that the hash leaves
out, such as comments, are [not noticed](https://docs.fatoority.com/c/reference/send-again/#stored-file):

| Problem with the JSON | `reason` in the [details](https://docs.fatoority.com/c/reference/errors/#details) of the type `submission_json` |
| --- | --- |
| It is not a JSON object, or it has a missing, repeated or extra field | `malformed` |
| `invoice` is not Base64 of UTF-8 text | `invalid_invoice_encoding` |
| `uuid` is not the one in the XML | `uuid_mismatch` |
| `invoiceHash` is not the hash of the XML | `invoice_hash_mismatch` |

If the XML itself cannot be used, the error is the same as when you read that XML.

The order of the fields and the spacing can change between versions of the library, so do not compare the JSON
as text. To store an invoice until you send it, [the signed XML is enough](https://docs.fatoority.com/c/reference/send-again/#store-and-send).
