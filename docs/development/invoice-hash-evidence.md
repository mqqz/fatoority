---
title: Invoice hash evidence and API inventory
description: Which public names read, compute or compare the ZATCA invoice hash, what each one guarantees, and the ZATCA sources behind the documentation.
---

# Invoice hash evidence

Everything that computes the hash takes its bytes from `prepare_invoice_digest_input` in
`fatoora-core/src/invoice/xml/canonicalize.rs`, including the integrity checks. There is no second
implementation.

## Inventory

| Name | Kind | Guarantee |
| --- | --- | --- |
| `SignedInvoice::invoice_hash` | Reads | QR tag 6 of the stored XML. Equal to the computed hash, see below. |
| `SignedInvoice::compute_invoice_hash` (was `hash`) | Computes | The hash of the stored XML |
| `FinalizedInvoice::compute_invoice_hash` (was `hash`) | Computes | The hash of the XML that `to_xml` writes. An imported source can have a different hash. |
| `compute_invoice_hash(xml)` (was `hash_xml`) | Computes | The hash of the given text. Compares and verifies nothing. |
| `SignedProperties::invoice_hash` | Reads | The same value as `SignedInvoice::invoice_hash` |
| `SignedProperties::cert_hash`, `signed_props_hash` | Reads | Digests inside the XAdES signature: Base64 of hexadecimal text, not invoice hashes |
| `InvoiceData::previous_invoice_hash` | Reads | What the document says about its predecessor. Not checked. |
| `InvoiceBuilder::previous_invoice_hash` | Writes | Any text that is not blank |
| `ChainPosition::after`, `after_invoice` | Parses, reads | Refuse a hash that is not the Base64 of 32 bytes. See [chain evidence](chain-evidence.md). |
| `InvoiceHash::parse`, `FromStr`, `TryFrom`, deserialization | Parses | Any text that is not blank |
| `parse_signed_invoice_xml` | Compares | Fails unless the signature, the stored hash and the QR code match the content |
| `Validator::validate_zatca` | Compares | Reports the same mismatches, and compares the previous hash with the one supplied |
| `fatoora generate-hash` | Computes | `compute_invoice_hash` of a file |
| `SignedInvoice::to_submission_json` | Reads | Writes the stored hash as `invoiceHash`, next to the exact stored XML. `fatoora invoice-request` and `ZatcaClient` use it. |
| `SignedInvoice::from_submission_json` | Compares | Fails unless `invoiceHash` is the hash of the XML in the JSON, after the checks of `parse_signed_invoice_xml` |

The bindings have the same names in their own spelling, with these differences:

- `InvoiceHash` is plain text outside Rust.
- The stored hash is a property where the language has them. Computing is always a method.
- `hash` was a property in JavaScript, C#, Kotlin and Dart, although it computed the hash on each read,
  and a method in Rust, Python and C. Dart called the stored hash `signedHash`.

### Why there is no `verify_invoice_hash`

A `SignedInvoice` only comes from signing or from `parse_signed_invoice_xml`. Both compare the
stored hash with a new calculation, and the XML cannot change afterwards. A check on that type could
never fail. To check text from elsewhere, read it as a signed invoice.

### Why the parser is lenient

`InvoiceHash::parse` also reads the previous hash of imported documents and of stored JSON. Rejecting
an unusual value there would make such documents unreadable, and the `PIH_FORMAT` finding already
reports them. `ChainPosition::after` is strict, because it only takes the hash of an invoice that you issued.

## Confirmed

| Behavior | Source |
| --- | --- |
| The hash leaves out `UBLExtensions`, the `QR` document reference and `cac:Signature`, then uses C14N 1.1, SHA-256 and Base64 of the binary digest | [XML Implementation Standard](https://zatca.gov.sa/ar/E-Invoicing/SystemsDevelopers/Documents/20230519_ZATCA_Electronic_Invoice_XML_Implementation_Standard_%20vF.pdf), rule BR-KSA-26 |
| The previous invoice hash uses the same transform as the stamp | [Security Features Implementation Standards](https://www.zatca.gov.sa/ar/E-Invoicing/SystemsDevelopers/Documents/20230519_ZATCA_Electronic_Invoice_Security_Features_Implementation_Standards_vF.pdf), section 3 |
| The first previous hash is the fixed 88-character value | BR-KSA-26 |
| ZATCA's stamp and QR code are not part of the hash, and clearance does not change it. The next invoice does not have to wait for clearance. | [Detailed Technical Guideline](https://zatca.gov.sa/en/E-Invoicing/Introduction/Guidelines/Documents/E-invoicing-Detailed-Technical-Guideline.pdf), questions and answers |
| The predecessor is the document generated immediately before, standard or simplified, even if ZATCA rejected it | Detailed Technical Guideline, section 4.3 and questions and answers |
| ZATCA counts an invoice once, by identifiers such as its UUID and its hash | Detailed Technical Guideline, questions and answers |
| Our hash equals the hash that ZATCA's SDK prints | `sdk_parity.rs` and `fixture_hash_sign.rs`, over the SDK's own invoices |

BR-KSA-26 calls the first value the Base64 of the SHA-256 of `0`. It is the Base64 of the
*hexadecimal text* of that digest, which is why it is twice as long as an ordinary hash.

## Not confirmed

- **A cleared invoice of our own.** The guideline says that clearance keeps the hash, but we have no
  cleared XML from ZATCA to compare. The test `replacing_the_signature_and_qr_code_keeps_the_hash`
  changes those parts itself.
- **How ZATCA treats the same hash with a different signature.** The documentation advises sending the
  stored XML, which avoids the question.
- **The second hash of a rejected document.** The guideline also says that for invalid documents ZATCA
  "generates a hash of the entire document including UBL extensions" and keeps it "as a comparison
  point". It does not say how that hash relates to the previous invoice hash. The SDK follows
  BR-KSA-26 and section 3 of the security standard for every predecessor, rejected or not.
- **Other previous hashes in the long form.** The `PIH_FORMAT` check accepts the Base64 of any 64
  hexadecimal digits, like the SDK profile it follows. The standard only defines the first value.
