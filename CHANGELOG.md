# Changelog

## Unreleased

Renewing production credentials now tells you when ZATCA wants compliance checks
first, and the HTTP client has limits and settings. An error says whether the request
can have reached ZATCA, and you can keep ZATCA's answer before it is decoded. Renewals,
the test endpoint and the errors of requests for credentials are breaking changes. Before-and-after code for each language: [0.8 to 0.9](https://docs.fatoority.com/guides/migrate-0.9/).

Invoices state their issue time in Riyadh time. In UTC, a sale between 00:00 and 03:00 in
Riyadh has the date of the day before, which can put it into the wrong VAT period. The
date, time and QR code of new invoices look different, but state the same moment.

The methods that calculate the invoice hash have clearer names in every language.
The old names still work and are deprecated.

### Rust (`fatoora-core`)

#### Changed (breaking)

- The schema check refuses a few rare mistakes that it accepted, in every binding: a no-break
  space or other character that is not XML white space between two elements, the time
  `24:00:00` with a tiny fraction, `xmlns:p=""`, and a processing instruction whose name has a
  colon or is `xml` with capital letters. The last two are XML errors. See
  [the schema check](https://docs.fatoority.com/guides/migrate-0.9/#schema-check).
- Every function that reads XML refuses two more XML errors, in every binding: a reference to
  something that is not a character, such as `&#xD800;`, which was read as `U+FFFD`, and a
  processing instruction whose name is `xml` with capital letters.
- The ZATCA check refuses a currency code that has a character of a regular expression, such as
  `USD|SAR` or `S.R`, in every binding. The rules `BR-KSA-CL-02`, `BR-KSA-88` and `BR-KSA-89`
  used the code as a regular expression, like ZATCA's SDK, so `USD|SAR` in the exchange rate of
  an invoice in SAR was accepted, and `[` was an error instead of a report. Codes such as `SAR`
  have the same result as before.
- `ZatcaClient::renew_csid` returns a `RenewalOutcome` instead of production
  credentials: `ComplianceRequired(ComplianceCsid)` or `Renewed(ProductionCsid)`.
  `prepare_renew_csid` returns a `RenewalRequest`, which decodes to the same
  outcome.
- The environment variable `FATOORA_ZATCA_BASE_URL` no longer changes where
  requests go. While it is set, creating a client without an explicit endpoint is
  an error, so that tests that rely on it do not reach ZATCA. Use
  `ZatcaClient::builder(env).endpoint(url)`.
- Every client has limits: 60 seconds for a request, 10 seconds to connect and
  16 MiB for a response. `ZatcaClient::new` had none. `with_timeout` still sets the
  first one.
- `ZatcaError::InvalidTimeout` is removed. A timeout of zero is
  `ZatcaError::ClientConfig(ClientConfigProblem::InvalidTimeout)`, still with the kind
  `InvalidInput`.
- `ZatcaClient::new` and `with_timeout` take `impl Into<Config>`, so an `Environment`
  works too. An argument whose type Rust has to infer, such as `Default::default()`,
  now needs its type.
- `accept_language` takes `en` or `ar`, in any case and with or without a region, such as
  `ar-SA`. Another value is `ClientStateProblem::UnsupportedLanguage`, before anything is
  sent. Everything except a lowercase `ar` silently asked for English, also `AR`.
- `ClearanceMode` is removed, and `report_simplified_invoice`, `clear_standard_invoice` and
  their `prepare_*` forms no longer take one. The call decides the `Clearance-Status` header:
  `1` for a clearance and `0` for a report. With the right mode the requests are the same as before.
- `ZatcaError::ClearedInvoice` has a `ClearedInvoiceProblem` in the field `problem`,
  instead of the text in `message`. The error also covers the new checks below. Its kind
  is always `Parse`.

- `ValidationResults::info_messages` returns `&[ValidationMessage]`, like `warning_messages` and
  `error_messages`, and `MessageList` is removed. ZATCA sends one message without a list
  sometimes, and every caller had to match that. The JSON of a response is the same.
- An identifier that is added before its party fails the build: `seller_identifier` before
  `seller`, or `buyer_identifier` before `buyer`, is `Missing` for `Seller` or `Buyer`. The
  identifier was kept for the party that came later. See
  [a party owns its identifiers](https://docs.fatoority.com/guides/migrate-0.9/#party-identifiers).
- `InvoiceBuilder::issue_datetime` takes the new `IssueTimestamp`: Riyadh time
  (`2026-03-01T00:30:00`) or UTC (with `Z`). A `Timestamp` is written in Riyadh time; a
  `DateTime` was written in UTC. Calls with `.parse()?` compile as before.
- The public API no longer has types of `chrono`, and the feature `chrono` is removed. The new
  `fatoora_core::Timestamp` is a moment, with `Timestamp::now()`. `Certificate::not_before` and
  `not_after`, `SignedProperties::signing_time` and `evaluated_at` in the options and the report
  of the ZATCA check have it. It reads RFC 3339 and is written in Riyadh time, or in UTC with
  `to_utc_string`. It converts from and to `std::time::SystemTime`, and so to the types of
  `chrono`, `time` and `jiff`. See
  [the guide](https://docs.fatoority.com/guides/migrate-0.9/#timestamp).
- fatoority no longer depends on `chrono`, which is unmaintained (RUSTSEC-2026-0543). If
  `cargo-deny` or `cargo audit` has an exception for it only because of fatoority, remove the
  exception.
- The local ZATCA check (BR-KSA-04 and BR-KSA-98) gives findings for issue dates in years up to
  999999, before and after the year 0, as the SDK does. Beyond the year 262142 it failed.
- `InvoiceTimestamp` is removed. `Timestamp` replaces it.
- Text for a date or time must have the exact form, also in the XML of an invoice. Dates such
  as `2026-3-1` or `22-8-7`, which was the year 22, a leap second such as `23:59:60`, and
  `evaluated_at` as `2026-03-01T09:00:00+0300` in the JSON of the validation options were
  accepted. A time outside the years 0 to 9999 in UTC is an error too. This applies to every
  binding and the command line.
- Saved `InvoiceData` whose issue date and time do not state its moment is refused. The invoice
  would have another issue time when it is read again. The library does not save such data.
- `evaluated_at` in saved `ZatcaValidationOptions` is written in Riyadh time, not with the
  offset that it was given.
- `InvoiceData::issue_datetime` returns this `IssueTimestamp`, on the clock that the invoice
  states. It was the moment in UTC, which gave a new invoice that was built from it the date of
  the day before, for sales between 00:00 and 03:00 in Riyadh. `issue_datetime().timestamp()` is
  the moment. As text, an `IssueTimestamp` has its offset, as in
  `2026-03-01T00:30:00+03:00`.
- Requests for credentials report HTTP errors like requests for invoices. HTTP 401 is
  `ZatcaError::Unauthorized`, and 400, 403 and other refusals are `ZatcaError::Response`,
  with the kind `Api`. They were `InvalidResponse` with the kind `Parse`. A 2xx response
  without usable credentials is `ZatcaError::ResponseDecode`, and a body that stalls is
  `ZatcaError::ResponseRead`, which has the status.
- If the body of an error response breaks off, the error of an invoice request comes from
  the status, as for credentials: HTTP 401 stays `Response` and is not transient. Only a
  2xx, 400 or 409 response, or a 303 for a clearance, is `ResponseRead`.
- A request with an OTP, for first credentials or a renewal, that gets no complete answer is the
  new `ZatcaError::CredentialsResponseLost` instead of `NetworkError`, `ResponseRead` or
  `ResponseTooLarge`. `is_transient()` and `should_resend_to_confirm()` are `false` for it,
  because ZATCA takes an OTP once: get a new one. The kind is still `Network`. The exchange for
  production credentials has no OTP and is unchanged.
- `is_transient()` and `should_resend_to_confirm()` are `false` for every answer to a request with
  an OTP, also a complete HTTP 429 or 5xx. They said that the same request may work later.
  `http_status()` and `retry_after()` are the same as before.
- Serialized `CsidCredentials` have a `kind`, `"compliance"` or `"production"`, and loading them
  as the other type is an error. Before, compliance credentials loaded as production ones, and
  the client then reported and cleared with them. Credentials saved before 0.9 have no `kind`
  and load as either type: save them again to add it. In a format without field names, such as
  `bincode`, load them as the new `LegacyCsidCredentials` and say which they are. `Serialize`
  and `Deserialize` are only implemented for `ComplianceCsid` and `ProductionCsid`.
- `CsrProperties` checks the formats of ZATCA's guideline, in `new`, `from_str` and
  `from_file`: the VAT number has 15 digits that start and end with 3, the serial number has
  the form `1-...|2-...|3-...`, the invoice type permits standard or simplified documents, and
  the unit of a VAT group member is its 10-digit TIN. Such values were accepted, and ZATCA
  refused the request, which cost a one-time password. The error is `CsrError::Validation`
  with the field.
- A failed connection is the new `ZatcaError::ConnectFailed` instead of `NetworkError`.
  Nothing was sent then. `is_transient()` and the kind are the same as before.
- `ZatcaError::ClientState` has a `ClientStateProblem`, such as `EnvironmentMismatch`,
  instead of a text. The messages for the wrong type of invoice changed (`InvoiceNotSimplified`
  and `InvoiceNotStandard`), also in the bindings, and the others are the same. Its kind is `InvalidInput` instead of
  `Internal`, which stands for a bug in the library.
- An HTTP 303 with which ZATCA says that clearance is disabled is the new
  `ZatcaError::ClearanceDisabled` instead of `Response`. Any other HTTP 303 is still
  `Response`.
- `Csr::from_der` fails with the new `CsrError::Decode`, of the kind `InvalidInput`, if it
  cannot read a CSR. It was `CsrError::DerEncode` with the kind `Crypto`, which is now only
  for writing one.
- A successful response that is not UTF-8 text is the new `ZatcaError::ResponseEncoding`.
  In invoice responses the wrong bytes were replaced. A clearance with HTTP 208 is still a
  duplicate, whatever its body is.
- A `ValidationIssue` names the field to change. A blank line ID was `LineItemDescription`, a
  negative quantity or a wrong VAT rate `LineItemUnitPrice`, a wrong charge
  `InvoiceLevelDiscount`, and a wrong prepaid or rounding amount `InvoiceLevelCharge`. The new
  variants of `InvoiceField` are `TaxExemption`, `VatBreakdownRate`, `VatBreakdownTaxableAmount`,
  `VatBreakdownTaxAmount`, `TaxCurrencyAmount`, `PrepaidAmount`, `PayableRoundingAmount`,
  `LineItemGrossPrice`, `LineItemPriceDiscount`, `LineItemPriceBaseQuantity`,
  `LineItemPriceBaseQuantityUnitCode`, `LineItemAllowance`, `LineItemCharge` and
  `LineItemGrossAmount`. See
  [the field that an error names](https://docs.fatoority.com/guides/migrate-0.9/#error-fields).
- `SignedInvoice::from_xml` fails with the new `ParseError::Integrity` if the signature, a digest
  or the QR code does not belong to the invoice. It holds a `ValidationFinding` with the code,
  such as `SIGNATURE_DIGEST`, and the layer. It was `ParseError::Qr` with the code in the text.
  The kind is still `InvalidInput`. If the check cannot run, for example because a namespace is
  relative, the error is `ParseError::XmlParse` with the kind `Xml`, instead of `ParseError::Qr`.
- `invoice::QrPayload` is no longer public. No function returned or took one, so it could only be
  named. `SignedInvoice::qr_code` gives the QR code, as before.
- `XmlFormat` has no `Default`. It was `Compact`, which is not what `to_xml` writes and `sign`
  signs, and the two have different invoice hashes. Write `XmlFormat::Compact` for the same XML
  as before. No XML changes.
- A price base quantity that is zero or negative is `OutOfRange` for `LineItemPriceBaseQuantity`
  instead of `InvoiceError::Decimal`. A base-quantity unit without a base quantity is `Missing`
  instead of `OutOfRange`.
- `InvoiceData::vat_category` always gives the VAT category of the first line, and
  `InvoiceBuilder::vat_category` has no effect. An invoice that was built with another category
  changed when it was read back from its XML, and was not equal to the one that was built. The XML
  and the totals never used the category, so they are the same.
- `InvoiceData` that 0.6 or earlier saved with serde is no longer converted. Loading it fails if it
  has a discount or charge only in `invoice_level_discount`, `invoice_level_charge` or
  `allowance_reason`, or with `charge` instead of `kind`, as in 0.5. Load it with 0.8 and save it
  again, or read the XML. Data of 0.7 and 0.8 still loads. See
  [saved invoice data](https://docs.fatoority.com/guides/migrate-0.9/#saved-invoice-data).
- JSON of the invoice types, such as `InvoiceData`, `LineItem` and `InvoiceTotals`, needs every
  field that is not optional, such as `adjustments` and `tax_category_count`. Every version since
  0.6 writes them all, so this only concerns older data and JSON written by hand.
- An invoice in XML without lines fails with `ParseError::MissingField("InvoiceLine")` instead of
  `"VatCategory"`. A missing or unknown VAT category on the first line names `LineVatCategory`, as
  on the other lines.
- `From<AllowanceCharge> for DocumentAdjustment` is removed. It dropped whether the entry was a
  discount or a charge, so a charge that was passed to `allowance` became a discount without an
  error. Use `InvoiceBuilder::adjustment(entry)`.
- `LineItemBuilder::build` refuses a supplied `line_vat_amount` above zero in the category `Zero`,
  `Exempt` or `OutOfScope`: a `Mismatch` for `LineItemVatAmount`, with the supplied amount and the
  expected `0`. The line was built with that VAT, but the invoice had none. XML and saved lines
  with such an amount still load, and `InvoiceBuilder::line_item` still takes them. See
  [the VAT amount of a line without VAT](https://docs.fatoority.com/guides/migrate-0.9/#line-without-vat).
- `InvoiceBuilder::build` refuses a prepayment line whose VAT amount does not fit its rate: a
  `Mismatch` for `VatBreakdownTaxAmount`, with the line, the supplied and the expected amount. The
  wrong VAT went into the amount to pay. Rounding differences are allowed, and XML with such a line
  still loads. See
  [the VAT amount of an advance payment](https://docs.fatoority.com/guides/migrate-0.9/#prepayment-vat).
- A purchase order ID, a contract ID or an identifier of a party or an item that is set, but
  blank, is `Empty`, also if only its scheme is blank. It says nothing, and an invoice with one
  could be signed but not read again. XML in which the scheme of an item identifier is blank is
  refused too, as for a party. The new variants of `InvoiceField` are
  `PurchaseOrderId`, `ContractId`, `SellerIdentifier`, `BuyerIdentifier`,
  `LineItemSellerIdentifier`, `LineItemBuyerIdentifier` and `LineItemStandardIdentifier`. See
  [blank IDs](https://docs.fatoority.com/guides/migrate-0.9/#blank-ids).
- `InvoiceBuilder::build` refuses an invoice on which every line deducts an advance payment, with
  `Missing` for `LineItems`. It has no VAT breakdown, which ZATCA refuses (BR-CO-18). One
  from 0.8 cannot be read.
- `InvoiceBuilder::build` refuses text that could not be read again: a character that XML cannot
  have is `InvalidFormat` for its field, and a blank seller name is `Empty` for `Seller`. Before,
  signing failed without the name of the field. The new variants of `InvoiceField` are `Note` and
  `PaymentAccount`. A part that was loaded from changed JSON, such as a seller without an address,
  is refused too. See
  [text that cannot be read again](https://docs.fatoority.com/guides/migrate-0.9/#unreadable-text).
- `InvoiceBuilder::build` removes the white space around identifiers, their schemes, unit codes and
  payment codes, as reading the XML always did. So `FinalizedInvoice::from_xml` gives an invoice
  that is equal to the one that wrote the XML. For the same reason, it drops bits of `InvoiceFlags`
  that have no name and stores the amount of a loaded line adjustment that has only a percentage.
- `FinalizedInvoice::to_xml` refuses an invoice with more than 100,000 elements, which
  `from_xml` could not read.

#### Added

- `LineItem::prepayment` makes the line that deducts an invoice for an advance payment from a
  reference and the VAT breakdown of that invoice. Before, you built a line without a price and
  set the document type code `386` on the reference yourself. Without the code, the line was an
  ordinary one.
- `InvoiceBuilder::build` adds up the prepaid amount from the prepayment lines if
  `prepaid_amount` is not called. It was zero, which failed. An amount that is set, also zero,
  must still be equal to the sum, and XML that leaves the amount out still fails.
- `InvoiceBuilder::adjustment` adds an `AllowanceCharge` that was read from another invoice,
  as `add_adjustment` in the bindings does. It stays a discount or a charge. The method of this
  name was removed in 0.7.
- `HttpResponse::exceeded_limit` gives the limit of a response whose body is larger than
  it, and `None` for a complete body and for one that broke off. Store it with an
  incomplete response and give it back with `too_large`. `is_complete` alone could not
  tell the two apart, so a stored response that was too large came back as one that broke
  off: `ResponseRead` instead of `ResponseTooLarge`, with `is_transient()` true, although
  the same request gets the same error until the limit is raised. The example for stored
  responses now keeps the limit and the time to wait, so an HTTP 429 also keeps its
  `retry_after`.
- `ZatcaError::outcome` gives what ZATCA decided about the invoice, if the error is its
  answer: the same `InvoiceOutcome` as `ValidationResponse::outcome`. A rejection with
  HTTP 400 is an error and one with HTTP 200 is a response, and both are now asked in the
  same way.
- `ZatcaClientBuilder::disable_sandbox_clearance` makes the sandbox answer every clearance as
  if ZATCA had disabled clearance, to try what your application does then. For simulation and
  production, or with their address as the endpoint, `build` fails with
  `ClientConfigProblem::SandboxOnly`.
- `ValidationResponse::match_cleared_invoice` checks that the cleared invoice in a
  response is the one you submitted, and returns it as a `ClearedInvoice` with the exact
  XML, UUID, invoice hash and QR code. It is `None` if ZATCA accepted the invoice without
  returning it; a rejection, another kind of response and another invoice are errors. So is a
  duplicate (HTTP 208) whose body cannot be read: `UnreadableResponse`, also for
  `cleared_invoice_xml`, which gave `None`. If only another field is wrong, the invoice is kept.
  `ClearedInvoice::verify_signature` checks the new
  signature with the certificate in the invoice. It does not check whose certificate that
  is, and always fails in the sandbox, which returns a certificate that does not match.
- `LineItem::gross_amount` gives the amount of a line with VAT (KSA-12), as the XML states it,
  and `None` if the line leaves it out. Before, only `has_gross_amount` said whether it was
  there, and `Decimal` has no arithmetic to add the two amounts.
- `ClearedInvoice::signer_certificate` gives the certificate next to ZATCA's signature, to record
  who signed or to notice that the key changed. It is read and not checked.
  `Certificate::public_key_spki_der` gives the bytes of the key of any certificate, to compare
  two: `public_key` only reads a secp256k1 key, and the simulation signs with P-256.
- Signing at a time that you give instead of the time of the system clock:
  `FinalizedInvoice::sign_at` and `begin_signing_at`, `InvoiceSigner::sign_xml_at` and
  `invoice::xml::begin_signing_at`, with a `Timestamp`. The certificate must be valid at
  that time, and it is the signing time in the invoice. For an application that decides with
  another clock, such as its database, and for tests.
- `ZatcaClient::report_standard_invoice` and `prepare_report_standard_invoice` report a
  standard invoice, credit note or debit note after `ZatcaError::ClearanceDisabled`. The
  client never does that by itself: pass the same signed invoice. The new
  `InvoiceOperation::StandardReporting` reads the response, for which HTTP 409 is an error.
  This follows ZATCA's documents and the answers of the sandbox. Simulation and production
  could not be checked, see [the evidence](https://docs.fatoority.com/development/clearance-disabled-evidence/).
- `ZatcaClient::builder` with `timeout`, `connect_timeout`, `max_response_bytes`,
  `endpoint`, `proxy` and `no_proxy`. The client has getters for the first four.
  `Config` implements `From<Environment>`.
- `ZatcaError::ClientConfig` with a `ClientConfigProblem`, for a setting that cannot
  be used. A production client only takes an `https` endpoint, or `http` to the same
  machine without a proxy.
- `ZatcaClient::send(&request)` sends a prepared request and returns the `HttpResponse` as it
  arrived: status, headers, exact bytes, whether the body is complete and
  `retry_after()`. Store it, then pass it to `decode_response` of the request. The other
  calls work as before.
- `ZatcaError::is_unsent` is true if the request certainly never left, and
  `ZatcaError::retry_after` is the time the server asked to wait. `http_status` now also
  works for `Unauthorized` and `ServerError`.
- `should_resend_to_confirm` on `ZatcaError` and `ValidationResponse` is true if ZATCA may
  have the reported or cleared invoice, and sending the same signed XML again is the way to
  find out. Unlike `is_transient` it covers a successful response that cannot be read or is
  too large, and an unknown outcome. It is false for an unsent request, which has nothing to
  confirm, and for a standard invoice reported with HTTP 409, because sending that again does
  not settle it. An answer whose body is lost counts by its status. The client still never sends anything again on its own.
- `SignedInvoice::from_xml` and `from_file`, and the same on `FinalizedInvoice`, in place of
  the functions in `invoice::xml::parse`. `ParseError` is in `invoice` too.
- `ZatcaFinding` has `code`, `message`, `severity`, `layer`, `location` and `assertion_site`.
- `InvoiceType` is `Copy`.
- `ZatcaError::ResponseTooLarge`. The limit is enforced while the body is read, also
  without a `Content-Length`.
- `SignedInvoice::compute_invoice_hash`, `FinalizedInvoice::compute_invoice_hash`
  and `invoice::compute_invoice_hash(xml)` calculate the invoice hash.
  `SignedInvoice::invoice_hash` still reads the hash stored in the signed XML.
- `CsidCredentials::certificate` reads the certificate in the credentials, so you no
  longer decode the `binarySecurityToken` yourself:
  `InvoiceSigner::new(credentials.certificate()?, key)`. For a stored token there is
  `Certificate::from_binary_security_token`. A token in another form is the new
  `CertificateError::BinarySecurityToken`, with a `BinarySecurityTokenProblem` and
  without the token.
- `Certificate::public_key` gives the public key as a `PublicKey`, or
  `CertificateError::UnsupportedKey` if it is not a secp256k1 key.
  `PublicKey::to_spki_der`, `to_spki_pem` and `to_sec1` (the uncompressed point) write
  the forms that its constructors read.
- `ChainPosition` holds the invoice counter and previous invoice hash of the next
  invoice. `first()` gives a device's first position, and `after(counter, hash)` or
  `after_invoice(&signed)` the one that follows. It refuses a counter of zero, a
  counter with no successor and a hash that is not the Base64 of a SHA-256 digest.
  You still store and lock the last invoice's values yourself.
- `InvoiceBuilder::chain_position` sets both values. `build` fails if
  `invoice_counter` or `previous_invoice_hash` was also set to another value.
  The existing setters work as before.
- `ensure_chain_position(&position)` on `FinalizedInvoice` and `SignedInvoice` fails
  unless the invoice has both values, and reports the counter and the hash separately.
- `Validator::validate_for_issuance` is a strict check of a signed invoice, as the last
  step before you issue and send it. It returns a `LocallyValidatedInvoice` with the exact
  invoice, its report and its warnings, or an `IssuanceValidationError` with every finding.
  It takes the `ChainPosition` and the time to check against, so neither can be forgotten.
  Both results have the same `report()`, an `IssuanceReport` that serializes as JSON. Its
  `outcome()` is the verdict on the whole run: `Passed`, `Rejected` or `Incomplete`. It has
  the findings about the counter and the certificate, which its `profile_report()`, the
  report of `validate_zatca`, does not: that one can be valid in a rejected run.
  Besides the ZATCA profile it checks the invoice counter, and that the signing certificate
  has the right VAT number, permits the type of invoice and has not expired. These
  findings have the new layers `ValidationLayer::InvoiceCounter` and `Certificate`. It is a
  local check: ZATCA can still reject the invoice. `validate_zatca` works as before.
- `Error::IssuanceValidation`, with the details type `issuance_validation`.
- `ValidationResponse::decode_response` decodes a stored `HttpResponse` to a report, a
  clearance or a compliance check, without the client, invoice or credentials. It only needs
  the `InvoiceOperation`. A restarted program reads the same outcome or error again, with the
  time to wait. `InvoiceRequest::decode_response` and the client use the same decoder. With
  `HttpResponse::interrupted` and `too_large` you say that part of the body is missing. Such a
  response is never accepted and never a duplicate.
- `ComplianceCsid::decode_response`, `ProductionCsid::decode_response` and
  `RenewalOutcome::decode_response` do the same for credentials. They take the
  environment, which the response does not contain. The prepared requests use them too, so
  credentials of which a part is missing give the same error with and without the request.
- `Csr::from_pem` reads the PEM text of `Csr::to_pem`, so that you can save a CSR and
  use it later. There was only `from_der`.
- `InvoiceRequest::operation`, and `env` on the prepared requests for credentials,
  return the value to store with the response.
- `SignedInvoice::to_submission_json` writes the JSON that ZATCA receives for reporting,
  clearance and compliance checks, without credentials, for a queue or your own HTTP code.
  The client and `fatoora invoice-request` use it too. `SignedInvoice::from_submission_json`
  reads it back and fails with `ParseError::SubmissionJson` and a
  `SubmissionJsonProblem` unless the UUID and hash belong to the XML in it.
- `ZatcaError::code` gives a stable name for a client error, such as `api_response_too_large`
  or `network`, to store or to map to an error of your own. It is the `type` of
  `Error::details_json`, so the names are the same as in the bindings.
- `SigningKey::public_key` and `Csr::public_key` give the public key of a private key and
  of a certificate request, as the `PublicKey` that a certificate also gives. `Csr::verify`
  checks that a request is signed by its own key, which `Csr::from_pem` and `from_der` do
  not check. Together they show that a saved request and a saved key belong together,
  before a one-time password is used.

#### Deprecated

- `SignedInvoice::hash`, `FinalizedInvoice::hash` and `invoice::hash_xml`, for the
  names above. The values are the same.
- `parse_signed_invoice_xml`, `parse_finalized_invoice_xml` and their `_file` variants in
  `invoice::xml::parse`, for `from_xml` and `from_file` above.
- `decode(status, body)` on the prepared requests, for `decode_response`, which takes an
  `HttpResponse`. A status and a body do not say if a part is missing, or how long to wait.
- `InvoiceBuilder::seller_identifier`, `seller_identifiers`, `buyer_identifier` and
  `buyer_identifiers`, for `Party::identifier` on the party before it goes to the builder:
  `builder.seller(seller.identifier(id))`.
- `InvoiceBuilder::vat_category`, which `build` no longer needs: remove the call. For
  `InvoiceData::vat_category`, read `InvoiceTotals::vat_breakdown`, which has the totals of each
  category. See
  [an invoice has no VAT category of its own](https://docs.fatoority.com/guides/migrate-0.9/#invoice-vat-category).
- `LineItem::from_totals` and `try_from_parts`, for `LineItem::builder`, which names each value
  and makes the same line. `try_from_parts` accepted a VAT rate and a VAT amount in the wrong
  order. Its documentation said that it checks the VAT amount against the calculation; it keeps
  the amount as given, and so does the builder. `LineItem::new` stays. See
  [lines with your own amounts](https://docs.fatoority.com/guides/migrate-0.9/#line-constructors).

#### Fixed

- The schema check accepts Base64 values with spaces or line breaks, such as a certificate that is
  wrapped in lines, and a time with more than 28 digits in its fraction, in every binding. The XML
  Schema standard allows both.
- `SignedInvoice::from_xml` and `from_submission_json` read every invoice that this version signs.
  They refused one with a blank note, buyer name or part of an address, and a seller address
  without its street, building number, city or postal code, so a stored invoice could not be sent
  again. `FinalizedInvoice::from_xml` reads them too, also in a cleared invoice. This applies to
  every binding.
- `Decimal` reads every value that fits without the zeros at the end of its fraction. An amount
  such as `7922816251426433759354395033.00`, which the library writes, was `OutOfRange`.
- `InvoiceBuilder::seller` and `buyer` replace the party with its identifiers. The
  identifiers from `seller_identifier` and `buyer_identifier` were kept apart and added
  when the invoice was built, so they went to whichever party was set last: after
  `.seller(a).seller_identifier(x).seller(b)`, seller `b` had `x`. An identifier now
  belongs to the party that is set when it is added.
- `InvoiceBuilder::payment_instruction` states the reason first on every payment means of
  a credit or debit note, and on the first one of other invoices, whether you call it
  before or after `payment_means`. The notes of the payment means follow. In 0.8 it only
  went on the first payment means, so a further one without a note failed BR-KSA-17, and a
  call after `payment_means` deleted the notes that were there. Some credit and debit
  notes that pass ZATCA's check today gain a note, and another reason on a payment means,
  such as the old one of a copy, comes after the general one. No note is removed. A
  payment means that already starts with the same note does not get it twice. Without any
  payment means, `PaymentMeansCode` is now `Missing` instead of `Empty`. This applies to
  every binding. See
  [the reason and the notes of a payment](https://docs.fatoority.com/guides/migrate-0.9/#payment-instruction).
- The response that an error keeps, `HttpResponseError::validation_response()`, is never
  accepted. For an HTTP 400 with a body that says `REPORTED` or `CLEARED`, its `outcome()`
  was `Accepted` and `ensure_accepted()` passed, while `ZatcaError::outcome()` said
  `Unknown`. `ValidationResponse::outcome()` now reads the status with the body: only a 2xx
  status can be `Accepted`, only a 2xx status or HTTP 400 can be `Rejected`, and any other
  error status is `Unknown`, whatever the body says. So the response of an HTTP 401 or 503
  with `NOT_REPORTED` is `Unknown` instead of `Rejected`, and for a 429 or 5xx its
  `should_resend_to_confirm()` is true, like that of the error. Duplicates (clearance 208,
  simplified reporting 409) and the outcome of a decoded 2xx response are the same.
- An invoice that is too large to sign fails with the new `SigningError::TooLarge`, which
  names the limit as an `XmlLimit`, and has the kind `InvalidInput`. Above about 2,000 lines
  it was `SigningError::Xml` with "nodes limit reached" and the kind `Xml`. An invoice of
  more than 8 MiB fails with the new `InvoiceXmlError::TooLarge` when it is written. The new
  `invoice::xml::XmlLimit` gives each limit with `max()`. The limits themselves are the same.
- `FinalizedInvoice::compute_invoice_hash` gives the same `SigningError::TooLarge` for an invoice
  that is too large to write. It was `SigningError::SigningError` with the kind `Crypto`.
- Validation errors have the line index, the supplied value and the calculated one in more cases: a
  line total or price that does not add up, a prepaid amount that differs from the prepayment
  lines, and a wrong allowance, charge or VAT breakdown on a line that is read from XML.
- `Validator::validate_zatca` and `validate_for_issuance` read dates in Riyadh time, whatever
  the offset of `evaluated_at`. The same moment always gives the same report. With a UTC
  clock, an invoice in Riyadh time was dated in the future (BR-KSA-04) between 00:00 and
  03:00, and the 24 hours for simplified invoices (BR-KSA-98) ended three hours late.
  `evaluated_at` in the report always has the offset `+03:00`. This applies to every binding
  and the command line.
- The time in a QR code without an offset is Riyadh time, like the issue time. It was read as UTC.
  `SignedInvoice::from_xml` and the ZATCA check now accept an invoice in UTC whose QR code has
  Riyadh time, as ZATCA's SDK writes it, and `+03:00` in the QR code of an invoice in Riyadh
  time. A QR code whose offset makes it three hours later than such an invoice, such as
  `15:30:00+03:00` for `12:30:00`, is now a `QR_TIMESTAMP` error. The same date and time with
  a `Z` in only one of the two places is still accepted. This applies to every binding and the
  command line.
- The `SigningTime` of a signature is the time when signing began, in UTC. It was the issue
  time of the invoice without its time zone, so it was wrong for an invoice signed later, and
  three hours off for one with an issue time in Riyadh time. XML that already states a signing
  time keeps it, and signing it again still gives the same bytes. Signing an invoice twice from
  the start now gives two signing times. This applies to every binding and the command line.
- Validating an invoice with thousands of VAT breakdowns takes about a second. It took up to a
  minute, because the rules BR-S-08 and BR-S-10 went through the whole invoice again for each
  breakdown. The findings are the same. This applies to every binding and the command line.
- `validate_zatca` and `validate_for_issuance` accept invoices with more than 315
  standard-rated lines. They stopped with `CapacityExceeded`. The rules for VAT categories
  (such as BR-KSA-84) now report a problem once, and not again for every standard-rated line,
  and validating an invoice with thousands of lines is several times faster. This applies to every
  binding and the command line.
- Signing works with a certificate that states a default value which DER leaves out, such as
  `critical FALSE` for an extension. It was read, but signing failed with
  `SIGNATURE_CERTIFICATE_DIGEST`, because the digest came from another encoding of the
  certificate. Every other certificate gives the same signed invoice as before. This applies to
  every binding and the command line.
- The invoice hash is right for XML with some rare line ends: an old Mac line end (a CR without
  LF) directly before or after a reference such as `&amp;`, and a CR in a processing instruction.
  ZATCA's SDK refused the invoice after signing, and the integrity check refused a valid one. The
  seller name in the QR code, and other text that is read from an invoice, had the same mistake.
  Invoices from the builder were always right, and so were files with ordinary Windows line
  ends, unless a processing instruction in them has more than one line. This applies to every
  binding and the command line.
- A renewal that ZATCA answers with HTTP 428 gives compliance credentials. They
  were returned as `CsidCredentials<Production>`, so the client let you report and
  clear invoices with them and offered no way to finish the renewal. With 0.8.0,
  rebuild them with `ComplianceCsid::new` from the same request ID, token and
  secret, run the compliance checks, then call `request_production_csid`.
- A renewal is only decoded when its status and `dispositionMessage` agree (HTTP
  428 with `NOT_COMPLIANT`, or HTTP 200 with `ISSUED`) and it has a request ID,
  token and secret. Anything else is the new `ZatcaError::RenewalResponse`, with a
  `RenewalResponseProblem`. A first production credential marked `NOT_COMPLIANT`
  is an error too.
- The proxy settings of the system: `NO_PROXY` ignores the case of host names. On Windows, a
  separate proxy for each protocol and exceptions with a wildcard, such as `10.*`, work. This
  applies to every client that uses the native library.

#### Changed

- `ValidationResponse`, `ZatcaValidationReport` and `ValidationReport` are `#[must_use]`.
  `client.report_simplified_invoice(..).await?;` drops a rejection and
  `validator.validate_zatca(..)?;` drops an invalid report, so both now give a warning
  that names `ensure_accepted()`, `is_valid()` or `has_errors()`. Write `let _ =` if you
  mean it.
- The client no longer lets reqwest send a request again when an HTTP/2 server
  refuses it. One call is one request.
- A plain `http` endpoint never uses the proxy of the system, which would see the
  credentials.
- The client offers post-quantum key exchange (X25519MLKEM768) first. Its first TLS message
  is about 1.5 KB instead of 0.3 KB, which a few old firewalls and proxies cannot handle. This
  applies to every client that uses the native library, except on Android, which has no
  post-quantum key exchange.
- Schema validation is much faster. A thread's repeat validations of a sample
  simplified invoice take about 0.13 ms instead of 4.8 ms, because the prepared
  UBL content models are kept instead of rebuilt for every document. A new
  thread reuses the compiled schemas of a thread that has exited. The first check
  takes about 45 ms instead of 105 ms. Every binding benefits.
- A schema message for an amount that is not a number has the value, its place in the document and
  a severity: `[cvc-datatype-valid] Invalid decimal value '1,5': … (/Invoice/…/PayableAmount)`.
- The documentation of the crate starts with an invoice and its payable amount. The examples use
  `Seller::new`, `ProductionCsid::new`, `ZatcaClient::new(environment)` and `50.into()`. In every
  language they take the counter and previous hash from `ChainPosition`.

- The message of a `NetworkError` has the cause, such as "connection refused".
- `Debug` of an `IssuanceValidationError`, which `?` in `main` prints, has the code, severity
  and location of each finding instead of the whole report.

#### Security

- `Debug` of `ValidationResponse` and `HttpResponseError`, and `details_json()`, no longer
  have the cleared invoice, and `Debug` no longer has the body of an HTTP error.
- The `Debug` output of `InvoiceBuilder`, `SignedInvoice`, `FinalizedInvoice`, `InvoiceData`,
  `PendingInvoiceSignature` and `PendingXmlSignature` only has the UUID and, once it is
  calculated, the invoice hash. It had the whole invoice. `PendingXmlSignature` only has
  the hash.
- Errors from the credential endpoints no longer contain the token and secret of
  an unexpected response, such as an HTTP 428 or a cut-off body. If you logged
  such errors, treat those credentials as leaked.
- `quick-xml` is updated to 0.42, which fixes excessive CPU and memory use on a
  crafted XML tag with a huge number of attributes or namespace declarations
  (RUSTSEC-2026-0194, RUSTSEC-2026-0195). The other dependencies built into the
  packages are updated past their known advisories.
- `roxmltree` is updated to 0.21.3. Some documents made on purpose took very long to read.
- Reading, hashing, signing and checking XML has more limits, in every binding, because some
  documents made on purpose took very long or needed very much memory: 200,000 attributes, 256
  attributes on one element, the number of namespaces, 10,000 digits in a whole number and
  1,000,000 words in values with `xsi:type` (only in the checks), and the number of steps in
  the business rules. They are far above any real invoice. A document above one gives the error
  that the limits had before. In the ZATCA check, a number with more than 400 digits, also as
  an intermediate result, gives `capacity_exceeded`; the limit was 4,096. `XmlLimit` has the
  new `Attributes`, `ElementAttributes` and `Namespaces`. See
  [Limits](https://docs.fatoority.com/rust/reference/invoice-validation/#limits).
- The schema check stops after 1,000 errors, or 8 MiB of messages. The last error says so and
  has the severity `Fatal`.
- The memory that the schema check keeps between documents has a limit.

### Bindings (Python, JavaScript, C#, Kotlin/Java, Dart, C/C++)

#### Changed (breaking)

- Set the seller or buyer before you add an identifier to it. `add_seller_identifier` and
  `add_buyer_identifier` (in each language's spelling) give an invalid-input error while
  their party is not set. The identifier was kept for the party that came later, and a
  buyer identifier without a buyer only failed when the invoice was built.
- The issue time that you read back from an invoice has the offset that the invoice uses, such as
  `2026-03-01T00:30:00+03:00`: as text in JavaScript, C#, Kotlin, Java and C, and as a `datetime`
  in Python. It was in UTC, so another invoice that got this text was dated the day before, for
  sales between 00:00 and 03:00 in Riyadh. Invoices in UTC give the same as before, and a
  `DateTime` in Dart is still in UTC. Text for the issue time can also end with `+03:00`.
- A `datetime` in Python and a `DateTime` in Dart are written on the invoice in Riyadh time
  instead of UTC. Text with a `Z` stays in UTC.
- Renewing returns a renewal outcome, with the same fix as Rust. It has the shape
  that fits each language: a sealed class in Kotlin and Dart, nested records in C#,
  dataclasses for `match` in Python, and a union on `kind` in JavaScript. C and C++
  have an opaque `FatooraRenewalOutcome` with a getter for each kind of credentials.
- A prepared renewal is a `RenewalRequest` instead of a `ProductionRequest`. In Dart
  it is a `PreparedRequest<RenewalOutcome>`.
- `ClearanceMode` is removed, and so is the argument for it, as in Rust. In C the constants
  `FATOORA_CLEARANCE_DISABLED` and `FATOORA_CLEARANCE_ENABLED` are gone too.
- In JavaScript, `new` throws a `TypeError` for every class without a public constructor, and names
  the factory, such as `SignedInvoice.fromXml`. It wrote to the console and gave an empty
  object, whose invoice hash was `""`. `ZatcaClient`, `HttpResponse`, the enums and the errors
  keep their constructors.
- The language for ZATCA's messages is `en` or `ar`, as in Rust. Another value is an
  invalid-input error with the reason `unsupported_language`.
- A renewal whose answer is not clear is a parse error of the type
  `api_renewal_response`, and credential errors never contain the token or secret.
- CSR properties are checked for the formats of ZATCA's guideline: a VAT number of 15 digits
  that starts and ends with 3, a serial number of the form `1-...|2-...|3-...`, an invoice type
  that permits standard or simplified documents, and the 10-digit TIN as the unit of a VAT group
  member. Such values were accepted before, and ZATCA refused the request.
- A request with an OTP, for first credentials or a renewal, that gets no complete answer is a
  network error of the type `api_credentials_response_lost`. It was `network`,
  `api_response_read` or `api_response_too_large`, and said that the same request can be sent
  again. It is not transient and does not ask to send again, because ZATCA takes an OTP once.
  The clients of JavaScript and Dart cannot tell a failed connection from a lost answer, and
  give this error for both.
- A complete HTTP 429 or 5xx to such a request is not transient either, and does not ask to send
  again.
- A refused request for credentials, such as one with a wrong OTP, is an API error with
  the HTTP status, and HTTP 401 an unauthorized error. Both were parse errors. A successful
  response that is not UTF-8 is a parse error of the type `api_response_encoding`.
- A request that does not fit, such as one with the credentials of another environment,
  is an invalid-input error (`InvalidInputError`, `InvalidInputException` or
  `FATOORA_INVALID_INPUT`). It was an internal error.
- `Csr.from_der`, in each language's spelling, gives an invalid-input error of the type
  `csr_decode` if it cannot read a CSR. It was a cryptography error of the type `der_encode`.
- When the connection breaks or the time runs out after the status of a response, the
  asynchronous Python client, Dart and JavaScript now give the same error as Rust. Some of
  them lost the status.
- In JavaScript, reading `secret` and the other 0.8 properties from the outcome
  throws an error that has the outcome, instead of giving `undefined`.
- `FATOORA_ZATCA_BASE_URL` no longer changes the endpoint, and clients have time and
  size limits, as in Rust. JavaScript has no connect timeout, because `fetch` cannot
  have one. Its `sendPrepared` has the other two limits as well. In Dart,
  `ZatcaClient.timeout` is no longer nullable.
- The error details type `invalid_timeout` is now `client_config` with the reason
  `invalid_timeout`.
- In JavaScript, a redirect such as HTTP 303 is an API error with its status, as in the
  other languages. It was a network error without one. A browser hides the status, so there
  it is still a network error, but no longer transient.
- `Xml.ValidateZatca` in C# and `Xml.validateZatca` in Kotlin and Java take a
  `ZatcaValidationOptions` with the previous invoice hash and the time, instead of JSON text.
  Calls without options, or with `null`, work as before.
- The `field` of a validation error is the one to change, as in Rust. New names, such as
  `prepaid_amount`, `line_item_charge` and `line_item_price_discount`, replace wrong ones. See
  [the field that an error names](https://docs.fatoority.com/guides/migrate-0.9/#error-fields).
- Reading a signed invoice that does not match its signature or QR code gives the details type
  `invoice_integrity`, with the code and the layer in `findings`. It was `qr_invalid_field` with
  the code in the text. The error is still an invalid-input error. If the check cannot run, for
  example because a namespace is relative, it is an XML error of the type `xml_parse` instead.
- A purchase order ID, a contract ID or an identifier of a party or an item that is set, but blank,
  is refused, as in Rust: `empty` for `purchase_order_id`, `contract_id`, `seller_identifier`,
  `buyer_identifier`, `line_item_seller_identifier`, `line_item_buyer_identifier` or
  `line_item_standard_identifier`. An invoice on which every line deducts an advance payment is
  `missing` for `line_items`. See
  [blank IDs](https://docs.fatoority.com/guides/migrate-0.9/#blank-ids).
- Building an invoice refuses text that could not be read again, as in Rust: a character that XML
  cannot have is `invalid_format` for its field, also for the new names `note` and
  `payment_account`, and a blank seller name is `empty` for `seller`. IDs and codes lose the spaces
  around them. See
  [text that cannot be read again](https://docs.fatoority.com/guides/migrate-0.9/#unreadable-text).
- A price base quantity that is zero or negative is a validation error for
  `line_item_price_base_quantity`, instead of an error of the type `decimal_out_of_range`. A
  base-quantity unit without a base quantity is `missing` instead of `out_of_range`.
- The VAT category that you read from the data of an invoice is always the one of its first line, as in
  Rust. After building an invoice it was the one from the builder.
- For an XML invoice without lines, the error details name the field `InvoiceLine` instead of
  `VatCategory`. For a missing or unknown VAT category on the first line they name `LineVatCategory`,
  as on the other lines.
- A line with a supplied VAT amount above zero in a category without VAT is refused when it is
  built, as in Rust: a `mismatch` for `line_item_vat_amount`. Such a line that is read from XML can
  still be added to another invoice, except in Python: `add_item` builds the line again, so it
  raises this error. Pass `dataclasses.replace(item, vat_amount=None)` there. See
  [the VAT amount of a line without VAT](https://docs.fatoority.com/guides/migrate-0.9/#line-without-vat).
- Building an invoice fails if the VAT amount of a prepayment line does not fit its rate, as in
  Rust: a `mismatch` for `vat_breakdown_tax_amount`. This includes a line that was read from
  another invoice. See
  [the VAT amount of an advance payment](https://docs.fatoority.com/guides/migrate-0.9/#prepayment-vat).
- In Python, two `PublicKey` objects with the same key are equal and have the same hash.
  Before, each object was equal only to itself. A set or a dict now keeps one of them.

#### Added

- A line for an advance payment: `InvoiceLineItem.prepayment` (`Prepayment` in C#,
  `fatoora_invoice_line_item_prepayment` in C) takes a description, a reference and the VAT
  breakdown of the advance invoice. In Python it takes one breakdown for each VAT rate. Building
  the invoice adds up the prepaid amount if you do not set it. One that you set, also zero, must
  still be equal to the sum.
- A response says which limit its body exceeded: `exceeded_limit` in each language's
  spelling, and `fatoora_http_response_exceeded_limit` in C. It is empty for a complete
  body and for one that broke off. A response of your own takes it back: `exceeded_limit=`
  in Python, `{ exceededLimit }` in JavaScript, `exceededLimit:` in Dart, a last argument
  of `ZatcaHttpResponse.Create` and `create` in C#, Kotlin and Java, and
  `fatoora_http_response_mark_too_large` in C. Store it with an incomplete response. With
  only `is_complete`, a stored response that was too large was read again as one that broke
  off, which is transient, although the same request gets the same error until the limit
  is raised. The examples for stored responses now keep the limit and the time to wait.
- An error says what ZATCA decided about the invoice, if it is ZATCA's answer: `outcome`
  in each language's spelling, and `fatoora_error_outcome` in C. A rejection with HTTP 400
  has the outcome rejected, like a response with HTTP 200. The details have it as
  `outcome`.
- Lists in C#, Kotlin, Java and JavaScript, such as `results.Warnings`, `data.lineItems` or
  `report.stages`, for everything that was read with a length and an index. In C#, Kotlin and Java the items
  are read-only copies, such as `InvoiceLineItemData`, that nobody has to dispose or close. Every method that takes the
  object also takes its copy, so `builder.AddItem(item)` puts an item of one invoice into another. The `Findings` of an
  `IssuanceValidationException` are such copies too. In JavaScript each list is a method that returns an array. The
  adjustments of a line are two lists, `allowances` and `charges`, as in Dart.
- The issue time takes a `DateTimeOffset` in C#, an `OffsetDateTime` in Kotlin and Java and a
  `Date` in JavaScript. The invoice states it in Riyadh time, and a fraction of a second is dropped, as in Rust.
  Text is still possible, in whole seconds. A C# `DateTime` whose `Kind` is `Unspecified` is an
  `ArgumentException`.
- A stored response whose body broke off can be decoded without its request, by the same rules.
  Say that it is not complete when you make the response: `is_complete=False` in Python,
  `{ isComplete: false }` in JavaScript, `isComplete` in C#, Kotlin, Java and Dart, and
  `fatoora_http_response_mark_incomplete` in C. Then decode it as any other stored response.
- The storage example in the guides keeps an answer that broke off too, marked as not complete.
  It threw such an answer away, although its status can help.
- The issue time takes text without a `Z`, such as `2026-03-01T00:30:00`, as Riyadh time, in
  every language except Dart, which only takes a `DateTime`. It was an error.
- C# and the TypeScript declarations have defaults for the optional arguments at the end, as Kotlin already had:
  `InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified)`.
- C has `fatoora_xml_validate_zatca_with_previous_invoice_hash`, and C++
  `Xml::validate_zatca_with_previous_invoice_hash`, with the hash and the time as arguments instead of JSON.
- The client setting `disable_sandbox_clearance`, in each language's spelling, as in Rust. For
  simulation and production it is an invalid-input error with the reason `sandbox_only`.
- `match_cleared_invoice` on a response and the class `ClearedInvoice`, as in Rust and in
  each language's spelling. The result is null if ZATCA accepted the invoice without
  returning it, and an error if a duplicate could not be read. Every problem with a cleared invoice is a `ClearedInvoiceError`
  (`ClearedInvoiceException` in C#, Kotlin, Java and Dart) with a `reason`, and a `field` if
  one differs. It extends the parse error that 0.8 gave. In C and C++ the details type
  `api_cleared_invoice` has both.
- The amount of a line with VAT, as in Rust: `gross_amount` in each language's spelling and
  decimal type, and null if the line leaves it out. In Python it is a field of a line that
  is read from an invoice, and no argument.
- `signer_certificate` on a cleared invoice and `public_key_spki_der` on a certificate, as in
  Rust and in each language's spelling.
- Signing at a time that you give, as in Rust: `sign_at`, `sign_xml_at` and `begin_signing_at`
  in each language's spelling, and `begin_signing_xml_at` in Python. The time is an aware
  `datetime` or RFC 3339 text in Python, a `Date` or RFC 3339 text in JavaScript, a
  `DateTimeOffset` in C#, an `OffsetDateTime` in Kotlin and Java, a `DateTime` in Dart, and
  RFC 3339 text in C and C++. The certificate is checked at the exact time, and the invoice
  states whole seconds.
- `report_standard_invoice` and `prepare_report_standard_invoice`, as in Rust and in each
  language's spelling, for when ZATCA has disabled clearance. The clearance then fails with a
  `ClearanceDisabledError` (`ClearanceDisabledException` in C#, Kotlin, Java and Dart), which
  extends the API error that 0.8 gave. In C and C++ `is_clearance_disabled` on the error says
  so. The details type is `api_clearance_disabled`. A browser hides the HTTP 303 of ZATCA.
- The C# package has its documentation file, so editors show the summaries.
- The client settings of Rust. C# has `ZatcaClientOptions` for `ZatcaClient.Create`,
  Kotlin has named arguments of `ZatcaClient.create`, and Java, C and C++ have a
  `ZatcaClientBuilder`. In Python `ZatcaClient` and `AsyncZatcaClient` have the
  arguments `connect_timeout`, `max_response_bytes`, `endpoint` and `proxy`. Dart has
  `connectTimeout`, `maxResponseBytes` and `endpoint`, and JavaScript `timeoutMs`,
  `maxResponseBytes` and `endpoint`.
- `send` on the client, `HttpResponse` (`ZatcaHttpResponse` in C#, Kotlin, Java and
  Dart, whose frameworks have an `HttpResponse`) and `decode_response` on the prepared requests, as in
  Rust. In C and C++ there is one `send` function for each kind of request, such as
  `fatoora_zatca_client_send_invoice_request`, and Kotlin has `sendAsync` too.
- Python has prepared requests: `prepare_report_simplified_invoice` and the others, on both
  clients. In JavaScript they are on the ordinary `ZatcaClient`, no longer only in
  `fatoority/raw`.
- You can make an `HttpResponse` (`ZatcaHttpResponse` in C#, Kotlin, Java and Dart) from the status, headers and
  body that your own HTTP client received, and pass it to `decode_response`. Then the error has `retry_after`,
  which `decode(status, body)` cannot know. It also helps in tests.
- `Csr` has `from_pem`, as in Rust and in each language's spelling.
- Every error has the HTTP status, `is_transient`, `is_unsent` and `retry_after`, in each
  language's spelling. JavaScript and Dart cannot tell whether a failed request had a
  connection, so there `isUnsent` is false for it.
- `should_resend_to_confirm` on every error and on the response, in each language's spelling
  and as in Rust, and `resend_to_confirm` in the error details.
- The error details have `unsent`, and `retry_after_seconds` if the server asked to wait.
  `api_unauthorized` and `api_server` have `http_status`, and `client_state` has a `reason`.
- The error details types `client_config` and `api_response_too_large`.
- `compute_invoice_hash`, in each language's spelling, with the same meaning as in
  Rust. It is a method everywhere.
- Dart: `SignedInvoice.invoiceHash`, the name that the other languages already use
  for the hash stored in the signed XML.
- Compliance and production credentials have `certificate`, and `Certificate` has
  `from_binary_security_token`, in each language's naming. A token in another form is an
  invalid-input error of the type `binary_security_token`.
- `Certificate` has `public_key`, and `PublicKey` has `to_spki_der`, `to_spki_pem` and
  `to_sec1`, in each language's naming. The public key of a signed invoice is still Base64
  DER text.
- `ChainPosition`, a builder setter for it, and `ensure_chain_position` on finalized
  and signed invoices, as in Rust and in each language's spelling. In Python,
  `InvoiceBuilder` also takes `chain_position=`.
- `validate_for_issuance` on `SignedInvoice`, in each language's spelling, with the
  `LocallyValidatedInvoice` it returns. The time is optional and is now by default. A failure
  is an `IssuanceValidationError` (`IssuanceValidationException` in C#, Kotlin, Java and Dart),
  a validation error with the typed `findings` and `report`. In C it has the details type
  `issuance_validation`. Findings have two new layers, for the invoice counter and the
  certificate. The result and the error have the same `report`, an `IssuanceReport` to store,
  with the outcome of the whole run, the report of the ZATCA profile and the findings that
  the profile does not have.
- `InvoiceOperation`, and a decoder for a stored response on `ValidationResponse`,
  `ComplianceCsid` and `ProductionCsid`, such as `ValidationResponse.decodeResponse`. It takes
  the operation or the environment, and the `HttpResponse`.
  The one for a renewal is on `RenewalOutcome`, and is `decode_renewal_response` in
  Python and `decodeRenewalResponse` in JavaScript.
- A prepared request has the `operation` or `env` to store with its response
  (`environment` in Dart).
- `to_submission_json` and `from_submission_json` on `SignedInvoice`, as in Rust and in each
  language's spelling, with the error details type `submission_json`.
- A signing key and a CSR give their public key (`public_key` in each language's
  spelling), and a CSR can be verified (`verify`): it fails with an invalid-input error
  of the type `csr_signature` if the request is not signed by its own key. Reading a CSR
  does not check that. Use them to see that a saved request and a saved key belong
  together, before a one-time password is used.

#### Deprecated

- `hash` and `hash_xml` (`Xml.hash`, or `fatoora_xml_hash` in C), and `signedHash`
  in Dart, for the names above. Python gives a `DeprecationWarning`, C#, Kotlin,
  Java and Dart warn at compile time, and TypeScript editors mark them. C and C++
  only have a comment.
- The lengths and the methods with an index that the new lists replace, such as `WarningLen` and
  `WarningMessage(i)`, in C#, Kotlin, Java and JavaScript. They still work and are removed in a
  later release. In C and C++ they stay.
- `decode(status, body)` on the prepared requests, for `decode_response` in each language's
  spelling, as in Rust. Python has only `decode_response`.
- Python: `add_seller_identifier` and `add_buyer_identifier`, with a `DeprecationWarning`.
  Give the party its identifiers: `Party(..., identifiers=(...))`. In the other languages
  the setters take plain arguments, and these methods stay.
- The VAT category of an invoice, as in Rust: `set_vat_category` on the invoice builder has no effect
  and is no longer needed, and `vat_category` on the invoice data is the category of the first line. Read
  the VAT breakdown of the totals. In Python this includes `vat_category=` of `InvoiceBuilder`. The VAT
  category of a line is not deprecated.

#### Fixed

- Setting a seller or buyer replaces the one before it with its identifiers, in every
  language. An identifier from `add_seller_identifier` or `add_buyer_identifier` stayed on
  the invoice when the party was replaced. In Python, where a `Party` can have several
  identifiers, `set_seller(a).set_seller(b)` gave seller `b` the second identifier of `a`,
  and setting the same `Party` twice repeated its identifiers.
- An invoice that is too large to sign or to write as XML gives an invalid-input error of the
  new details type `invoice_too_large`, with the `limit` that it is above and its `max`.
  Above about 2,000 lines it was an XML error that said "nodes limit reached". The limits
  themselves are the same.
- The Dart documentation said that `SignedInvoice.fromXml` does not verify the
  signature. It does, like every other language.
- C++17: an empty `{}` for bytes had the largest possible length, which aborted the program.
- C#: a number that is not in the enum, such as `(ZatcaEnvironment)9`, throws an
  `ArgumentOutOfRangeException` in every method. It reached the native library, which
  treated it as another value, such as production.
- JavaScript: decoding throws for a status that is not an integer from 0 to 65535. It
  was cut to 16 bits, so 65736 was read as 200. Methods that take bytes throw a
  `TypeError` for an `ArrayBuffer`, which was read as empty.

### CLI and C/C++ archives

#### Added

- `fatoora cert-info --credentials credentials.json --format pem` saves the certificate in
  ZATCA's answer to a request for credentials, without `jq`, `base64` and `fold`. It never
  prints the token or the secret. `--format pem` also works with `--cert`.
- Signed build provenance for the archives on the GitHub release. Check a
  download with `gh attestation verify FILE --repo mqqz/fatoority`.

#### Fixed

- The release archives have the example `examples/c/external_signing.c`, for a key in an HSM or KMS.

#### Security

- `fatoora csr --private-key` writes a file that only its owner can read. It had the default
  permissions, so other users of the computer could often read the key. A file that exists gets
  the new permissions too. On Windows, the file has the permissions of its folder, as before.
  For a key that an earlier version wrote, run `chmod 600 key.pem`.

### Python (`fatoority` on PyPI)

#### Added

- Wheels for CPython 3.14.

#### Fixed

- Building from source with `CARGO_TARGET_DIR` set packages the library that was just built. The
  build failed, or packaged an older library from `target/release`.

### JavaScript / TypeScript (`fatoority` on npm)

#### Added

- `package.json` has a top-level `types` field, for tools that do not read the
  types from `exports`.
- Signed build provenance, shown on the package's npm page.

#### Fixed

- `setInvoiceCounter` throws a `RangeError` for a counter below 0 or above 2^64 - 1.
  It used to wrap around, so `-1n` became 18446744073709551615 in the invoice.
- `InvoiceData.invoiceCounter` is no longer negative for a counter of 2^63 or more.
- Passing `null`, `undefined` or an object of the wrong class throws a `TypeError` that
  names the argument. It used to throw `ReferenceError: typeError is not defined`.
- `Xml.validateZatca` throws a `TypeError` if you pass a `Date` in place of the options. It
  used to ignore it and check against the current time.
- `Xml.validateZatca` throws a `TypeError` if `evaluatedAt` is not a `Date`, a string, `null` or
  `undefined`, and a `RangeError` for an invalid `Date` from another realm, such as an iframe. For
  `NaN` and such a `Date` it used to check against the current time. Other numbers, booleans and
  objects were an `InvalidInputError`.

#### Changed

- The first schema check takes about 0.17 seconds instead of 0.4. The WASM file is
  larger: 3.98 MB instead of 3.89 MB, or 1.70 MB instead of 1.65 MB with gzip.
- The `license` field is `MIT OR Apache-2.0`, which covers the project's own
  code. The rules derived from ZATCA's SDK keep their own terms, as before; see
  `THIRD_PARTY_NOTICES.md` in the package.
- Declarations no longer let one class stand in for another with the same shape.
  Passing a `ComplianceCsid` as a `ProductionCsid`, one enum as another, or an
  arbitrary value as a `PublicKey` is now a compile error. Code that passes
  look-alike objects, such as test doubles, needs a cast. Runtime behavior is
  unchanged.
- An enum's `.value` has its string-literal union type, such as
  `VatCategoryValue`, instead of `string`. The unions are also exported from
  `fatoority/raw`.

### Dart / Flutter (`fatoority` on pub.dev)

#### Changed

- The package's `LICENSE` has only the MIT and Apache 2.0 licenses, so pub.dev
  recognizes them. The third-party notices moved to `NOTICES`, which Flutter's
  license page shows instead.

## [0.8.0] - 2026-12-24

Keys can now stay in an HSM, cloud KMS or other external signer: invoices, invoice
XML and CSRs are signed in two steps, in Rust, the CLI and every binding. This
release also adds the first Dart and Flutter package, certificate inspection, a
duplicate outcome for invoices ZATCA already accepted, and a flag for errors that
are safe to resend. It has breaking changes; upgrade language packages and native
libraries together.

Migration guide with before-and-after code for each language:
[0.7 to 0.8](https://docs.fatoority.com/guides/migrate-0.8/).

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
