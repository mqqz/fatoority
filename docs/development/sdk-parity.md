---
title: ZATCA SDK compatibility and limits
description: Understand fatoority validation coverage, differences from the ZATCA SDK and resource limits before integrating.
---

# SDK compatibility and limits

fatoority uses recorded evidence from ZATCA SDK `238-R3.4.8` to check invoice hashes, canonical XML, signatures, QR data, CSR structure and validation outcomes. The Rust core runs these checks without Java or an SDK installation.

## What is covered

| Area | Scope |
| --- | --- |
| Invoice formats | Standard and simplified invoices, credit notes and debit notes |
| Signing and hashing | Canonical bytes, invoice digests, signed properties and signature integrity |
| QR | Encoded fields and their relationship to invoice and certificate data |
| CSR | English/Arabic subjects, environments, encoding and signatures |
| Local validation | Bundled UBL schema, 105 CEN assertion sites, 152 Saudi assertion sites and applicable integrity checks |

The [pinned catalogue](https://github.com/mqqz/fatoority/blob/main/fatoora-core/tests/fixtures/business-rules/catalog.json) records 257 distinct `site` values and 245 distinct `rule_id` values. Eight rule IDs occur at multiple sites. Compare coverage by site to avoid overlooking checks that share an ID.

The [validation reference](/rust/reference/invoice-validation/) explains report stages and outcomes. The schema-only operation checks XSD; the local ZATCA operation runs the wider pipeline. Signature and QR checks are inapplicable to standard documents under this profile.

Compatibility tests are evidence for the cases they cover. They do not establish certificate issuer trust, revocation status or remote invoice acceptance. Some fixtures intentionally contain rejected invoices; do not treat every fixture as a compliant template.

## Known differences and limitations

| Policy | Behavior |
| --- | --- |
| `SDK-QR-001` | QR generation, signing integrity and SDK-profile validation use `PayableAmount` (BT-115) for tag 4, including prepayment and payable rounding adjustments. This matches the recorded SDK behavior and the [Fatoora Developer Community clarification for SDK 3.3.1 and later](https://zatca1.discourse.group/t/how-to-show-advance-deductions-in-qr-code/890/2). |
| `SDK-QR-002` | Tag 3 must be a complete RFC3339 timestamp and state the moment of the issue time. A missing offset means Riyadh time, as in `LOCAL-TIME-001`. The same date and time also passes if only one of the two has a `Z`. The recorded SDK runs accept any tag 3, even another day or a malformed suffix. See [QR timestamps](qr-correctness-evidence.md#qr-timestamps). |
| `SDK-QR-003` | Tag 5 uses exact XML-decimal equality. Native validation rejects `NaN`, exponent syntax and distinct values that collapse to the same binary float. Captures also show the SDK accepting `16.0` against invoice VAT `15.00`; native validation rejects that mismatch. |
| `SDK-QR-004` | Both money tags use bounded exact XML-decimal comparison. The SDK validation profile additionally requires Tag 4's spelling to match XML; the pinned SDK and development API reject `115.0` against `115.00`. Signed import checks monetary integrity separately from this full-profile formatting requirement. |
| `SDK-QR-005` | Tag 5 selects BT-110 in the document currency. The historical foreign-currency advance-payment sample and SDK QR generator select SAR BT-111 instead; strict import rejects that original payload. Standard SDK-profile reports still skip QR checks. |
| `LOCAL-TIME-001` | Dates and times without a zone are read as Riyadh time (`BR-KSA-04`, `BR-KSA-98`). The SDK reads them in the time zone of its computer. The recorded cases ran in UTC. |
| `SDK-CURRENCY-001` | A currency code that has one of the characters <code>\ &#124; . ? * + ( ) { } [ ] ^ $</code> never matches the currency of the invoice (`BR-KSA-CL-02`, `BR-KSA-88`, `BR-KSA-89`). The SDK reads the code as a regular expression: <code>USD&#124;SAR</code> as the source currency of an exchange rate matches `SAR`, and `[` stops its check. For any other code both ask if it is a part of the currency, so `S` matches `SAR`. 11 recorded cases differ, all in `currencyID`. The SDK rejects them too, with `BR-CL-03`. |
| `LOCAL-INTEGRITY-001` | Signature algorithms, references and structure are restricted to the supported profile. Duplicate IDs, unbound references and malformed TLV data are rejected. This is a constrained invoice verifier; arbitrary XMLDSig transforms are unsupported. |


The signing contract does not authenticate the signing-time field as a trusted timestamp. Keep that distinction when using signature metadata for audit records.

The recorded foreign-currency builder case fails the SDK rule requiring SAR as VAT accounting currency. Choose invoice currency and tax-accounting behavior according to your integration requirements, and inspect the local validation report before submission.

## Validation resource limits

| Resource | Limit |
| --- | ---: |
| XML input | 8 MiB |
| Element nodes | 100,000 |
| Element depth | 128 |
| Attributes | 200,000, and 256 of one element |
| Namespaces in scope, counted at each element | 1,500,000 |
| Digits of a whole number | 10,000 |
| Words of values with `xsi:type` | 1,000,000 |
| Schema errors | 1,000, with 8 MiB of text |
| Retained XML data | 64 MiB |
| Decimal digits | 400 |
| Year of an issue date, before or after the year 0 | 999,999 |
| Document or tax currency code | 4,096 bytes |
| Findings | 10,000 |
| Finding data | 8 MiB |
| Steps of the rules: an element that a rule looks at, or 8 bytes of its text | 50,000,000 |


Exceeding a limit produces an execution error, potentially with a partial report. Schema errors are the exception: the check stops and reports the ones that it found, with a last one that says so. DTD declarations in invoice input are rejected. See [error details](/rust/reference/errors/#local-zatca-execution-failures).

## Evidence and maintenance

The frozen manifest retains the historical `SDK-QR-001` mismatch from its capture; it does not describe current QR generation. Current regression tests require both SDK and Rust QR tag 4 to match `PayableAmount`.

The [frozen corpus](https://github.com/mqqz/fatoority/tree/main/fatoora-core/tests/fixtures/sdk-parity) records SDK outputs and checksums.

Contributors changing these behaviors should follow [validation testing](business-rules.md).

## QR correctness change and migration

Standard stamps omit Tag 9; simplified stamps require it. This follows the tag table in the [published May 2023 security standard](https://www.zatca.gov.sa/ar/E-Invoicing/SystemsDevelopers/Documents/20230519_ZATCA_Electronic_Invoice_Security_Features_Implementation_Standards_vF.pdf), section 4.1. That table lists Tags 7–8 generally. Section 2.2.1 assigns standard clearance stamping to the platform. Local standard signing remains an SDK preparation operation and does not imply clearance.

Signed parsing now verifies local cryptographic integrity and QR consistency. Existing Rust and binding signatures are unchanged. Consumers that previously imported altered, partially signed or historically generated standard documents containing Tag 9 will receive errors. Retain the original XML for diagnosis; use finalized parsing to inspect supported invoice fields. Correct source documents and sign again when authorized. Do not edit an already-cleared document to make it importable.

The signed QR accessor and CLI return the original embedded payload. They no longer construct it from normalized model totals. Certificate signature metadata is read from the certificate independently of Tag 9. Both monetary tags compare exact decimal values; the original XML and QR spelling remain unchanged.

Frozen SDK captures and their native SDK-profile expectations remain unchanged. `SDK-QR-004` separates exact monetary equivalence from the additional Tag 4 formatting check. See [QR comparison evidence](qr-correctness-evidence.md) for the current run and its limits.
