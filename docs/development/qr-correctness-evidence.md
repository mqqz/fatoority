---
title: QR code evidence and limits
description: Published requirements, pinned SDK comparisons, and the integrity rules of the library for the QR code.
---

# QR correctness evidence

## Requirements and observed behavior

The [May 2023 ZATCA security standard](https://www.zatca.gov.sa/ar/E-Invoicing/SystemsDevelopers/Documents/20230519_ZATCA_Electronic_Invoice_Security_Features_Implementation_Standards_vF.pdf), section 4.1, lists Tags 7–8 for stamped invoices and restricts Tag 9 to simplified invoices and their notes. Section 2.2.1 distinguishes platform clearance stamping of standard invoices from EGS stamping of simplified invoices.

The pinned SDK `238-R3.4.8` independently generated Tags 1–8 for standard tax invoices, credit notes and debit notes; simplified equivalents contained Tags 1–9. fatoority produced the same tag sequences and decoded values for Tags 4, 5 and 9. Tag 9 contains the certificate's binary signature bytes. Certificate signature metadata remains available for standard documents.

These standard cases are local SDK signing exercises. They are not gateway-cleared documents and establish no platform issuer trust. The original standard XML samples contain Tags 1–8. One foreign-currency sample fails strict Tag 5 comparison as described below. No newly obtained production clearance fixture or live clearance submission was used. Imported certificates are checked against their document's signature and QR; they need not match a locally configured signer.

## What the library does

| Rule | Where in `fatoora-core/src/invoice` |
| --- | --- |
| Tags 7 and 8 are in every signed invoice, and Tag 9 only in a simplified one | `qr.rs`, `sign.rs` |
| The payload is made from the final XML, so amounts keep their spelling | `qr.rs`, `builder.rs` |
| The signed invoice and the CLI give back the payload that is in the XML | `builder.rs` |
| Invalid Base64, a wrong field length or a wrong tag order is an error | `qr.rs`, `xml/parse.rs`, `validation/integrity.rs` |
| Tags 4 and 5 are compared as exact decimal numbers. The SDK profile also wants the same spelling for Tag 4. | `validation/integrity.rs` |
| Tag 5 is the VAT in the currency of the document (BT-110) | `qr.rs`, `validation/integrity.rs` |

Reading a signed invoice verifies its signature, digest, certificate metadata and QR code. It keeps the supplied XML and
rejects a mismatch. It does not check whether the certificate is trusted or revoked. The SDK report skips the signature
and the QR code of standard invoices.

## Decimal observations

For each of `300`, `300.0`, `300.00`, `300.01`, `0.00`, `45.0`, `45.00` and `123456789012345678901234.56`, both generators retained the supplied XML spelling in Tags 4 and 5. The pinned SDK accepted those QR fields on fatoority-signed XML. The decimal probes deliberately alter totals without rebuilding invoice lines; some therefore fail business rules. QR acceptance is a separate result.

The SDK and development API reject QR Tag 4 `115.0` against XML `115.00`. The underlying exact comparison recognizes monetary equality, while a separate SDK-profile formatting check rejects the different spelling under `SDK-QR-004`. Signed import checks monetary integrity; full-profile validation remains a separate operation. The frozen `qr-total-scale` SDK output and native SDK-profile expectation are unchanged. Tag 5 retains `SDK-QR-003`, including rejection of NaN, exponent syntax and float-collision mismatches. Business-rule scale checks remain separate.

The sample `Standard/Invoice/Advance Payment adjustments with foreign currency invoice.xml` has document currency USD, accounting VAT `1068.75` SAR and invoice VAT `285` USD. Its original QR uses `1068.75` in Tag 5. The published security standard names BT-110; the [XML standard](https://zatca.gov.sa/ar/E-Invoicing/SystemsDevelopers/Documents/20230519_ZATCA_Electronic_Invoice_XML_Implementation_Standard_%20vF.pdf), sections 9.2 and BR-KSA-CL-02, distinguishes BT-110 from accounting-currency BT-111. fatoority selects `285` and rejects the original sample on strict import under `SDK-QR-005`. This selection follows the published business-term interpretation. The pinned SDK regenerated `1068.75`; this observed difference is recorded in the comparison report. Standard SDK-profile QR validation remains inapplicable.

## QR timestamps

Both the XML and tag 3 can leave out the offset. For an issue time in UTC, the SDK `238-R3.4.8` converts to
the time zone of its computer and writes no offset. We signed the simplified sample in three time zones:

| Issue time in the XML | Computer in Riyadh | Computer in UTC | Computer in New York |
| --- | --- | --- | --- |
| `12:30:00` | `12:30:00` | `12:30:00` | `12:30:00` |
| `12:30:00Z` | `15:30:00` | `12:30:00` | `07:30:00` |

The SDK then accepted all of these. It also accepted the frozen cases with another day in tag 3, so its result
says nothing about the time. ZATCA's sandbox writes `15:30:00` too when it clears an invoice.

Signed import, the full local check and the check of cleared invoices all use the same rule:

| Tag 3 | Issue time `12:30:00` (Riyadh) | Issue time `12:30:00Z` |
| --- | --- | --- |
| `12:30:00` | Accepted | Accepted: the SDK on a computer in UTC |
| `12:30:00Z` | Accepted: a frozen SDK case, and it loaded before | Accepted |
| `12:30:00+03:00` | Accepted | `QR_TIMESTAMP` |
| `15:30:00` | `QR_TIMESTAMP` | Accepted: the SDK in Riyadh, and ZATCA |
| `15:30:00+03:00` | `QR_TIMESTAMP` | Accepted |
| `09:30:00Z` | Accepted | `QR_TIMESTAMP` |
| `07:30:00` | `QR_TIMESTAMP` | `QR_TIMESTAMP`, as before: the SDK in New York |

fatoority itself always writes the date and time of the XML into tag 3, with the `Z` if there is one.

## Reproduce the comparison

Build the CLI, then run with the pinned SDK installed. Choose new output directories. Set `TMPDIR` to a filesystem with enough space for an isolated SDK copy if needed.

```sh
cargo build -p fatoora-cli --locked
python scripts/qr_parity.py --sdk-root "$FATOORA_HOME" --output /tmp/qr-comparison
python scripts/sdk_parity.py verify --sdk-root "$FATOORA_HOME" --output /tmp/sdk-verification
```

`qr_parity.py` writes the input XML, SDK and fatoority signed XML, raw process evidence and `report.json`. The report contains source/input hashes, encoded QR payloads, decoded tag sequences, exact Tags 4/5, Tag 9 in Base64, SDK validation outcomes and fatoority stage results. It verifies that the installed SDK remains unchanged. A reviewed copy of the report is stored in `tests/fixtures/qr-correctness/report.json` under `fatoora-core`.

The broader SDK verification checks freshly exported model and XML signing output against existing golden validation outcomes. It includes standard documents for which the SDK skips QR verification; those skips remain explicit.

## Regression coverage

Tests cover both signing paths and all six invoice/note combinations, unchanged imported XML, equality of embedded and exposed QR, certificate metadata retention, binary Tag 9 content, lexical decimal preservation, exact decimal equivalence, document-currency VAT selection, malformed Base64, oversized fields, subtype errors, TLV framing/order/duplicates and tampering. C/C++ and Python checks exercise the shared native boundary.

A signed invoice with a wrong QR code cannot be loaded. To inspect a damaged document, keep its XML and parse it as a finalized invoice. See the [migration guidance](sdk-parity.md#qr-correctness-change-and-migration).

## Development compliance API observations

One disposable compliance credential and 15 explicitly approved public test probes were sent to `https://gw-fatoora.zatca.gov.sa/e-invoicing/developer-portal/compliance/invoices`. Fresh issue dates and UUIDs were used; paired QR mutations retained the same signed invoice, certificate and digest. The credential secret and private key were temporary. The recorded responses are in `tests/fixtures/qr-correctness/development-api.json` under `fatoora-core`.

| Probe | Development compliance result |
| --- | --- |
| Six subtype-correct baselines | HTTP 200/202; `PASS` or `WARNING`, with `REPORTED`/`CLEARED` response fields |
| Tag 4 `115.0` or `115` against XML `115.00` | HTTP 400; `invoiceTotal_QRCODE_INVALID` |
| Tag 5 `15.0` against XML `15.00` | HTTP 200; `PASS` |
| Incorrect Tag 4 `116.00` against XML `115.00` | HTTP 400; `invoiceTotal_QRCODE_INVALID` |
| Incorrect Tag 5 `16.00` against XML `15.00` | HTTP 200; `PASS`, despite the mismatch |
| Simplified invoice missing Tag 9 | HTTP 400; `QRCODE_INVALID` |
| Standard invoice containing Tag 9 | HTTP 202; `WARNING`, with `CLEARED` |
| Standard foreign-currency invoice with Tag 5 `285` USD or `1068.75` SAR | Both HTTP 200; `PASS`, with `CLEARED` |

These observations confirm Tag 4's additional formatting constraint. Acceptance of the incorrect VAT and unexpected standard Tag 9 controls prevents treating the development service as an integrity oracle. It does not resolve the standard-invoice VAT currency discrepancy. fatoority retains exact VAT mismatch rejection and the published BT-110 interpretation. The standard warnings concern existing supply-date, charge-reason and exemption-reason fields; they are unrelated to the QR probes.

The endpoint was the development **compliance check**, not the reporting or clearance submission endpoints. Its `REPORTED`/`CLEARED` fields are recorded response values; it returned no cleared XML. No production acceptance or genuine platform-stamped XML fixture was established. `scripts/qr_development_api.py` reproduces this credential-issuing, external-submission workflow only when explicitly authorized.
