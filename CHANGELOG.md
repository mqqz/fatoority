# Changelog

- JavaScript enum values now serialize to their string value and display correctly with `String()`.

## [0.9.0] - 2026-12-30

**Breaking changes.** Review the [0.9 migration guide for your language](https://docs.fatoority.com/guides/migrate-0.9/).
Check credentials renewed with 0.8, logs containing credential errors and private key permissions first.

- **API clients** now distinguish compliance and production credentials after renewal, limit request duration
  and response size, and expose whether a failed submission may have reached ZATCA.
- **Invoice timestamps** default to Riyadh time. This preserves the local sale date between midnight and
  03:00, when UTC still falls on the previous day.
- **Issuance validation** checks a signed invoice against the expected chain position and signing certificate.

Shared changes use Rust and Python names. XML changes also apply to the CLI.

### Security and action needed

- **Credential renewal in 0.8.** Simulation and production normally return compliance credentials (HTTP 428).
  Version 0.8 treated them as production credentials. Reconstruct a `ComplianceCsid` with the same request ID,
  token and secret, validate your sample invoices and request production credentials before reporting or clearing.
- **Credential exposure in logs.** Unexpected credential responses could expose tokens and secrets in error
  messages. Treat affected credentials as compromised. Version 0.9 redacts these values.
- **CLI private key permissions.** For existing keys created with `fatoora csr --private-key` on Unix, run
  `chmod 600 key.pem`. New files restrict access to the owner. On Windows, files inherit directory permissions.
- The error details no longer have the cleared invoice.
- `quick-xml` 0.42 fixes RUSTSEC-2026-0194 and RUSTSEC-2026-0195, `roxmltree` is updated to 0.21.3, and `chrono`
  (RUSTSEC-2026-0543) is gone. The other built-in dependencies are updated past their known advisories.
- [XML resource limits](https://docs.fatoority.com/rust/reference/invoice-validation/#limits) bound parsing and validation work.
  Schema validation stops after 1,000 errors or 8 MiB of diagnostics and limits memory retained between documents.

### Breaking changes

#### API client

- `renew_csid` returns a typed outcome containing either compliance or production credentials.
  `prepare_renew_csid` returns a `RenewalRequest`. Missing fields or a conflict between HTTP status
  and `dispositionMessage` produce `api_renewal_response`.
- `ClearanceMode` is removed. The call decides the `Clearance-Status` header.
- `FATOORA_ZATCA_BASE_URL` no longer changes the address. If it is set, client construction requires an explicit endpoint.
- Defaults are a 60-second request timeout, a 10-second connection timeout (except in JavaScript) and a 16 MiB response limit.
- `accept_language` takes `en` or `ar`, also as `AR` or `ar-SA`. Another language, which silently meant English, is an error.
- A refused request for credentials is an API error with the HTTP status, and HTTP 401 an unauthorized error. Both were parse errors.
- An error of a request with an OTP is never transient, because ZATCA takes an OTP once. Without a complete response, its type
  is `api_credentials_response_lost`.
- A request that does not fit, such as one with credentials of another environment, is an invalid-input error with a
  `reason`, not an internal error.
- A successful response that is not UTF-8 is a parse error, `api_response_encoding`. A clearance with HTTP 208 stays a duplicate.
- If the body of an error response breaks off, the status decides the error. HTTP 400 and 409, and 303 for a clearance, stay
  read errors.
- HTTP 303 for a disabled clearance has the type `api_clearance_disabled`.
- If the body of a clearance duplicate cannot be read, reading the cleared invoice is an error. It was empty.
- `invalid_timeout` in the error details is `client_config` with a `reason`.

#### Dates and times

- The issue time is written in Riyadh time, also from text without a `Z`. Text with a `Z` stays in UTC. Read back, it has the
  offset of the invoice, except in Dart.
- Dates and times must have the exact form, also in XML. `2026-3-1`, `23:59:60` and `evaluated_at` with `+0300` are errors.
- The ZATCA check reads dates in Riyadh time, and states `evaluated_at` with `+03:00`. `BR-KSA-04` and `BR-KSA-98` were three
  hours off with a UTC clock.
- A time without an offset in a QR code is Riyadh time. A code that is three hours later than the invoice is `QR_TIMESTAMP`.
- Signing now defaults to the current timestamp. Version 0.8 used the invoice issue time. Re-signing can change the signed XML without changing the invoice hash.

#### Building and reading invoices

- `CsrProperties` checks the formats of ZATCA's guideline: VAT number, serial number, invoice type, and the TIN of a VAT group member.
- Set the seller or buyer before adding identifiers. Replacing a party now replaces its identifiers too. Previously, the invoice retained them.
- The reason of a credit or debit note is the first note of every payment means, and setting it late no longer deletes notes. Some
  notes that pass ZATCA's check gain one. Without payment means, the error kind is `missing` instead of `empty`.
- Building refuses a VAT amount above zero on a line without VAT, a VAT amount of an advance payment that does not fit its rate,
  and an invoice on which every line deducts an advance payment (`BR-CO-18`).
- It also refuses a blank purchase order, contract, identifier or seller name, and characters that XML cannot have. The builder trims
  identifiers, unit codes and payment codes to preserve XML round-tripping.
- The deprecated invoice VAT getter returns the first line’s category. Use the VAT breakdown for mixed invoices.
- Validation errors name the field to correct, with [new names](https://docs.fatoority.com/guides/migrate-0.9/#error-fields).
  A price base quantity of zero or less is a validation error.
- [Other changed errors](https://docs.fatoority.com/guides/migrate-0.9/#changed-errors): a signed invoice that was changed is `invoice_integrity`, a CSR that
  cannot be read `csr_decode`, and an invoice above a size limit `invoice_too_large`. Missing lines are `InvoiceLine`, and a missing or
  unknown VAT category on the first line `LineVatCategory`; both were `VatCategory`.

#### Validation

- Refused: a currency code with characters of a regular expression (`USD|SAR`), white space between elements that XML does
  not know, and `24:00:00` with a tiny fraction.
- XML errors: `xmlns:p=""`, a processing instruction named `XML` or with a colon in its name, and a reference such as `&#xD800;`, which was
  read as `U+FFFD`.
- `ValidationLayer` has two new values, for the invoice counter and the certificate.

### Added

- `validate_for_issuance`: the strict check. Besides the ZATCA check, it compares the counter, the previous hash and the certificate. The
  result and the error have a report to store.
- `ChainPosition`: the counter and previous hash of the next invoice, with `chain_position` on the builder and `ensure_chain_position` on an invoice.
- Client settings: timeout, connect timeout, largest response, endpoint, proxy, and `disable_sandbox_clearance`, with which the
  sandbox answers as if clearance were disabled. A production client only takes `https`, or `http` to the same machine.
- `should_resend_to_confirm` on errors and responses: true if sending the same signed XML again
  shows whether ZATCA has the invoice.
- Errors have the HTTP status, `is_unsent`, `is_transient`, `retry_after`, and an `outcome` if ZATCA decided about the invoice.
- `send` returns ZATCA's response as it came. `decode_response` reads it without the request, for example after a
  restart, also if the body is incomplete. The prepared request has the `operation` or environment to store with it.
- `match_cleared_invoice` checks that the cleared invoice is the one you sent. `verify_signature` checks its new signature, and
  `signer_certificate` shows who signed.
- `report_standard_invoice`, for the time that ZATCA has disabled clearance. It follows ZATCA's documents and the sandbox;
  [simulation and production could not be checked](https://docs.fatoority.com/development/clearance-disabled-evidence/).
- `certificate` on credentials, and `Certificate.from_binary_security_token`.
- `to_submission_json` and `from_submission_json`: the JSON that ZATCA receives.
- `prepayment` makes the line that deducts an advance payment. `build` adds up the prepaid amount if you do not set it.
- `sign_at`, `sign_xml_at` and `begin_signing_at` sign at a time that you give. `gross_amount` is the amount of a line with VAT.
- `Csr.from_pem`, `Csr.verify`, and `public_key` on a CSR, a signing key and a certificate, to see that saved files belong
  together. `PublicKey` can be written as SPKI or SEC1, and `public_key_spki_der` works for any certificate.
- Signed build provenance for the npm package and the archives: `gh attestation verify FILE --repo mqqz/fatoority`.

### Fixed

- Signed invoices with a blank note, buyer name or part of an address can be read again.
- The ZATCA check accepts more than 315 standard-rated lines, and reports a problem with a VAT category once.
  It also gives findings for issue dates in years up to 999999.
- Reusing prepared UBL content models reduced repeated schema validation of a sample invoice from about 4.8 ms to 0.13 ms.
- The schema check accepts Base64 that is wrapped in lines, and times with very long fractions. The message for a wrong amount has the value and its place.
- Signing works with certificates that state a default value, such as `critical FALSE`.
- The invoice hash is right for XML with rare line ends: an old Mac line end next to a reference, or a CR in a processing
  instruction. Invoices from the builder were always right.
- Very large amounts with zeros at the end can be read. Validation errors have the line and the amounts in more cases.
- The native client sends one request for each call, also if an HTTP/2 server refuses it, and never uses the system proxy for a plain
  `http` address. `NO_PROXY` ignores the case of host names, and Windows proxy settings for each protocol and with wildcards work.
- The native client offers post-quantum key exchange first, except on Android. The first TLS message is about 1.5 KB, which a
  few old firewalls cannot handle.

### Deprecated

These still work and give the same values, and a later release will remove them. See
[the replacements](https://docs.fatoority.com/guides/migrate-0.9/#deprecated).

- `hash` on an invoice, and `hash_xml`: use `compute_invoice_hash`
- `decode(status, body)` on prepared requests: use `decode_response`
- `vat_category` of an invoice and its builder: read the VAT breakdown

### Rust (`fatoora-core`)

- Breaking: `fatoora_core::Timestamp` and `IssueTimestamp` replace `InvoiceTimestamp` and the types of `chrono`. The feature
  `chrono` is removed.
- Breaking: saved credentials have a `kind` and only load as that. Formats without field names, such as `bincode`, need `LegacyCsidCredentials`
  for records of 0.8.
- Breaking: `InvoiceData` of 0.6 or earlier with a discount or charge may not load. JSON of the invoice types needs every
  field that is not optional, and an issue date and time that fit the moment. Saved `evaluated_at` is in Riyadh time.
- Breaking in `ZatcaError`: `InvalidTimeout` is `ClientConfig`, `ClientState` and `ClearedInvoice` have a typed problem, a
  failed connection is `ConnectFailed`, and `ResponseEncoding`, `ResponseTooLarge`, `RenewalResponse`, `CredentialsResponseLost` and `ClearanceDisabled` are new.
- Breaking: `ParseError::Integrity`, `CsrError::Decode` and `SigningError::TooLarge` replace less exact errors.
- Breaking: `HttpResponseError::validation_response()` is never accepted. Only a 2xx status can be, and HTTP 400 can only be rejected or unknown.
- Breaking: `info_messages` returns a slice, and `MessageList` is removed. `ZatcaClient::new` also takes an `Environment`, so an argument with an
  inferred type needs one.
- Breaking: removed are `From<AllowanceCharge> for DocumentAdjustment` (use `InvoiceBuilder::adjustment`), the default of `XmlFormat` and
  `invoice::QrPayload`. `to_xml` refuses more than 100,000 elements. `InvoiceField` has new variants, so its order and numbers changed.
- `ValidationResponse`, `ZatcaValidationReport` and `ValidationReport` are `#[must_use]`.
- Added: `from_xml` and `from_file` on both invoice types, `ZatcaError::code`, and fields of `ZatcaFinding`. `InvoiceType` is `Copy`.
- `Debug` of invoices, builders, pending signatures, responses and HTTP errors no longer has invoices or bodies. Of an `IssuanceValidationError` it has
  each finding, not the whole report. A `NetworkError` names its cause.
- Deprecated: the parse functions in `invoice::xml::parse`, the identifier methods of `InvoiceBuilder` (use `Party::identifier`),
  `LineItem::from_totals` and `LineItem::try_from_parts` (use `LineItem::builder`).

### Python

- Breaking: equal `PublicKey` objects compare equal, so a set or dict keeps one. `add_item` also checks a line that was read from another invoice.
- Added: prepared requests on both clients, `Party(identifiers=...)` in place of the deprecated `add_seller_identifier` and
  `add_buyer_identifier`, and wheels for CPython 3.14.
- Fixed: `AsyncZatcaClient` keeps the HTTP status if a response breaks off. Building from source works with `CARGO_TARGET_DIR`.

### JavaScript and TypeScript

- Breaking: `new` throws a `TypeError` for a class without a public constructor. It gave an empty object.
- Breaking for TypeScript: classes and enums with the same shape no longer stand in for each other, so test doubles need a cast. `.value` of
  an enum has a string-literal type.
- Breaking: a redirect is an `ApiError` with its status. In a browser it is a `NetworkError` that is not transient.
- Breaking: reading 0.8 properties, such as `secret`, from a renewal outcome throws an error that has the outcome.
- Breaking: these throw instead of giving a wrong result: a counter outside 64 bits, an `ArrayBuffer` for bytes, a
  status outside 0 to 65535, and a wrong `evaluatedAt` or a `Date` as the options of `Xml.validateZatca`.
- Added: lists such as `results.warnings()`, a `Date` as the issue time, prepared requests on the ordinary client, default arguments, and
  `types` in `package.json`. The lengths and index methods are deprecated.
- Fixed: large counters are no longer negative, and a wrong argument is named in the error.
- The first schema check takes 0.17 instead of 0.4 seconds. The WASM file has 1.70 MB with gzip, up from 1.61 MB. The `license` field is
  `MIT OR Apache-2.0`; the ZATCA rules keep [their own terms](THIRD_PARTY_NOTICES.md).

### C#, Kotlin and Java

- Breaking: `ValidateZatca` takes `ZatcaValidationOptions` instead of JSON text.
- Breaking in C#: a number that is not in an enum is an `ArgumentOutOfRangeException`. It could be taken for production.
- Added: lists of plain copies, such as `results.Warnings`. The lengths and index methods are deprecated.
- Added: the issue time as `DateTimeOffset` or `OffsetDateTime`. In C# also default arguments and documentation in the editor.

### Dart and Flutter

- Breaking: `ZatcaClient.timeout` is never null.
- `SignedInvoice.invoiceHash` replaces the deprecated `signedHash`. A response that breaks off keeps its HTTP status.
- `LICENSE` has only the MIT and Apache 2.0 licenses. The other notices are in `NOTICES`.

### C and C++

- Breaking: the constants `FATOORA_CLEARANCE_DISABLED` and `FATOORA_CLEARANCE_ENABLED` are removed. The renewal outcome is an opaque
  `FatooraRenewalOutcome`.
- Added: `fatoora_xml_validate_zatca_with_previous_invoice_hash`, without JSON, and one `send` function for each kind of request.
- Fixed: an empty `{}` for bytes no longer aborts a C++17 program. The archives have `examples/c/external_signing.c`.
- The Linux archive needs glibc 2.28 instead of 2.38, so it also works on Ubuntu 20.04 and 22.04, Debian 12 and RHEL 8.

### CLI (`fatoora-cli`)

- [What a script has to change](https://docs.fatoority.com/cli/upgrading/0.9/), such as a comparison of signed files.
- Added: `cert-info --credentials credentials.json --format pem` saves the certificate from ZATCA's response, and never prints the token or the secret.
- `--help` describes every command.
- The Linux archive needs glibc 2.28 instead of 2.34.

## [0.8.0] - 2026-12-24

**Breaking changes.** Upgrade language packages and native libraries together.
See the [0.7 to 0.8 migration guide](https://docs.fatoority.com/guides/migrate-0.8/) for examples in each language.

- Rust, the CLI and all bindings support two-step signing of invoices, XML and CSRs with an HSM, cloud KMS or other external signer.
- This release introduces the Dart and Flutter package and adds certificate inspection.
- The API distinguishes duplicates of accepted invoices and flags errors eligible for retry.

### Rust (`fatoora-core`)

#### Added

- Two-phase signing for keys held in an HSM, cloud KMS or other external
  signer: `FinalizedInvoice::begin_signing`, `invoice::xml::begin_signing` and
  `CsrProperties::begin_signing` return `PendingInvoiceSignature`,
  `PendingXmlSignature` and `PendingCsrSignature`. Each exposes `prehash()`, the
  exact 32 bytes ECDSA signs, and `finish_der` / `finish_raw`, which verify the
  signature against the expected public key before assembling the result.
- `certificate::Certificate` with metadata getters (subject, issuer, serial
  number, validity period, VAT number and invoice-type flags from the SAN, with
  `permits_standard_invoices()` / `permits_simplified_invoices()`),
  `certificate::PublicKey` (SPKI DER/PEM and SEC1) and `CertificateError`.
- `InvoiceSigner::new(Certificate, csr::SigningKey)` and `InvoiceSigner::certificate()`.
- `CsrError::InvalidSignature`.
- `InvoiceOutcome::Duplicate`: HTTP 208 from clearance and HTTP 409 from
  reporting mean ZATCA already accepted an invoice with the same hash.
  `ensure_accepted()` passes for it.
- `ZatcaError::is_transient()`: true for transport failures, failed body reads,
  HTTP 429 and 5xx, where resending the same signed invoice is safe. Error
  details for API errors carry the same flag as `transient`. The client still
  never retries on its own.

#### Changed (breaking)

- A reporting HTTP 409 returns `Ok(ValidationResponse)` with outcome
  `Duplicate`, even when the body is empty or says `NOT_REPORTED`, instead of
  `ZatcaError::Response`. A clearance 208 is `Duplicate` instead of being
  classified from its body.
- Transport failures and timeouts are `ZatcaError::NetworkError` instead of
  `ZatcaError::Http` (`ErrorKind::Network` either way).
- Compliance and production CSID issuance report HTTP 5xx as
  `ZatcaError::ServerError` (as renewal already did) and every credential
  endpoint reports HTTP 429 as `ZatcaError::Response`, both `ErrorKind::Api`,
  instead of `ZatcaError::InvalidResponse` (`ErrorKind::Parse`).
- A credential response whose body fails to arrive after a success status
  (or a renewal 428) is `ZatcaError::ResponseRead` (`ErrorKind::Network`,
  transient) instead of `ZatcaError::InvalidResponse`. Error statuses still
  decode from the status alone.
- Every `InvoiceSigner` constructor rejects a private key that does not match
  the certificate; previously the mismatch surfaced when signing.
- Signing, software or external, rejects a certificate that is expired or not
  yet valid at the current time. On WASM, the host supplies the time.
- `InvoiceSigner::certificate_pem()` and `certificate_der()` are replaced by
  `signer.certificate().to_pem()` and `to_der()`, which cannot fail.
- `CsrProperties::new` takes a `CsrFields` struct with named fields instead of
  nine positional `String`s. The validation rules are unchanged.
- `CsrError::Validation` gains `field`, the name of the field that failed.
- `impl From<String> for CsrError` is removed.

#### Removed

- The `fatoora-derive` crate. Its only use was generating
  `CsrProperties::new`, which is now written by hand. `fatoora-core` 0.8 no
  longer depends on it, and no further versions will be published.

### CLI (`fatoora-cli`)

#### Added

- `fatoora prehash` prints the prehash for an invoice (`--invoice`, `--cert`)
  or CSR (`--csr-config`, `--public-key`) as base64 (default), hex or raw bytes.
- `sign --signature FILE --signature-format der|raw` and
  `csr --public-key FILE --signature FILE --signature-format der|raw` complete
  signing with an external signature. Existing flags are unchanged.
- `csr --env` selects the certificate template environment (default `non-production`, as before).
- `fatoora cert-info` prints a certificate's subject, issuer, validity and ZATCA fields.

### Bindings (Python, JavaScript/TypeScript, Kotlin/Java, C#/.NET, C/C++, Dart/Flutter)

#### Added

- The official Java SDK comparison harness (`bench/java`), recorded
  hashing/signing/validation benchmarks for the Java bindings, and reproduction
  instructions.
- Dart and Flutter bindings, published as `fatoority` on pub.dev for Android,
  iOS, macOS, Windows and Linux. They cover building, signing, validation, CSRs
  and asynchronous API requests, and need no Rust toolchain. See the
  [Dart reference](https://docs.fatoority.com/reference/bindings/dart/).
- `Certificate` (PEM/DER parsing and encoding; subject, issuer, serial number,
  validity period, VAT number, invoice-type flags and the `permits_*` checks)
  and `PublicKey` (SPKI DER/PEM, SEC1).
- Two-phase signing: `begin_signing` / `beginSigning` on finalized invoices,
  invoice XML (`begin_signing_xml` in Python, `Xml.beginSigning` elsewhere) and
  CSR properties returns `PendingInvoiceSignature`, `PendingXmlSignature` or
  `PendingCsrSignature`. The prehash is a native byte array (`bytes`,
  `Uint8Array`, `byte[]`, `ByteArray`, a C byte view); `finish_der` /
  `finish_raw` consume the pending object, even on failure.
- `InvoiceSigner` from a `Certificate` and `SigningKey` (`InvoiceSigner(...)`
  in Python, `create` / `Create` elsewhere) and `signer.certificate`.
- `InvoiceOutcome.Duplicate` (`DUPLICATE` in Python, `FATOORA_OUTCOME_DUPLICATE`
  in C) and a `transient` field in API error details. JavaScript transport
  failures set it too, except when the caller's `AbortSignal` cancelled the
  request (an expired `AbortSignal.timeout` stays transient).

#### Changed (breaking)

- `certificate_pem` / `certificate_der` (and `certificatePem`, `CertificatePem`,
  `getCertificatePem()`, `certificateDer()`, `fatoora_invoice_signer_certificate_pem`
  / `_der`) are replaced by `signer.certificate`, which returns a `Certificate`.
- Signer construction rejects a mismatched key, and signing rejects a
  certificate outside its validity period, as in Rust.
- A reporting 409 returns a response with the duplicate outcome instead of
  throwing, and a clearance 208 is a duplicate, as in Rust.
- `csr_validation` error details gain `field`, the property that failed (for
  example `invoice_type`). Constructor signatures are unchanged.
- JavaScript passes the host's current time for that check; `InvoiceSigner.sign`,
  `signXml` and `beginSigning` keep their signatures. The raw WASM exports take
  the time explicitly (`*_at`).

#### Fixed

- The Kotlin/Java sources JAR no longer contains the native libraries, which made
  it 15 MB. The main JAR is unchanged.

## [0.7.0] - 2026-11-18

The breaking 0.7 release. It removes every name deprecated in 0.6, gives the
bindings one error hierarchy with the same names in every language, and returns
every bridge string as a plain or nullable string instead of a `Text` handle.
Kotlin/Java and C# client timeouts take durations, the JavaScript client
requires a `ClearanceMode`, C# and JavaScript return bytes as `byte[]` and
`Uint8Array`, and Python gains an `asyncio` client and drops Python 3.9. Upgrade
language packages and native libraries together.

Migration guides with before-and-after code for each language:
[overview](https://docs.fatoority.com/guides/migrate-0.7/),
[Rust](https://docs.fatoority.com/guides/migrate-0.7/rust/),
[Python](https://docs.fatoority.com/guides/migrate-0.7/python/),
[JavaScript/TypeScript](https://docs.fatoority.com/guides/migrate-0.7/javascript/),
[Kotlin/Java](https://docs.fatoority.com/guides/migrate-0.7/kotlin/),
[C#/.NET](https://docs.fatoority.com/guides/migrate-0.7/csharp/) and
[C/C++](https://docs.fatoority.com/guides/migrate-0.7/c/).

### Rust (`fatoora-core`)

#### Changed (breaking)

- `InvoiceData` no longer stores the 0.5 aggregate fields
  `invoice_level_discount`, `invoice_level_charge`, `adjustment_vat_rate` and
  `allowance_reason`; document-level allowances and charges live only in
  `adjustments()`. The getters `invoice_level_discount()`,
  `invoice_level_charge()` and `allowance_reason()` stay and are computed from
  the entries. Data serialized by 0.5 or 0.6 still loads: aggregate amounts with
  no entries become equivalent `AllowanceCharge` entries in the single VAT group
  the old totals used, with the old reason (or `"discount"`/`"charge"`), and
  render the same XML and hash. Loading such data fails if the document VAT
  category (and `adjustment_vat_rate`) matches no line group or more than one,
  where 0.6 failed to compute its totals. A reason with zero amounts needs no
  unique group and takes the rate from `adjustment_vat_rate` or the first line
  in the category, as 0.6 did. One output differs: if that rate belongs to no
  line, 0.6 wrote an allowance at a rate with no VAT subtotal, which fatoority's
  own XML parser rejects; 0.7 adds a zero VAT subtotal for it. Aggregate fields
  next to non-empty `adjustments` are ignored. JSON and other human-readable
  formats no longer write the four fields, so `InvoiceData` JSON written by 0.7
  does not load in 0.6; bincode and other compact formats keep the 0.6 layout
  and stay readable in both directions.
- `ZatcaClient::with_timeout` with a zero timeout returns the new
  `ZatcaError::InvalidTimeout` (`ErrorKind::InvalidInput`, details type
  `invalid_timeout`) instead of `ZatcaError::ClientState`
  (`ErrorKind::Internal`). The FFI constructor reports it with the
  invalid-input code, so Kotlin/Java and C# throw `InvalidInputException` and C
  returns `FATOORA_INVALID_INPUT`. Python still raises `ValueError` before
  calling native code.

#### Removed

Every item deprecated in 0.6 is removed. Each had a replacement in 0.6; see the
[Rust migration guide](https://docs.fatoority.com/guides/migrate-0.7/rust/).
The `fatoora-ffi` bridge, the CLI and the generated C, C++ and Diplomat
bindings had no deprecated items.

- Configuration and API client: `config::EnvironmentType` (use
  `Environment`); `ZatcaClient::post_csr_for_ccsid`, `post_ccsid_for_pcsid`,
  `prepare_post_csr_for_ccsid` and `prepare_post_ccsid_for_pcsid` (use
  `request_compliance_csid`, `request_production_csid` and their `prepare_*`
  forms).
- CSR: `CsrProperties::from_properties_str` and `parse_csr_config` (use
  `str::parse`), `parse_csr_config_file` (use `CsrProperties::from_file`).
- Invoice builder: `adjustment` (use `allowance`/`charge` with
  `DocumentAdjustment::from`), the aggregate setters `invoice_level_discount`,
  `invoice_level_charge` and `allowance_reason` (use `allowance`/`charge`
  entries with an explicit VAT category and rate, and
  `DocumentAdjustment::with_reason`), and `payment_means_code` (use
  `payment_means(PaymentMeans::new(code))`). The `InvoiceData` getters of the
  same names stay, and serialized invoice data with aggregate amounts still
  loads.
- Invoice values: `invoice::InvoiceTotalsData` (use `InvoiceTotals`),
  `PaymentMeans::instruction_note` (use `with_instruction_note`),
  `Adjustment::allowance_charge_reason`, `allowance_charge_reason_code`,
  `calculation_base_amount` and `calculation_percentage` (use `reason`,
  `reason_code`, `base_amount` and `percentage`), and
  `VatBreakdown::without_vat_rate` (use `omit_vat_rate`).
- Validation and hashing: `validation::validate_xml_invoice_from_str`,
  `validate_xml_invoice_report_from_str` and `validate_zatca_invoice_from_str`
  (use `Validator::validate_xml`, `validate_xml_report` and `validate_zatca`);
  `sign::invoice_hash_base64_from_xml_str` (use `invoice::hash_xml`); and
  `FinalizedInvoice::hash_base64` / `SignedInvoice::hash_base64` (use `hash`,
  which returns an `InvoiceHash`).

### Bindings (`fatoora-ffi`)

#### Changed (breaking)

- The `Text` string handle is removed from every binding: the JavaScript
  package root and `fatoority/raw` no longer export it, and the C#
  `Fatoora.Text`, Kotlin `com.fatoora.raw.Text`, C++ `fatoora::Text` and Python
  `fatoora._native.Text` classes are gone. Every string the bridge returns is a
  plain string or a nullable string (`str | None`, `string | null`, `String?`,
  `string?`, `std::optional<std::string>`, or a `NULL` C string). The idiomatic
  APIs and the C facade keep their signatures; the raw C++ and Kotlin classes
  return strings where they returned `Text`. An optional string containing NUL
  is returned unchanged instead of failing, except in C, which still reports
  `FATOORA_INVALID_INPUT`.
- Errors form one hierarchy with the same names in every language: a base
  `FatooraError` (Python, JavaScript) or `FatooraException` (C#, Kotlin/Java),
  an `ErrorKind` enum mirroring `fatoora_core::ErrorKind`, and one subclass per
  kind (`InvalidInputError`/`InvalidInputException`, ...,
  `ApiError`/`ApiException`). Every error carries its code, kind, message and
  details, and `FatooraError.from_code` / `fromCode` / `FromCode` creates the
  subclass for a code. The renames, with no aliases, are listed under each
  language below.

### Python (`fatoority` on PyPI)

#### Added

- `AsyncZatcaClient`, an `asyncio` ZATCA client with the methods of
  `ZatcaClient` as coroutines, the same arguments, results and errors, and a
  `timeout=` option. The core prepares and decodes each request; httpx sends it
  (never following redirects), through an `httpx.AsyncClient` you pass as
  `http_client=` or one the client creates and closes. httpx comes from the new
  optional `fatoority[async]` extra; `import fatoora` does not need it.

#### Changed (breaking)

- Drop support for Python 3.9, which reached end of life in October 2025. The
  package now requires Python 3.10 or newer and no longer ships `cp39` wheels.
- Error renames: `FfiError` → `FatooraError`, `FfiErrorKind` → `ErrorKind`,
  `fatoora.errors.error_class_for_code` → `FatooraError.from_code`; error
  constructors take `code` and `details` as keyword-only arguments and a
  subclass supplies its own code.

#### Removed

Every name deprecated in 0.6 is removed, with no compatibility aliases, so
nothing in the package emits a `DeprecationWarning` any more. Each had a
replacement in 0.6; see the
[Python migration guide](https://docs.fatoority.com/guides/migrate-0.7/python/).

- Module names: `Signer`, `CsidCompliance`, `CsidProduction`,
  `AllowanceCharge`, `DocumentReference`, `VatId` and `OtherId` (use
  `InvoiceSigner`, `ComplianceCsid`, `ProductionCsid`, `Adjustment`,
  `OriginalInvoiceRef` and `Identifier`); `parse_finalized_invoice_xml[_file]`,
  `parse_signed_invoice_xml[_file]`, `invoice_hash_base64_from_xml_str`,
  `validate_xml_invoice_from_str` and `validate_zatca_invoice_from_str` (use
  `FinalizedInvoice`/`SignedInvoice.from_xml`/`from_file`, `hash_xml`,
  `validate_xml` and `validate_zatca`).
- Factories: the `.new(...)` classmethods of `InvoiceBuilder`,
  `LineItemBuilder`, `CsrProperties`, `ComplianceCsid`, `ProductionCsid`,
  `Address`, `PaymentMeans` and `OriginalInvoiceRef`,
  `InvoiceBuilder.new_with_reference`, and `Adjustment.amount(...)` /
  `Adjustment.percentage(...)` (use the constructors and
  `Adjustment.percent_of`); `CsrProperties.from_properties_str`,
  `parse_csr_config` and `parse_csr_config_file` (use `from_str`/`from_file`).
- Invoice builder: `flags`, `set_note`, `set_note_without_language`,
  `set_payment_means_code`, `set_tax_exemption`, `add_document_adjustment` and
  the aggregate setters `set_allowance`, `invoice_level_discount`,
  `invoice_level_charge` and `allowance_reason` (use `set_flags`, `add_note`,
  `add_payment_means`, `add_tax_exemption`, `add_allowance` and `add_charge`).
- Values and invoices: `Adjustment.value`, `percent` and
  `with_supplied_amount`; tuple unpacking and indexing of `Identifier` and
  `(value, scheme)` tuples as identifier input (now a `TypeError`); the no-op
  `close()` and `with` on the value dataclasses; `to_xml()`, `into_xml()` and
  `hash_base64()` on invoices (use `xml` and `hash()`).
- API client: `post_csr_for_ccsid` and `post_ccsid_for_pcsid` (use
  `request_compliance_csid` and `request_production_csid`), and the
  `clearance_status=bool` keyword of `report_simplified_invoice` and
  `clear_standard_invoice` (`clearance=ClearanceMode...` is now required).

### JavaScript / TypeScript (`fatoority` on npm)

#### Changed (breaking)

- `ZatcaClient.reportSimplifiedInvoice` and `ZatcaClient.clearStandardInvoice`
  require a `ClearanceMode` for the `Clearance-Status` header, like every other
  binding. Booleans, the variant names `'Enabled'`/`'Disabled'` and an omitted
  argument (which defaulted to `false` for reporting and `true` for clearance)
  reject with a `TypeError`. The parameter is renamed `clearanceStatus` ->
  `clearanceMode`, matching the `fatoority/raw` `prepare*` methods, and the
  `ClearanceModeInput` type is removed.
- `Bytes.asSlice()`, which returned a copied `number[]`, is replaced by
  `Bytes.toUint8Array()`, which returns a new `Uint8Array`, in the package root
  and `fatoority/raw`. Byte parameters (`SigningKey.fromDer`, `Csr.fromDer`,
  `InvoiceSigner.fromDer`, prepared requests' `decode`) are typed
  `Uint8Array | readonly number[]` instead of `Array<number>`, so a
  `Uint8Array` or Node.js `Buffer` passes without conversion.
- Error renames: `ErrorCode` → `ErrorKind` (string values matching
  `error.kind`), `errorClassForCode` → `FatooraError.fromCode`, and
  `TransportError` is removed: fetch, cancellation and body-read failures throw
  `NetworkError` with the host error in `cause` and `details` in the library
  schema (`network`, or `api_response_read` with `http_status` in place of
  `httpStatus`).

#### Removed

Every name marked `@deprecated` in 0.6 is removed from the package root and
`fatoority/raw`; see the
[JavaScript migration guide](https://docs.fatoority.com/guides/migrate-0.7/javascript/).

- `new_` on every class with a Rust `new` constructor (use `create`).
- `Adjustment.percentage(base, percent)`, `adjustment.withSuppliedAmount`,
  `adjustment.percent()` and `withoutVatRate()` on `AllowanceCharge` and
  `VatBreakdown` (use `Adjustment.percentOf`, `suppliedAmount`, the
  `percentage` property and `omitVatRate()`).

### Kotlin / Java (`com.fatoora`)

#### Changed (breaking)

- `ZatcaClient.withTimeout(config, timeout)` takes a `java.time.Duration`, plus
  a Kotlin-only `kotlin.time.Duration` overload
  (`ZatcaClient.withTimeout(config, 30.seconds)`), instead of a `Long`
  millisecond count. The millisecond overload is removed. As in Python, the
  timeout is rounded up to whole milliseconds; zero, negative and
  over-4294967.295-second timeouts throw `IllegalArgumentException` before
  reaching the native library.
- Raw Kotlin: `ValidationResponse.clearedInvoiceXml()` and
  `SignedInvoice.zatcaKeySignature()` in `com.fatoora.raw` return a plain
  string and fail when the value is absent; check the new
  `clearedInvoiceXmlPresent()` and `zatcaKeySignaturePresent()` first. The
  `com.fatoora` facade still returns one nullable string.
- Error renames: `BindingException` → `FatooraException`, which gains a public
  `fromCode` factory.
- `Bytes.asSlice()` is renamed `Bytes.toByteArray()`, matching C#
  `Bytes.ToArray()` and JavaScript `Bytes.toUint8Array()`; it still returns an
  independent copy.

#### Removed

Every `@Deprecated` member of the `com.fatoora` facade is removed (both
`com.fatoority:fatoority` and `fatoority-android`); see the
[Kotlin/Java migration guide](https://docs.fatoority.com/guides/migrate-0.7/kotlin/).

- Getter functions superseded by properties, such as `address.city()` and
  `totals.payableAmount()` (read `address.city` in Kotlin or
  `address.getCity()` in Java). Optional text is a `String?` property instead
  of a closeable `Text`, and amounts are `BigDecimal` instead of `String`.
- `String` overloads of every amount, quantity and rate parameter (pass
  `java.math.BigDecimal`).
- Renamed aliases: `Adjustment.percentage(base, percent)` (use `percentOf`),
  `withSuppliedAmount` (use `suppliedAmount`), the `percent` property (use
  `percentage`), and `AllowanceCharge`/`VatBreakdown.withoutVatRate` (use
  `omitVatRate`).
- The `Boolean` overloads of `reportSimplifiedInvoiceAsync` and
  `clearStandardInvoiceAsync` (pass a `ClearanceMode`).
- The `com.fatoora.Text` class, which only the removed getter functions
  returned (optional text properties are `String?`).

### .NET (`Fatoority` NuGet package)

#### Changed (breaking)

- `ZatcaClient.WithTimeout(config, timeout)` takes a `TimeSpan` instead of a
  `uint`. The millisecond overload is removed. As in Python, the timeout is
  rounded up to whole milliseconds; zero, negative and over-4294967.295-second
  timeouts throw `ArgumentOutOfRangeException` before reaching the native
  library.
- `Bytes.AsSlice()`, which returned a disposable `DiplomatBorrowedSpan<byte>`
  view, is replaced by `Bytes.ToArray()`, which returns a new `byte[]` that
  stays valid after its owner is disposed. No `Fatoora.Diplomat` byte-view type
  is public any more.
- Error renames: `FfiException` → `FatooraException`, `FfiErrorKind` →
  `ErrorKind`, `FfiException.Create` → `FatooraException.FromCode`; subclass
  constructors drop the redundant `code` argument, and the old message-only
  `FatooraException` constructors are removed.

#### Removed

Every `[Obsolete]` member is removed; see the
[C# migration guide](https://docs.fatoority.com/guides/migrate-0.7/csharp/).

- `New` on `Address`, `AllowanceCharge`, `Config`, `CsrProperties`,
  `InvoiceBuilder`, `InvoiceLineItem`, `LineItemBuilder`,
  `OriginalInvoiceRef`, `PaymentMeans`, `TaxExemption` and `VatBreakdown`
  (use `Create`).
- `Adjustment.WithSuppliedAmount` (use `SuppliedAmount`), the
  `Adjustment.Percent` property (use `Percentage`), and `WithoutVatRate()` on
  `AllowanceCharge` and `VatBreakdown` (use `OmitVatRate()`).

### C and C++

#### Changed (breaking)

- C++: `ValidationResponse::cleared_invoice_xml` and
  `SignedInvoice::zatca_key_signature` return a plain string and fail when the
  value is absent; check the new `cleared_invoice_xml_present()` and
  `zatca_key_signature_present()` first. Every other optional C++ string is a
  `std::optional<std::string>`, and the C facade still returns one nullable
  string.

### CI and internal

- Bindings are generated with Diplomat 0.17.0 (`diplomat` 0.17.0,
  `diplomat-runtime` 0.16.1). The C# generator moves to current upstream
  Diplomat plus the opt-in `diplomat_str_as_string` option; the Kotlin generator
  moves to the `v0.17.0` tag.
- The C# and Kotlin generators support optional string returns (a
  `DiplomatWrite` method returning `Option<()>`); the Kotlin patch frees the
  write buffer when the result is absent. The C facade rejects any string
  output containing NUL.
- Every FFI string return writes into a `DiplomatWrite`; the `Text` opaque
  and its special cases in the C, C#, Kotlin, JavaScript and Python facades are
  removed. A fallible optional string is an `x_present`/`x` pair that the
  generators merge into one nullable string (see
  `docs/development/diplomat.md`).
- Lockfile security updates: `bytes` 1.12 and `rand` 0.9.5 in every Cargo
  lockfile, `rustls` 0.23.46 and `rustls-webpki` 0.103.17 in the fuzz and
  xsd-compat lockfiles, and Pygments 2.21.0 and pytest 9.2.0 in the Python dev
  lock. The stale, unused `fatoora-core/Cargo.lock` is removed.
- CI retries the Android instrumentation tests once on a fresh emulator.

## [0.6.0] - 2026-11-18

The breaking 0.6 release. `fatoora-core` renames items for consistency and
replaces strings and Booleans with typed values; the `fatoora-ffi` bridge and
every language package now mirror the core names and take enums instead of
integer codes, and validation no longer takes a `Config`. Upgrade language
packages and native libraries together.

Migration guides with before-and-after code for each language:
[overview](https://docs.fatoority.com/guides/migrate-0.6/),
[Rust](https://docs.fatoority.com/guides/migrate-0.6/rust/),
[Python](https://docs.fatoority.com/guides/migrate-0.6/python/),
[JavaScript/TypeScript](https://docs.fatoority.com/guides/migrate-0.6/javascript/),
[Kotlin/Java](https://docs.fatoority.com/guides/migrate-0.6/kotlin/),
[C#/.NET](https://docs.fatoority.com/guides/migrate-0.6/csharp/) and
[C/C++](https://docs.fatoority.com/guides/migrate-0.6/c/).

In `fatoora-core`, renamed items keep their old names as deprecated aliases
until 0.7 (see "Deprecated"); items whose type, signature or fields changed in
place have no deprecation period (see "Changed (breaking)"). The Python package
keeps its renamed 0.5 names as deprecated aliases until 0.7, and the Kotlin/Java
facade keeps its 0.5 getter functions and `String` amount overloads, and the
JavaScript package keeps `new_` as an alias of `create` (its getters becoming
properties is a hard break, as in Python). The JavaScript,
Kotlin/Java and C# packages also keep deprecated aliases for the bridge members
renamed to the core names (`percentage` → `percent_of`,
`with_supplied_amount` → `supplied_amount`, `percent` → `percentage`,
`without_vat_rate` → `omit_vat_rate`), and C# keeps `New` as an alias of
`Create`. The C facade changes without aliases.

### Rust (`fatoora-core`)

#### Added

- `api::{ComplianceCsid, ProductionCsid}` aliases for
  `CsidCredentials<Compliance>` and `CsidCredentials<Production>`.
- `api::ClearanceMode::{Enabled, Disabled}` for the `Clearance-Status`
  request header (`1`/`0`), with `From<bool>`.
- `api::{ReportingStatus, ClearanceStatus, ValidationStatus, MessageType}`:
  non-exhaustive enums for ZATCA response status values. Each has an
  `Other(String)` variant that keeps unrecognized values verbatim, `as_str()`,
  `Display`, infallible `From<&str>`/`From<String>`/`FromStr`, and serializes
  as the plain wire string.
- `impl FromStr for CsrProperties` (`text.parse::<CsrProperties>()`) and
  `CsrProperties::from_file(path)`.
- `invoice::validation::Validator`, the single entry point for local
  validation: `validate_xml(xml)` (UBL XSD only), `validate_xml_report(xml)`
  (XSD findings as a `ValidationReport`) and `validate_zatca(xml, options)`
  (full local ZATCA profile). It needs no `Config`; validation does not depend
  on the ZATCA environment.
- `invoice::hash_xml(xml)`, returning the invoice hash as an `InvoiceHash`
  (the base64 SHA-256 of the canonicalised invoice, ready to pass on as the
  next invoice's previous invoice hash).
- `FinalizedInvoice::hash()` and `SignedInvoice::hash()`, returning
  `Result<InvoiceHash, SigningError>`: the same digest as `hash_base64()`, typed
  so it can be passed straight to `InvoiceBuilder::previous_invoice_hash` or
  `ZatcaValidationOptions::previous_invoice_hash`.
- `AsRef<str>`, `FromStr`, `TryFrom<&str>` and `TryFrom<String>` for
  `InvoiceTime`, matching the other validated wrappers.
- `invoice::AdjustmentKind::{Allowance, Charge}`, with `is_charge()`,
  `is_allowance()`, `from_charge_indicator(bool)` and `charge_indicator()`
  mapping to UBL `cbc:ChargeIndicator`.
- `DocumentAdjustment::{omit_vat_rate(), has_vat_rate(),
  with_tax_category_count(count)}` and `impl From<AllowanceCharge> for
  DocumentAdjustment`, so `InvoiceBuilder::allowance`/`charge` can express
  everything `adjustment(AllowanceCharge)` could.
- `omit_vat_rate()` as the one name for omitting a VAT rate: new on
  `LineItem` (returns `Result`), `VatBreakdown` (returns `Result`; replaces
  `without_vat_rate`), `AllowanceCharge` (returns `Self`; `build` checks it)
  and `DocumentAdjustment`. `AllowanceCharge` and `DocumentAdjustment` gain
  `has_vat_rate()`, which `LineItem` and `VatBreakdown` already had.
- Constructors, getters and `with_*` setters for the invoice value types whose
  fields are now private (see "Changed (breaking)"):
  - `Address::new(country_code, city, street, building_number, postal_code)`
    with `with_province`, `with_additional_street`, `with_additional_number`
    and `with_district`. The existing getters are unchanged.
  - `TaxExemption::{with_reason_code, with_reason}` (start from
    `TaxExemption::default()`) and getters `reason_code()`, `reason()`.
  - `PaymentMeans::{with_instruction_note, with_payee_financial_account}` and
    getters `code()`, `instruction_notes()`, `payee_financial_account()`.
  - `PaymentAccount::{with_payment_account_identifier, with_payment_terms}`
    (start from `PaymentAccount::default()`) and getters of the same names
    without `with_`.
  - `Delivery::{with_actual_date, with_latest_date}` (start from
    `Delivery::default()`) and getters `actual_date()`, `latest_date()`.
  - `AllowanceCharge::new(kind, amount, category, rate)` with
    `with_base_amount`, `with_percentage`, `with_reason`, `with_reason_code`,
    `with_exemption` and `with_tax_category_count`, and getters `kind()`,
    `amount()`, `base_amount()`, `percentage()`, `reason()`, `reason_code()`,
    `category()`, `rate()`, `exemption()`, `tax_category_count()`.
  - `DocumentAdjustment::{with_reason, with_reason_code, with_exemption}` and
    getters `adjustment()`, `reason()`, `reason_code()`, `category()`,
    `rate()`, `exemption()`, `tax_category_count()`.
  - `LineAdjustment::{kind(), adjustment()}`.
  - `Adjustment::{reason(), reason_code(), base_amount(), percentage()}`
    getters.

- `api::ZatcaClient::with_timeout(config, Duration)`: a client whose requests
  fail after the given timeout, covering connect through reading the response
  body. A timeout surfaces as `ZatcaError::Http` (`ZatcaError::ResponseRead`
  if it expires mid-body), both `ErrorKind::Network`; a zero timeout is
  rejected. `ZatcaClient::new` is unchanged and applies no timeout. Ignored on
  `wasm32`, where the client does not send requests.

#### Changed

- `InvoiceBuilder::allowance(DocumentAdjustment)` and
  `charge(DocumentAdjustment)` are the one way to add document-level
  allowances and charges, and `payment_means(PaymentMeans::new(code))` the way
  to add payment means; the alternatives are deprecated (see "Deprecated").
- A `DocumentAdjustment` whose calculation is invalid is now reported with the
  other adjustment checks in `InvoiceBuilder::build`, after missing or invalid
  fields, instead of before them.

#### Changed (breaking)

These change a type, field, parameter or return type in place, so they have no
deprecation period.

**Configuration**

- `config::Environment` is `#[non_exhaustive]`. Matches on it outside
  `fatoora-core` need a wildcard arm. `VatCategory`, `InvoiceType` and
  `InvoiceSubType` stay exhaustive.

**API client and responses**

- `ZatcaClient::{report_simplified_invoice, clear_standard_invoice,
  prepare_report_simplified_invoice, prepare_clear_standard_invoice}` take
  `clearance_mode: ClearanceMode` instead of `clearance_status: bool`. Pass
  `ClearanceMode::Enabled` for `true` and `ClearanceMode::Disabled` for
  `false`, or `ClearanceMode::from(flag)`. The bindings take a `ClearanceMode`
  too, except Python, which keeps a Boolean (see "Bindings").
- Response status getters return the new enums instead of `Option<&str>`:
  `ValidationResponse::reporting_status()` returns `Option<&ReportingStatus>`,
  `ValidationResponse::clearance_status()` returns `Option<&ClearanceStatus>`,
  `ValidationResults::status()` and `ValidationMessage::status()` return
  `Option<&ValidationStatus>`, and `ValidationMessage::message_type()` returns
  `Option<&MessageType>`. Compare with the enum
  (`Some(&ReportingStatus::Reported)`) or call `.map(ReportingStatus::as_str)`
  for the previous `Option<&str>`. The JSON wire format is unchanged.

**Typed invoice inputs and getters**

Parse strings with the wrapper's `parse`, `FromStr` or `TryFrom<&str>` (for
example `"SAR".parse()?`). Invalid values now fail when the wrapper is parsed
instead of in `InvoiceBuilder::build`, so `build` reports the UUID, issue
date-time, currency and previous invoice hash only as missing (never as empty
or invalid). Every wrapper has `as_str()` and `Display`.

- `InvoiceBuilder::uuid` takes `InvoiceUuid`, `issue_datetime` takes
  `InvoiceTimestamp`, `currency` takes `CurrencyCode` and
  `previous_invoice_hash` takes `InvoiceHash` (each was `impl Into<String>`).
- `InvoiceData::uuid` returns `&InvoiceUuid`, `issue_date` returns
  `InvoiceDate`, `issue_time` returns `InvoiceTime` and
  `previous_invoice_hash` returns `&InvoiceHash` (each was `&str`).
- `SignedInvoice::uuid` returns `&InvoiceUuid`, and
  `SignedInvoice::invoice_hash` and `SignedProperties::invoice_hash` return
  `&InvoiceHash` (each was `&str`).
- `SignedProperties::signing_time` returns `&InvoiceTimestamp` (was `&str`).
  Its `as_str()` is the canonical `YYYY-MM-DDTHH:MM:SSZ` form; the XAdES
  `SigningTime` element in the XML is unchanged and still has no `Z`.
- `OriginalInvoiceRef::with_uuid` takes `InvoiceUuid` (was
  `impl Into<String>`), and `OriginalInvoiceRef::uuid` returns
  `Option<&InvoiceUuid>` (was `Option<&str>`).
- `Seller::new` (`Party::<SellerRole>::new`) takes `name: impl Into<String>`
  and `vat_id: VatId` (was `String` and `impl Into<String>`) and returns
  `Seller` (was `Result<Seller, InvoiceError>`); it can no longer fail.
- `Buyer::new` (`Party::<BuyerRole>::new`) takes `name: impl Into<String>` and
  `vat_id: Option<VatId>` (was `String` and `Option<String>`) and returns
  `Buyer` (was `Result<Buyer, InvoiceError>`).
- `ZatcaValidationOptions::previous_invoice_hash` is `Option<InvoiceHash>`
  (was `Option<String>`). Set it from `hash()`, `hash_xml` or `text.parse()?`.
  Blank text is now rejected when the hash is parsed (or when options are
  deserialized), and surrounding whitespace is trimmed; `validate_zatca` still
  rejects a malformed digest as `InvalidContext`. The CLI
  `--previous-invoice-hash` flag and the FFI options JSON are unchanged; a
  blank value now fails as invalid options (CLI exit code 3, FFI error code 1,
  as before).

**Private fields**

- The fields of `Address`, `TaxExemption`, `PaymentMeans`, `PaymentAccount`,
  `Delivery`, `AllowanceCharge`, `DocumentAdjustment` and `LineAdjustment` are
  private, so these types can gain fields without a breaking change. Replace
  struct literals with the constructor and `with_*` setters, and field reads
  with the getter of the same name (`address.city` becomes `address.city()`):
  - `Address { .. }`: `Address::new(country_code, city, street,
    building_number, postal_code)` plus `with_province`,
    `with_additional_street`, `with_additional_number`, `with_district`.
  - `TaxExemption { reason_code, reason }`:
    `TaxExemption::default().with_reason_code(code).with_reason(text)`.
  - `PaymentAccount { .. }`: `PaymentAccount::default()
    .with_payment_account_identifier(id).with_payment_terms(terms)`.
  - `Delivery { actual_date, latest_date }`:
    `Delivery::default().with_actual_date(date).with_latest_date(date)`.
  - `AllowanceCharge { .. }`: `AllowanceCharge::new(kind, amount, category,
    rate)` plus `with_base_amount`, `with_percentage`, `with_reason`,
    `with_reason_code`, `with_exemption`, `with_tax_category_count` and
    `omit_vat_rate()`; read `omitted_rate` as `!has_vat_rate()`.
  - `DocumentAdjustment { .. }`: `DocumentAdjustment::new(adjustment,
    category, rate)` plus the `with_*` setters and `omit_vat_rate()`.
  - `LineAdjustment` is read-only: use `kind()` and `adjustment()`. Line
    adjustments are added with `LineItemBuilder::allowance`/`charge`.
  - `PaymentMeans::payment_means_type_code` is read with `code()`, matching
    `PaymentMeans::new(code)`; `instruction_notes` and
    `payee_financial_account` with the getters of the same names.

  Apart from the `charge` to `kind` change below, the serde field names and
  formats of these types are unchanged.

**Allowance or charge kind**

- `AllowanceCharge::charge: bool` and `LineAdjustment::charge: bool` are
  replaced by `kind: AdjustmentKind`, read with `kind()`.
  `AdjustmentKind::from_charge_indicator(flag)` converts a `charge` flag
  (`true` is `Charge`). Serialization now writes a `"kind"` field with the
  values `"allowance"`/`"charge"` instead of `"charge"`, so serialized
  `InvoiceData` and `LineItem` values change too. JSON written by 0.5 is still
  accepted on read: a legacy `"charge": true`/`false` deserializes as `Charge`/
  `Allowance`. Input with both fields is accepted if they agree and rejected
  if they conflict.

**Setters renamed so the plain name is the getter**

- `Adjustment::{reason, reason_code, base_amount}(value)` are renamed
  `with_reason`, `with_reason_code`, `with_base_amount`;
  `DocumentAdjustment::{reason, reason_code, exemption}(value)` are renamed
  `with_reason`, `with_reason_code`, `with_exemption`. `reason()`,
  `reason_code()`, `base_amount()` and `exemption()` are now getters.
- `Adjustment::percentage(base, percent)` is renamed
  `Adjustment::percent_of(base, percent)`; `percentage()` is now the getter.
  The FFI follows (see "Bindings").
- `PaymentMeans::payee_financial_account(account)` is renamed
  `with_payee_financial_account(account)`; `payee_financial_account()` is now
  the getter.

#### Deprecated

Each of these still compiles with a deprecation warning, forwards to its
replacement, and will be removed in 0.7.

- `config::EnvironmentType`: renamed `config::Environment`.
- `ZatcaClient::post_csr_for_ccsid` and `post_ccsid_for_pcsid`: renamed
  `request_compliance_csid` and `request_production_csid`.
  `prepare_post_csr_for_ccsid` and `prepare_post_ccsid_for_pcsid`: renamed
  `prepare_request_compliance_csid` and `prepare_request_production_csid`.
- `CsrProperties::{from_properties_str, parse_csr_config}`: use
  `text.parse::<CsrProperties>()`. `CsrProperties::parse_csr_config_file`: use
  `CsrProperties::from_file`.
- `invoice::InvoiceTotalsData`: renamed `invoice::InvoiceTotals`.
- `invoice::validation::{validate_xml_invoice_from_str,
  validate_xml_invoice_report_from_str, validate_zatca_invoice_from_str}`: use
  `Validator::{validate_xml, validate_xml_report, validate_zatca}`. They
  ignore their `Config` argument.
- `invoice::sign::invoice_hash_base64_from_xml_str`: use `invoice::hash_xml`.
  It still returns `String`.
- `FinalizedInvoice::hash_base64()` and `SignedInvoice::hash_base64()`: use
  `hash()`, which returns `InvoiceHash`. They still return `String`.
- `InvoiceBuilder::adjustment(AllowanceCharge)`: forwards to `allowance` or
  `charge` by the entry's `kind`. Use
  `allowance(DocumentAdjustment::from(entry))` (or `charge`).
- `InvoiceBuilder::{invoice_level_discount, invoice_level_charge,
  allowance_reason}`: these keep their behaviour. Each call replaces one
  aggregate allowance or charge in the document VAT category, with a rate
  taken from the first line in that category, and the reason is shared by
  both (on its own it emits a zero-amount allowance). Use
  `allowance`/`charge` with `DocumentAdjustment::new(Adjustment::amount(amount),
  category, rate).with_reason(reason)`; each call appends an entry with an
  explicit VAT category and rate.
- `InvoiceBuilder::payment_means_code(code)`: keeps its behaviour of changing
  the code of the first payment means, creating one if there is none. Use
  `payment_means(PaymentMeans::new(code))`, which appends.
- `VatBreakdown::without_vat_rate()`: renamed `omit_vat_rate()`.
- `Adjustment::{allowance_charge_reason, allowance_charge_reason_code,
  calculation_base_amount, calculation_percentage}`: renamed `reason()`,
  `reason_code()`, `base_amount()` and `percentage()`.
- `PaymentMeans::instruction_note(text)`: renamed
  `with_instruction_note(text)`.

The FFI builder setters
`set_payment_means_code`, `invoice_level_charge`, `invoice_level_discount`,
`allowance_reason` and `set_allowance` are replaced without aliases (see
"Bindings").

#### Removed

- The `invoice::LineItems` alias (`Vec<LineItem>`). Use `Vec<LineItem>`.
- `InvoiceData::note()`, which returned only the first note. Use
  `notes().first()`.
- `OriginalInvoiceRef::with_issue_date_str`. Use
  `with_issue_date(InvoiceDate::parse(date)?)` or `with_issue_date(date.parse()?)`.

### Bindings (`fatoora-ffi`, C and C++)

Changes to the bridge that every generated binding inherits. The language
sections below list what each package adds on top.

#### Added

- FFI enums `Environment`, `InvoiceTypeKind`, `InvoiceSubType`,
  `VatCategory`, `AdjustmentKind`, `ClearanceMode` and `InvoiceFlag` (named
  bits of the flag mask, with `bit()` where the generator emits enum methods),
  plus `ReportingStatus`, `ClearanceStatus`, `ValidationStatus` and
  `MessageType`, each with an `Unknown` variant for values this binding
  version does not recognise. New `ValidationResponse::{reporting_status_raw,
  clearance_status_raw}`, `ValidationResults::status_raw` and
  `ValidationMessage::{message_type_raw, status_raw}` return the exact wire
  text. The C facade (`fatoora.h`) adds typed enums (`FatooraEnvironment`,
  `FatooraVatCategory`, ...) and the constants `FATOORA_ADJUSTMENT_*`,
  `FATOORA_CLEARANCE_{DISABLED,ENABLED}`, `FATOORA_REPORTING_STATUS_*`,
  `FATOORA_CLEARANCE_STATUS_*`, `FATOORA_VALIDATION_STATUS_*` and
  `FATOORA_MESSAGE_TYPE_*`.
- `ZatcaValidationReport` mirrors the core report, with
  `schema_version`, `profile`, `evaluated_at`, `is_complete`, `has_errors`,
  `is_valid`, `stages_len`, `stage(index)` and `to_json`. Its
  `ZatcaStageReport` (`stage`, `status`, `provenance`, evaluated assertions and
  findings), `ZatcaRuleSource` and `ZatcaFinding` (`assertion_site`, `layer`,
  `code`, `severity`, `message`, `location_kind`, `location_path`,
  `location_line`, `location_column`) come with the enums `ZatcaStage`,
  `ZatcaStageStatus`, `ValidationLayer`, `Severity` and
  `ValidationLocationKind`. The C facade adds the matching
  `FATOORA_ZATCA_STAGE_*`, `FATOORA_ZATCA_STAGE_STATUS_*`,
  `FATOORA_VALIDATION_LAYER_*`, `FATOORA_SEVERITY_*` and `FATOORA_LOCATION_*`
  constants.

- `ZatcaClient.with_timeout(config, timeout_ms: u32)` in the
  FFI, named like the core `ZatcaClient::with_timeout` (`withTimeout` in
  Kotlin/Java, `WithTimeout` in C#, `fatoora_zatca_client_with_timeout` in C).
  Not exposed to JavaScript, whose client sends through the caller's `fetch`.

#### Changed (breaking)

The Python `fatoora` package changes are listed under "Python". Enum discriminants for
`Environment`, `InvoiceTypeKind`, `InvoiceSubType` and `VatCategory` equal the
old integer codes.

- Environment, invoice kind/subtype, VAT category and adjustment kind
  arguments take enums instead of integer codes or Booleans: `Config::new`,
  `CsidCompliance::create`, `CsidProduction::create`, `CsrProperties::build`,
  `InvoiceBuilder::{new, new_with_reference, set_vat_category, add_line_item,
  set_tax_exemption, add_document_adjustment}`,
  `LineItemBuilder::set_vat_category`, `InvoiceLineItem::new`,
  `VatBreakdown::new` and `AllowanceCharge::new`. Out-of-range-code errors are
  gone. The matching getters (`Config::env`, the credential `env()`,
  `InvoiceData::{vat_category, invoice_type_kind, invoice_sub_type}`, and the
  `category()`/`vat_category()` getters) return enums; `env()` is now fallible
  (code 9 only if the core gains an environment the bindings do not know).
- `AllowanceCharge::is_charge()` is replaced by `kind() -> AdjustmentKind`,
  and `InvoiceLineItem::adjustment_is_charge(index)` by
  `adjustment_kind(index)`. In C: `fatoora_allowance_charge_kind` and
  `fatoora_invoice_line_item_adjustment_kind`.
- `ZatcaClient::{report_simplified_invoice, clear_standard_invoice}` and their
  `prepare_*` forms take `clearance_mode: ClearanceMode` instead of
  `clearance_status: bool`. The JavaScript async `ZatcaClient` still accepts a
  Boolean (or a `ClearanceMode`). The Kotlin `reportSimplifiedInvoiceAsync` and
  `clearStandardInvoiceAsync` helpers take a `ClearanceMode` (see "Kotlin/Java
  facade" below).
- `ValidationResponse::{reporting_status, clearance_status}`,
  `ValidationResults::status` and `ValidationMessage::{message_type, status}`
  return an optional enum instead of optional text; use the new `*_raw`
  getters for the previous text.
- .NET names the environment enum `ZatcaEnvironment` to avoid clashing with
  `System.Environment`, and the flag mask is built by casting
  (`(byte)InvoiceFlag.Export`).
- C facade: enum parameters and outputs use the typed enums (for example
  `FatooraVatCategory *out` instead of `uint8_t *out`); undeclared values
  return `FATOORA_INVALID_INPUT`. Optional status getters write the enum plus
  `bool *has_value`, and the `_raw` variants write `char **` (`NULL` when
  absent). The raw Diplomat headers do not validate enum values.
- The bridge mirrors the core names, with no aliases. Builders use `set_*` to
  replace a value and `add_*` to append one; getters keep plain names:

  | 0.5 | 0.6 |
  | --- | --- |
  | `CsidCompliance`, `CsidProduction` | `ComplianceCsid`, `ProductionCsid` |
  | `ZatcaClient::post_csr_for_ccsid`, `post_ccsid_for_pcsid` | `request_compliance_csid`, `request_production_csid` |
  | `ZatcaClient::prepare_post_csr_for_ccsid`, `prepare_post_ccsid_for_pcsid` | `prepare_request_compliance_csid`, `prepare_request_production_csid` |
  | `Signer` | `InvoiceSigner` |
  | `CsrProperties::from_properties_str`, `parse_csr_config_file` | `from_str`, `from_file` |
  | `FinalizedInvoice::hash_base64`, `SignedInvoice::hash_base64` | `hash` (`SignedInvoice::invoice_hash` stays the stored digest) |
  | `InvoiceBuilder::flags(mask)` | `set_flags(mask)` |
  | `InvoiceData::flags_raw` | `flags` |
  | `InvoiceBuilder::set_tax_exemption` | `add_tax_exemption` (it appends) |
  | `InvoiceBuilder::add_document_adjustment(kind, ...)` | `add_allowance(...)` or `add_charge(...)` |
  | `InvoiceBuilder::{set_note(language, text), set_note_without_language(text)}` | `add_note(language or null, text)` |
  | `InvoiceBuilder::set_payment_means_code(code)` | `add_payment_means(PaymentMeans::new(code, null))` |
  | `InvoiceBuilder::{set_allowance, allowance_reason, invoice_level_charge, invoice_level_discount}` | `add_allowance`/`add_charge` with an `Adjustment` carrying the reason |
  | `Xml::validate(config, xml)` | `Xml::validate(xml)` |
  | `Xml::validate_zatca(config, xml, options_json)` returning JSON text | `Xml::validate_zatca(xml, options_json)` returning `ZatcaValidationReport` (`to_json()` gives the old text) |

  | `ZatcaClient::create`, `CsidCompliance::create`, `CsidProduction::create` | `ZatcaClient::new`, `ComplianceCsid::new`, `ProductionCsid::new`, so every constructor is `new` like the core (C: `fatoora_zatca_client_new`, `fatoora_compliance_csid_new`, `fatoora_production_csid_new`) |
  | `Adjustment::percentage(base, percent)` | `percent_of(base, percent)` |
  | `Adjustment::with_supplied_amount(value)` | `supplied_amount(value)` |
  | `Adjustment::percent()` | `percentage()` (the old constructor name is now the getter) |
  | `AllowanceCharge::without_vat_rate`, `VatBreakdown::without_vat_rate` | `omit_vat_rate` |

  Validation drops the `Config` argument because the core `Validator` is
  stateless. The bridge no longer calls deprecated core APIs. The credential
  `request_id()` getters return null when absent in every language.
- JavaScript: the async `ZatcaClient` methods `postCsrForCcsid` and
  `postCcsidForPcsid` are renamed `requestComplianceCsid` and
  `requestProductionCsid`, and `fatoority/raw` `Xml.validateZatca(xml,
  optionsJson)` returns a `ZatcaValidationReport` (the package root returns a
  plain object; see "JavaScript / TypeScript"). Kotlin: the coroutine helpers are renamed
  `requestComplianceCsidAsync` and `requestProductionCsidAsync`. C facade:
  functions follow the renames (`fatoora_compliance_csid_*`,
  `fatoora_production_csid_*`, `fatoora_invoice_signer_*`,
  `fatoora_zatca_client_request_compliance_csid`, `fatoora_*_invoice_hash`,
  `fatoora_xml_validate(xml, ...)`, `fatoora_xml_validate_zatca(xml, options,
  FatooraZatcaValidationReport **out, ...)`).

### Python (`fatoority` on PyPI)

The `fatoora` package gets a Pythonic surface that mirrors the core names.
Getters becoming properties is a hard break; every renamed 0.5 name keeps
working until 0.7 and emits a `DeprecationWarning` naming its replacement (see [the Python reference](https://docs.fatoority.com/reference/bindings/python/#migrate-from-05)).

- Breaking: getters are read-only properties (`invoice.id`, `address.city`,
  `response.reporting_status`, `config.env`, `signed.qr_code`, ...). Drop the
  parentheses; `invoice.id()` now fails with `TypeError` like calling the
  value.
- `InvoiceBuilder(invoice_type, invoice_subtype, *, id=, uuid=, issue_datetime=,
  currency=, previous_invoice_hash=, invoice_counter=, vat_category=, flags=,
  original_invoice=, original_invoice_reason=)` constructor; `InvoiceBuilder.new`
  and `new_with_reference` are deprecated. Builder and `LineItemBuilder` setters
  return the builder so calls chain; `LineItemBuilder()` replaces
  `LineItemBuilder.new()`.
- Timestamps accept a timezone-aware `datetime` (naive ones raise `ValueError`),
  dates accept `datetime.date`, and UUIDs accept `uuid.UUID`; strings are still
  accepted. `issue_datetime`, `signing_time` and `ZatcaReport.evaluated_at` return
  aware UTC `datetime`s, and `issue_date`, the delivery dates and
  `OriginalInvoiceRef.issue_date` return `date`s. `uuid` stays `str` because core
  does not check UUID syntax.
- Keyword-only arguments, warned about in 0.5.1, are now enforced (positional
  use raises `TypeError`): everything after `name` in `set_seller`/`set_buyer`,
  every `CsrProperties.new` field, `language` in `add_note(text, *, language=None)`,
  and `clearance_status`/`accept_language` in `report_simplified_invoice` and
  `clear_standard_invoice`. `set_seller`/`set_buyer` also accept
  `address=Address.new(...)`.
- `validate_zatca(xml, *, previous_invoice_hash=None, evaluated_at=None)` returns
  a frozen `ZatcaReport` dataclass (stages, statuses, findings with severity,
  layer, code, message and location; `to_json()`/`to_dict()`), with string enums
  `ZatcaStage`, `ZatcaStageStatus`, `Severity`, `ValidationLayer` and
  `ValidationLocationKind`. `validate_xml(xml)` and `hash_xml(xml)` replace
  `validate_xml_invoice_from_str(config, xml)` and
  `invoice_hash_base64_from_xml_str(xml)`; `validate_zatca_invoice_from_str`
  (returning the dictionary) is deprecated.
- `FinalizedInvoice.from_xml`/`from_file` and `SignedInvoice.from_xml`/`from_file`
  replace the deprecated `parse_*_invoice_xml[_file]` functions.
- Renamed with deprecated aliases: `Signer` → `InvoiceSigner`,
  `CsidCompliance`/`CsidProduction` → `ComplianceCsid`/`ProductionCsid`,
  `ZatcaClient.post_csr_for_ccsid`/`post_ccsid_for_pcsid` →
  `request_compliance_csid`/`request_production_csid`,
  `CsrProperties.from_properties_str`/`parse_csr_config`/`parse_csr_config_file`
  → `from_str`/`from_file`, `hash_base64()` → `hash()` (`invoice_hash` is the
  stored hash), `to_xml()`/`into_xml()` → the `xml` property, `builder.flags()` →
  `set_flags()`, `set_tax_exemption` → `add_tax_exemption`,
  `set_note`/`set_note_without_language` → `add_note`,
  `set_payment_means_code(code)` → `add_payment_means(PaymentMeans.new(code))`.
- `InvoiceBuilder.add_allowance(value, category, rate, exemption=...)` and
  `add_charge(...)` are the document-level adjustment setters;
  `add_document_adjustment(charge, ...)` and the aggregate setters
  (`set_allowance`, `invoice_level_discount`, `invoice_level_charge`,
  `allowance_reason`) are deprecated.
- Invoice data models are frozen dataclasses: `Party`, `Address`,
  `InvoiceNote`, `OriginalInvoiceRef`, `PaymentMeans`, `Adjustment` and the new
  `Identifier(value, scheme)`, alongside `InvoiceLineItem`, `InvoiceTotals`,
  `VatBreakdown` and `TaxExemption`. Values read from an invoice compare with
  `==` and can be passed back to the builder; they need no `close()`. Construct
  them directly: `Address(...)`, `PaymentMeans(code, instruction_notes=(), ...)`
  and `OriginalInvoiceRef(id, uuid=, issue_date=, issue_time=, document_type_code=)`
  replace the deprecated `.new(...)` classmethods, and `close()`/`with` on these
  values are deprecated no-ops.
- `FinalizedInvoice`/`SignedInvoice` read their data once, on first access, and
  cache it instead of crossing the FFI on every property read. Signing (or the
  deprecated `into_xml()`) still consumes the invoice and drops the cache.
- `Adjustment` is the one allowance/charge model: `Adjustment(amount, reason=,
  reason_code=, ...)` or `Adjustment.percent_of(base, percent, ...)` for line
  and document adjustments, and the type of `invoice.adjustments`, with
  `charge`, `category`, `rate`, `exemption`, `tax_category_count` and
  `omitted_rate` so `add_adjustment(entry)` round-trips them.
  `add_allowance`/`add_charge` take the category, rate and exemption from the
  value when omitted. Deprecated: `AllowanceCharge(charge, amount, category,
  rate, ...)` (returns an `Adjustment`), `Adjustment.amount(value)` →
  `Adjustment(value)`, `Adjustment.percentage(base, percent)` →
  `Adjustment.percent_of(base, percent)`, `.value` → `.amount`, `.percent` →
  `.percentage`, `with_supplied_amount(value)` → `percent_of(..., amount=value)`.
- `DocumentReference` is merged into `OriginalInvoiceRef` (deprecated alias).
  Breaking: line `document_references` entries have `issue_date` as a
  `datetime.date`, like `OriginalInvoiceRef`.
- `Identifier(value, scheme)` replaces the `VatId`/`OtherId` handles (deprecated
  aliases) and the `(value, scheme)` tuples of `item_seller_identifier`,
  `item_buyer_identifier` and `item_standard_identifier`; unpacking or indexing
  an `Identifier`, or passing a tuple, warns. `party.vat_id.value` and
  `party.identifiers[0].value` keep working. Breaking: `party.identifiers` and
  `payment_means.instruction_notes` are tuples instead of lists.
- `InvoiceLineItem` input no longer requires `total_amount` and `vat_amount`:
  `add_item` lets the core calculate them when `None` and checks them when given.
  Its constructor keeps the 0.5 positional order; pass `vat_rate` and
  `vat_category` by keyword when leaving the amounts out.
- `InvoiceBuilder(..., seller=Party(...), buyer=Party(...))`, and `set_seller`/
  `set_buyer` accept a `Party`. Identifier setters accept an `Identifier`.
- Invalid decimal text in `Adjustment` and `InvoiceLineItem` fields, and in the
  deprecated aggregate setters, raises `ValueError` on construction instead of
  `InvalidInputError` when the value reaches the native library.
- `tests/public_api.json` records the public surface, including the deprecated
  names, and is regenerated with `python tests/test_public_api.py --update`.
- `ZatcaClient(config, *, timeout=None)`: `timeout` is seconds (`int`/`float`)
  or a `datetime.timedelta` bounding each request; exceeding it raises
  `NetworkError`. There is no async client in 0.6.
- `ClearanceMode` (`DISABLED`, `ENABLED`) sets the `Clearance-Status` header, as
  in the other languages: `report_simplified_invoice` and
  `clear_standard_invoice` take a required keyword-only
  `clearance=ClearanceMode...`. The 0.5 `clearance_status=False`/`True` is
  deprecated and still works; passing both raises `TypeError`.
- Response statuses are `str` enums instead of plain strings:
  `reporting_status` is a `ReportingStatus` (`REPORTED`, `NOT_REPORTED`),
  `clearance_status` a `ClearanceStatus` (`CLEARED`, `NOT_CLEARED`),
  `ValidationResults.status` and `ValidationMessage.status` a `ValidationStatus`
  (`PASS`, `WARNING`, `ERROR`) and `ValidationMessage.message_type` a
  `MessageType` (`INFO`, `WARNING`, `ERROR`). Their values are the wire text,
  so `== "REPORTED"`, `str()`, f-strings and `json.dumps` behave as before. A
  value this version does not recognize is kept verbatim, like the core's
  `Other(String)`: an instance of the enum named `OTHER` whose `value` is the
  text ZATCA sent. `qr_seller_status`/`qr_buyer_status` stay strings, as in the
  core.
- Every type you create directly has a constructor: `CsrProperties(*, ...)`,
  `ComplianceCsid(env, *, token, secret, request_id=None)` and
  `ProductionCsid(...)` join `Config`, `ZatcaClient`, the builders and the
  invoice dataclasses. Deprecated: `CsrProperties.new(*, ...)` and
  `ComplianceCsid.new`/`ProductionCsid.new`, which keep their 0.5 positional
  order `(env, token, secret, request_id=None)`; the keyword-only constructor
  arguments remove the mismatch with the core's `(env, request_id, token,
  secret)` order. Types obtained from data or another call
  (`InvoiceSigner`, `SigningKey`, `Csr`, invoices and responses) keep named
  factories, and calling the class raises a `TypeError` that names them.

- The deprecated 0.5 names (`Signer`, `CsidCompliance`, `post_csr_for_ccsid`,
  `hash_base64`, `set_payment_means_code`, the aggregate adjustment setters and
  the `validate_zatca_invoice_from_str` dictionary) work on top of the renamed
  bridge. `ComplianceCsid.request_id` and `ProductionCsid.request_id`
  are `None` instead of `""` when absent. `set_payment_means_code` appends
  a payment means instead of rewriting the code of an existing one, and the
  aggregate setters (`set_allowance`, `invoice_level_discount`,
  `invoice_level_charge`, `allowance_reason`) are applied by `build()` as one
  allowance and one charge in the document VAT category; `build()` raises
  `ValueError` when that category has more than one line VAT rate or when they
  are combined with `add_document_adjustment`/`add_adjustment`.

### JavaScript / TypeScript (`fatoority` on npm)

Changed (breaking):

- Value getters are read-only properties, as in the Kotlin and C# packages:
  every zero-argument getter returning a string, number, `bigint`, boolean,
  enum or optional text (`invoice.xml`, `data.id`, `address.city`,
  `totals.taxAmount`, `response.reportingStatus`, `request.url`,
  `InvoiceFlag.Export.bit`). Members that take arguments, return another
  native object (`invoice.data()`, `response.validationResults()`), convert or
  consume (`toPem()`, `intoXml()`, `withReason(...)`) stay methods, as do
  `len()`, `isEmpty()` and `BindingError`'s methods. This applies to
  `fatoority/raw` too, whose declarations are now `raw.d.mts`. There is no
  deprecation period: a property cannot also be called, so `invoice.xml()`
  throws `TypeError` and TypeScript reports each call.
- Optional text results are `string | null` instead of a `Text` object, and
  methods with arguments that returned `Text` (`instructionNoteAt(i)`,
  `evaluatedAssertion(i)`) return `string`. Amounts remain exact decimal
  strings.
- Library failures throw one `FatooraError` subclass per error code
  (`InvalidInputError`, `ValidationError`, `ParseError`, `XmlError`,
  `CryptoError`, `IoError`, `NetworkError`, `UnauthorizedError`,
  `InternalError`, `ApiError`) instead of a plain `Error`. Each has `code`,
  `kind`, `details` (parsed JSON) and `message` (the library message instead
  of `"BindingError: [object Object]"`). `cause` is still the `BindingError`,
  so `error.cause.code()` keeps working. `fatoority/raw` throws the same
  classes. `TransportError` now extends `NetworkError`.
- `Xml.validateZatca` from the package root returns the report as a plain
  object (`isValid`, `isComplete`, `hasErrors`, `evaluatedAt`,
  `stages[].findings[]` with `severity`, `layer`, `code`, `message`,
  `assertionSite`, `location`) instead of the native `ZatcaValidationReport`.
  Enumerated fields are variant-name strings typed as unions. It also accepts
  `{ previousInvoiceHash, evaluatedAt }` as well as the options JSON string.
  The native report classes (`ZatcaValidationReport`, `ZatcaStageReport`,
  `ZatcaFinding`, `ZatcaRuleSource`) are no longer exported from the package
  root; `fatoority/raw` still returns the native report with `toJson()`.
- The root `Xml` class no longer extends the generated `Xml`. The root
  declarations make the internal constructors of `Xml` and the classes with
  `create` (below) `private`; they never produced a usable object.

Added:

- `create` for every generated `new_` constructor (`Config.create`,
  `Address.create`, `InvoiceBuilder.create`, `LineItemBuilder.create`,
  `PaymentMeans.create`, `TaxExemption.create`, `CsrProperties.create`,
  `OriginalInvoiceRef.create`, `AllowanceCharge.create`,
  `InvoiceLineItem.create`, `VatBreakdown.create`).
- String-literal union types for every enum, named with a `Value` suffix
  (`EnvironmentValue`, `SeverityValue`, `ZatcaStageValue`, ...), matching each
  enum's `.value`. `ZatcaClient` also accepts `'Enabled'`/`'Disabled'` for
  `clearanceStatus`.
- `ErrorCode`, `ErrorKind` and `errorClassForCode(code)`.

Fixed:

- Boolean getters such as `PaymentMeans.hasAccount` and
  `VatBreakdown.hasVatRate` returned `0`/`1`; they are booleans.

Deprecated:

- `new_` on the classes above: use `create`. It is marked `@deprecated` in
  the TypeScript declarations and still works without a runtime warning.
  `ComplianceCsid`, `ProductionCsid` and `fatoority/raw`'s `ZatcaClient` keep
  `create` and gain `new_` too, as the bridge now names every constructor
  `new`.
- `Adjustment.percentage(base, percent)`, `adjustment.withSuppliedAmount`,
  `adjustment.percent()` and `withoutVatRate()` on `AllowanceCharge` and
  `VatBreakdown`, renamed in the bridge: use `Adjustment.percentOf`,
  `suppliedAmount`, the `percentage` property and `omitVatRate()`; `percent()`
  still returns the 0.5 `Text`. Removed in 0.7.

### Kotlin / Java (`com.fatoora`)

Changed (breaking):

- Quantities, prices, rates and amounts are `java.math.BigDecimal` instead of
  `String`, for arguments (`InvoiceBuilder.addLineItem`, `setPrepaidAmount`,
  `addAllowance`/`addCharge`/`addTaxExemption` rates, `LineItemBuilder` price
  and amount setters, `Adjustment.amount`/`percentage`, and the
  `InvoiceLineItem`, `VatBreakdown` and `AllowanceCharge` factories) and for
  results (`InvoiceTotals`, `VatBreakdown`, `InvoiceLineItem`,
  `AllowanceCharge`, `Adjustment` and `InvoiceData` amounts). Conversion is
  exact: arguments are sent with `toPlainString()` and results parsed with
  `BigDecimal(String)`. Results are normalized (`10.50` reads back as `10.5`).
- Zero-argument getters that return copied values (text, amounts, numbers,
  enums, booleans) are Kotlin `val` properties, which Java sees as `getX()`;
  `isX` properties keep Java `isX()` and `hasX` properties keep Java `hasX()`.
  `InvoiceFlag.bit` is a property too. Getters that return native owners, such
  as `invoice.totals()` or `response.validationResults()`, and conversions
  (`toPem()`, `toJson()`, `intoXml()`, `asSlice()`) stay methods.
- Optional text results are `String?` instead of a closeable `Text`
  (for example `address.district`, `credentials.requestId`,
  `response.clearedInvoiceXml`). `PaymentMeans.instructionNoteAt(index)` and
  `ZatcaStageReport.evaluatedAssertion(index)` return `String`.
- Native failures throw a `BindingException` subclass per error code:
  `InvalidInputException`, `ValidationException`, `ParseException`,
  `XmlException`, `CryptoException`, `IoException`, `NetworkException`,
  `UnauthorizedException`, `InternalException` and `ApiException` (codes 1-10,
  matching the Python `FfiError` subclasses). `BindingException` is now `open`
  and gains `kind: ErrorKind?`; unknown codes still throw `BindingException`.
- `reportSimplifiedInvoiceAsync` and `clearStandardInvoiceAsync` take
  `clearanceMode: ClearanceMode`, like the blocking methods.
- Kotlin callers of `isValid()`, `isComplete()`, `hasErrors()`, `hasVatRate()`
  and the other `is*`/`has*` getters must drop the parentheses; there is no
  deprecated function because it would clash with the Java getter. Java
  callers are unaffected.

Deprecated, removed in 0.7:

- The getter functions replaced by properties, such as `address.city()` or
  `totals.taxAmount()`, keep their 0.5 return types (`String` amounts and
  closeable `Text?`) and carry `ReplaceWith` hints.
- The `String` overloads of the amount-taking methods listed above. They keep
  the 0.5 native parsing; use the `BigDecimal` overloads.
- The `Boolean` overloads of `reportSimplifiedInvoiceAsync` and
  `clearStandardInvoiceAsync`.
- The members renamed in the bridge to the core names:
  `Adjustment.percentage(base, percent)` (use `percentOf`),
  `withSuppliedAmount` (use `suppliedAmount`), `percent` (use the `percentage`
  property) and `withoutVatRate()` on `AllowanceCharge` and `VatBreakdown` (use
  `omitVatRate()`). `ZatcaClient.withTimeout` replaces
  `createWithTimeout`, which was never released.

### .NET (`Fatoority` NuGet package)

The C# API is now an idiomatic facade generated over the Diplomat output by
`scripts/generate_dotnet.py`. Native objects still implement `IDisposable`.
These are hard breaks with no deprecation period, because C# cannot overload a
method with a property or by return type:

- Quantities, prices, rates and amounts are `decimal` instead of strings, as
  arguments (`InvoiceBuilder.AddLineItem("Pen", 2m, "PCE", 50m, 15m, ...)`) and
  as results (`totals.PayableAmount` is `decimal`; optional amounts are
  `decimal?`). Values are converted exactly with the invariant culture. Returned
  values are normalized (`1.50` comes back as `1.5m`).
- Scalar getters are read-only properties: `address.City`, `config.Env`,
  `signed.Hash`, `signed.Xml`, `response.Outcome`, `report.IsValid`,
  `request.Method`, and so on. Getters that return a native-owned snapshot stay
  methods (`invoice.Data()`, `invoice.Totals()`, `response.ValidationResults()`,
  `request.Body()`), as do indexed accessors and `To*`/`Into*` conversions.
- Optional text getters return `string?` instead of a disposable `Text?`
  (`response.ReportingStatusRaw`, `credentials.RequestId`, `address.District`).
- `BindingErrorException` is replaced by one exception class per error code,
  matching the Python hierarchy: `FatooraException` > `FfiException` >
  `InvalidInputException`, `ValidationException`, `ParseException`,
  `XmlException`, `CryptoException`, `IoException`, `NetworkException`,
  `UnauthorizedException`, `InternalException`, `ApiException`. The exception
  exposes `Code`, `Kind` (`FfiErrorKind`) and `DetailsJson` directly and holds
  no native resources; `BindingError` is no longer public.

| 0.5 | 0.6 |
| --- | --- |
| `builder.AddLineItem("Pen", "2", "PCE", "50", "15", VatCategory.Standard)` | `builder.AddLineItem("Pen", 2m, "PCE", 50m, 15m, VatCategory.Standard)` |
| `decimal.Parse(totals.PayableAmount(), CultureInfo.InvariantCulture)` | `totals.PayableAmount` |
| `address.City()` | `address.City` |
| `using var id = credentials.RequestId(); id?.Value()` | `credentials.RequestId` |
| `catch (BindingErrorException e) { using var inner = e.Inner; inner.Code(); }` | `catch (FfiException e) { e.Code; e.Kind; e.DetailsJson; }` |

- Constructors are `Create` factory methods, matching Kotlin's and
  JavaScript's `create`: `Config.Create`, `Address.Create`,
  `InvoiceBuilder.Create`, and so on (`ZatcaClient.Create` and the credential
  `Create` methods are unchanged). `Adjustment.Percentage(base, percent)` is
  renamed `PercentOf`, because `Percentage` is now the property that reads the
  percentage. `ZatcaClient.WithTimeout` replaces `CreateWithTimeout`, which was
  never released.

Deprecated with `[Obsolete]`, removed in 0.7:

- `New` on the classes above: use `Create`.
- `adjustment.WithSuppliedAmount` (use `SuppliedAmount`), the `Percent`
  property (use `Percentage`) and `WithoutVatRate()` on `AllowanceCharge` and
  `VatBreakdown` (use `OmitVatRate()`).

## [0.5.1] - 2026-11-17

A compatible patch release: no public signature changed, and
`cargo semver-checks` against v0.5.0 passes for `fatoora-core` and
`fatoora-ffi`. Upgrade language packages and native libraries together.

### Security

- `CsidCredentials` no longer prints its binary security token or secret in
  `Debug` output (`{:?}`, `tracing`); both show as `<redacted>`. Python
  `CsidCompliance`/`CsidProduction` reprs redact them too.

### Added

- `InvoiceBuilder::{notes, line_items, billing_references, seller_identifiers,
  buyer_identifiers}` append every item from an iterator, like repeated calls
  to the singular methods.
- `InvoiceUuid` and `InvoiceHash` validated newtypes (not yet used by the builder).
- Optional `uuid` feature: `From<uuid::Uuid> for InvoiceUuid`.
- Optional `chrono` feature: `From<chrono::DateTime<Utc>> for InvoiceTimestamp`
  and `From<chrono::NaiveDate> for InvoiceDate`.
- `Display` for `CountryCode`, `CurrencyCode`, `InvoiceTimestamp`, `InvoiceDate`,
  `InvoiceTime`, `VatId` and `OtherId` (value only), printing `as_str()`.
- Every public `fatoora-core` item is documented, including `# Errors` and
  `# Panics` sections; `missing_docs` and the Clippy error/panic doc lints are
  now enforced for the crate.
- Python: the package ships `py.typed`; file-path parameters accept
  `os.PathLike`; handle objects have a `repr`; `InvalidInputError` is also a
  `ValueError` and `IoError` an `OSError`; `InvoiceFlag` is an `IntFlag`, so
  flags combine with `|`.

### Deprecated

- Python, changing in 0.6 (each emits `DeprecationWarning`): positional
  arguments after `name` in `InvoiceBuilder.set_seller`/`set_buyer`, positional
  `language` in `add_note`, positional `clearance_status`/`accept_language` in
  `ZatcaClient.report_simplified_invoice`/`clear_standard_invoice`, positional
  `CsrProperties.new`, and `set_note`/`set_note_without_language` (use
  `add_note(text, language=...)`).

### Changed

- Dependencies: rustls 0.23.46 (with aws-lc-sys 0.47); Playwright 1.64.1 for
  the browser test, which supports Ubuntu 26.04 CI runners.
- CI: `cargo semver-checks` guards `main` against breaking changes, and the
  required Rust checks report on every pull request.

## [0.5.0] - 2026-10-19

Upgrade language packages and their native libraries together. See the
[invoice-model migration notes](docs/development/invoice-model.md) and
[QR migration notes](docs/development/qr-correctness-evidence.md).

### Breaking changes

- `SignedInvoice::hash_base64()` and all language bindings
  now hash stored signed XML instead of reserializing its parsed model.
  CLI `generate-hash` likewise hashes the input XML directly for signed and
  unsigned documents, without requiring model conversion. Imported documents
  can therefore produce different results. `FinalizedInvoice::hash_base64()`
  still hashes emitted XML; `invoice_hash()` returns the embedded digest.
- Credit/debit invoice variants now take only the subtype; supply references and
  reasons through the invoice builder. Party addresses are optional, address
  struct literals include `province`, and identifiers and payment instructions
  use collections. Update Rust callers and rebuild native binding consumers.
- Signed XML imports now verify signature, digest, certificate metadata and QR
  consistency. Previously accepted malformed or inconsistent documents can fail
  import. Original XML and its embedded QR are retained without reconstruction.

### Added and fixed

- Preserve supported invoice fields across XML, dictionary and language-binding
  round trips, including buyer data, references, delivery dates, payment means,
  adjustments, tax-field presence and price-base quantities. Add `LineItemBuilder`.
  Retain accepted monetary values and distinguish omitted fields from empty input.
- Use subtype-specific QR tags for tax invoices and notes: standard stamps use
  Tags 1–8, simplified stamps use Tags 1–9. Preserve source decimal spellings and
  compare monetary values with bounded exact arithmetic. Reject malformed signing
  material and TLV framing through structured errors.
- Preserve the embedded QR in signed CLI workflows and reject tampered signed
  input. Accept XML whitespace in embedded signing certificates within size limits.
- Record pinned SDK and development compliance API comparisons, including known
  SDK and service validation gaps. These checks do not establish production
  clearance or certificate trust.
- Synchronize Rust, Python, npm, NuGet and JVM packages at 0.5.0.

## [0.4.4] - 2026-10-17

- Use `PayableAmount` (BT-115) for QR tag 4 in the library and CLI, including
  prepayment and payable rounding adjustments. Signing and SDK-profile validation
  now check the same amount.
- Add regression coverage for the public QR accessor and signed and unsigned CLI
  inputs. Preserve the recorded SDK corpus and document the corrected behavior.
- Synchronize package versions at 0.4.4.

## [0.4.3] - 2026-10-15

- Add Kotlin/JVM bindings with a Java-friendly API, deterministic ownership,
  coroutine helpers, and Android AAR packaging for arm64 and x86-64.
- Publish JVM and Android packages under `com.fatoority` on Maven Central, with
  signed artifacts, sources, API documentation, and package-consumer tests.
- Support GPG signing subkeys and increase Android emulator memory for the
  16 KiB page-size tests.
- Replace prerelease crypto dependencies with stable versions so fresh Cargo
  consumers build successfully; add a fresh-consumer CI check.
- Synchronize Rust, Python, npm, NuGet, and Maven packages at 0.4.3.

## [0.4.2] - 2026-10-12

- Add C#/.NET 8 bindings with deterministic disposal, strict string conversion,
  and prepared requests for asynchronous HTTP through caller-owned transports.
- Package native libraries for Linux x64 (glibc 2.28+), Windows x64, and macOS
  arm64; publish tested NuGet packages on version tags using trusted publishing.
- Include the bundled ZATCA notices and license texts in the NuGet package.
- Add the official .NET SDK comparison harness, recorded hashing/signing/validation
  benchmarks, and reproduction instructions.
- Document C# support in the README and synchronize Rust, Python, npm, and NuGet
  package versions at 0.4.2.

## [0.4.1] - 2026-10-11

- Add Diplomat JavaScript/TypeScript bindings for Node and browsers, with async
  fetch APIs backed by Rust request preparation and response decoding.
- Build a size-optimized WASM artifact with losslessly compressed UBL schemas,
  cryptographic host randomness and explicit validation time.
- Add JS/TS documentation, runtime/browser/package tests and artifact size limits.
- Publish the tested npm tarball on version tags using the JavaScript release workflow.
- Preserve Rust validation errors for invalid JS options and document the compiled
  SDK-derived rules and their upstream licenses.
- Synchronize Rust, Python and npm packages at 0.4.1.

## [0.4.0] - 2026-10-11

### Breaking changes

- Rename the project and repository to `fatoority`, the Python distribution to
  `fatoority`, and the CLI crate to `fatoora-cli` with executable `fatoora`.
  Install Python with `pip install fatoority` and the CLI with
  `cargo install fatoora-cli`. Python still imports as `fatoora`; Rust crate
  names and C/C++ interfaces remain unchanged. Documentation now lives at
  https://docs.fatoority.com.
- Before switching Python distributions, uninstall the previous distribution,
  then install `fatoority`; both distributions provide the same `fatoora` import package.
- The CLI executable is now `fatoora`. It shares its name with the official
  ZATCA SDK executable; use an explicit path when both are installed.

### Distribution

- Publish the first `fatoority` Python distribution and `fatoora-cli` crate.
  Existing packages remain available under their historical names.
- Synchronize `fatoora-core`, `fatoora-derive`, `fatoora-ffi`, `fatoora-cli`, and
  the Python distribution at 0.4.0.

## [0.3.0] - 2026-10-11

Upgrade bindings and their native library together. This release replaces the
C ABI and Python native loader, adds complete local ZATCA validation, and
removes libxml2 from ordinary builds and distributed artifacts.

### Breaking changes

- Replace handwritten C exports with Diplomat-generated `fatoora_Type_method`
  symbols. Recompile C/C++ clients against the matching generated headers.
  Strings are length-delimited UTF-8 views, numeric getters write to
  `DiplomatWrite`, and fallible results contain an owned `BindingError`.
  See the [binding migration guide](docs/development/diplomat.md).
- Python keeps its high-level API but removes `FfiLibrary`, the CFFI loader,
  and custom native-library/header environment overrides. Install the matching
  wheel, which bundles its Nanobind extension and native library.
- XML entrypoints require UTF-8 XML 1.0 without DTDs and enforce an 8 MiB limit
  for complete documents, including signed output. Signing rejects mismatched
  keys, different existing certificates, invalid reference bindings, and
  externally owned or ambiguous signatures.

### Added

- Complete local ZATCA validation through Rust, CLI, C/C++, and Python: XSD,
  all 257 CEN/KSA assertions, and applicable signature/QR integrity checks.
  Reports distinguish rejection, missing context, and execution failure.
  See [local validation](https://docs.fatoority.com/reference/invoice-validation/).
- Generated C++ ownership wrappers and Python native bindings for invoices,
  signing, keys, CSRs, credentials, and HTTP responses.
- Seeded property tests, bounded XML/QR/signing fuzz targets, and independent
  canonicalization, signature-tampering, and schema-negative regressions.

### Fixed

- Preserve unrelated XML bytes, comments, processing instructions, and extension
  content during signing. Re-signing with the same certificate and preserved
  signing time produces identical bytes and verifies the complete result.
- Align hash exclusions with exact QR identifiers and preserve valid text across
  excluded subtree boundaries. Preserve the certificate's original SPKI encoding
  in QR tag 8 and escape issuer text consistently with SignedProperties digests.
- Preserve invoice flags and free-text values, including CR/CRLF, across XML
  import and output. Reject truncated or duplicate QR TLV tags.
- Preserve literal CSR distinguished-name values and improve binding ownership,
  failure recovery, HTTP, and CLI regression coverage.
- Validate large UBL decimal values with a narrowly scoped compatibility shim;
  retain lexical, declared-type, attribute, ordering, and namespace constraints.
  Resolve bundled schema paths consistently across platforms.

### Distribution

- Synchronize all four Rust crates and the Python package at 0.3.0.
- Use roxmltree for XML interpretation, xml-sec for C14N 1.1, and xsd-schema for
  XSD validation. libxml2 remains only in optional reference tools.
- Remove libxml2 installation, linking, and bundling from normal builds,
  Linux/macOS/Windows CLI and FFI archives, and Python wheels. Verify the actual
  artifact dependency closure in CI.
- Ship generated C/C++ headers with FFI archives and retain the bundled native
  library layout in repaired Python wheels.

## [0.2.0] - 2026-09-18

This release breaks compatibility with 0.1.x in Rust, the C ABI, Python, and
serialized invoice data. Upgrade bindings and their native library together.

### Breaking changes

- Invoice numbers use the crate-owned `Decimal` type. Rust callers construct
  values from strings or integers; JSON encodes them as decimal strings. Python
  accepts `decimal.Decimal`, `str`, or `int` and rejects floats. C numeric inputs
  are UTF-8 strings, and numeric getters return owned strings. See the
  [numeric migration guide](https://docs.fatoority.com/reference/numbers/).
- Rust `InvoiceBuilder` configuration methods consume and return the builder.
  Chain calls or assign their result back. `build()` consumes the builder on
  success and failure. C and Python retain mutable setters, but their builder
  handles are consumed by `build()` as well.
- `SignedInvoice` exposes `xml()` for borrowing and `into_xml()` for consuming
  its exact signed XML. C and Python expose copied and consuming XML accessors;
  discard a handle after using the consuming accessor.
- Public errors retain typed causes and structured details using crate-owned
  types. C errors are opaque handles with accessor functions and an explicit
  free function. Rebuild C/C++ callers against the generated 0.2.0 headers.
  See [error ownership and classification](https://docs.fatoority.com/reference/errors/).
- Invoice HTTP responses retain their status and body alongside typed validation
  results. Use `outcome()` or `ensure_accepted()` to distinguish invoice
  acceptance from a successful HTTP request. Handle rejected and unknown
  outcomes explicitly. Cleared invoice XML is decoded through the response
  accessor. See the [API client guide](https://docs.fatoority.com/reference/api-client/).
- XML generation uses inherent `FinalizedInvoice::to_xml()` and
  `to_xml_with_format()` methods. Remove `ToXml` imports and replace
  `to_xml_pretty()` calls with `to_xml()`. `InvoiceView` and `InvoiceXml` are
  internal, and `PartyRole` is sealed against downstream implementations.
- Addresses use `district` for XML `CitySubdivisionName`; the redundant
  `subdivision` field and constructor argument have been removed in every
  binding. See the [public API migration](https://docs.fatoority.com/contributing/).

### Fixes and additions

- Validate decimal amounts and totals without floating-point conversions,
  including half-up rounding, VAT category aggregation, supplied line VAT,
  prepayments, and payable-rounding adjustments.
- Enforce validated wrapper invariants during deserialization and expose
  structured invoice validation reports. Rust XML validation covers XSD;
  complete ZATCA business-rule validation remains separate work.
- Preserve optional address fields during XML import and output.
- Preserve HTTP error status and bodies, reject unexpected redirects, and
  report malformed success responses without treating them as acceptance.
- Correct Arabic CSR property decoding, certificate-template ASN.1 encoding,
  CSR name ordering, and validation of CSR capability flags.
- Align signing and QR output with recorded SDK behavior, including the QR
  timestamp and SignedProperties digest when re-signing formatted XML.
- Add a frozen 53-case ZATCA SDK `238-R3.4.8` corpus and offline regressions for
  canonical bytes, hashes, signatures, QR fields, XSD results, and CSRs. The
  [SDK compatibility notes](docs/development/sdk-parity.md) describe coverage
  limits and the recorded QR rounding and foreign-currency differences.
- License original project code under `MIT OR Apache-2.0` and include
  [third-party notices](THIRD_PARTY_NOTICES.md). Upstream materials retain their
  own terms; the notice records unresolved provenance separately.

### Distribution

- Report the CLI package version through the `--version` flag.
- Synchronize Rust crates and the Python package at 0.2.0.
- Validate versions and publication tags in CI and dry-run Cargo packaging.
- Build wheels and native assets on release PRs before tagging. Native GitHub
  assets upload only after every native build succeeds.
- Use the Cargo lockfile for native builds. Test installed wheels by calling
  the native library, and restrict Windows wheels to the supported AMD64 target.
- Bundle the generated ABI header in Python wheels so address constructors and
  the complete binding declarations are available outside a source checkout.
- Repair Windows wheels for runtime-loaded DLL dependencies. Windows CLI and
  FFI ZIP archives include vcpkg DLLs and their installed license material.
  Windows CLI users should extract the complete archive before running it.
- Require CFFI 1.17+ so Windows loads repaired wheel dependencies through the
  registered DLL search directories.

[0.2.0]: https://github.com/mqqz/fatoority/compare/v0.1.3...v0.2.0

[0.3.0]: https://github.com/mqqz/fatoority/compare/v0.2.0...v0.3.0

[0.4.0]: https://github.com/mqqz/fatoority/compare/v0.3.0...v0.4.0
