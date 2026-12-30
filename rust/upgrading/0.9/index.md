# Upgrade from 0.8 to 0.9

Source: https://docs.fatoority.com/rust/upgrading/0.9/

```toml
[dependencies]
fatoora-core = "0.9.0"
```

## What you must change

Follow the rows that fit your code. "Silent" means that the program still runs, but does something else.

| If you… | Do this | How you notice |
| --- | --- | --- |
| Report or clear invoices | [Leave out the `ClearanceMode`](https://docs.fatoority.com/rust/upgrading/0.9/#clearance-mode) | It does not compile |
| Renew production credentials | [Handle two outcomes](https://docs.fatoority.com/rust/upgrading/0.9/#renewal) | It does not compile |
| Set `FATOORA_ZATCA_BASE_URL` | [Set the address in your code](https://docs.fatoority.com/rust/upgrading/0.9/#base-url) | Creating a client fails |
| Need more than 60 seconds or 16 MiB for a request | [Set your own limits](https://docs.fatoority.com/rust/upgrading/0.9/#limits) | `ErrorKind::Network` |
| Catch errors when you ask for credentials | [Check the HTTP status](https://docs.fatoority.com/rust/upgrading/0.9/#request-errors) | Silent: another error |
| Look at the kind, type or text of an error | [Compare with the table](https://docs.fatoority.com/rust/upgrading/0.9/#changed-errors) | Silent |
| Compare the `InvoiceField` of a validation error | [Check its new name](https://docs.fatoority.com/rust/upgrading/0.9/#error-fields) | Silent |
| Ask for messages in a language other than English or Arabic | [Pass no language](https://docs.fatoority.com/rust/upgrading/0.9/#message-language) | `ErrorKind::InvalidInput` |
| Create a CSR | [Check the formats](https://docs.fatoority.com/rust/upgrading/0.9/#csr-properties) | An error for the property |
| Give an invoice its issue time, or read it | [Expect Riyadh time](https://docs.fatoority.com/rust/upgrading/0.9/#riyadh-issue-time) | Silent |
| Pass a date such as `2026-3-1`, or the time `23:59:60` | Write `2026-03-01`, without a leap second | An error, also in XML |
| Compare signed XML with a saved copy | [Sign at a fixed time](https://docs.fatoority.com/rust/upgrading/0.9/#signing-time) | Silent: each signing differs |
| Add an identifier to a seller or buyer | [Set the party first](https://docs.fatoority.com/rust/upgrading/0.9/#party-identifiers) | An error, or silent if you replace the party |
| Put a reason or notes on a credit or debit note | [Check its notes](https://docs.fatoority.com/rust/upgrading/0.9/#payment-instruction) | Silent |
| Supply VAT amounts yourself | [Check them](https://docs.fatoority.com/rust/upgrading/0.9/#vat-amounts) | An error when you build |
| Pass on text from a form or a scanner | [Remove what is blank or unreadable](https://docs.fatoority.com/rust/upgrading/0.9/#unreadable-text) | An error when you build |
| Read the VAT category of an invoice | Read its [VAT breakdown](https://docs.fatoority.com/rust/guides/invoice-recipes/#vat-breakdown) | Silent: you get the category of the first line |
| Validate documents from other software | [Expect a few more errors](https://docs.fatoority.com/rust/upgrading/0.9/#schema-check) | Another result |
| Use `chrono` with fatoority | [Convert to `Timestamp`](https://docs.fatoority.com/rust/upgrading/0.9/#timestamp) | It does not compile |
| Save credentials or invoice data with `serde` | [Convert them](https://docs.fatoority.com/rust/upgrading/0.9/#saved-credentials) | Silent, or an error when you load them |
| Ignore a response or a report | [Check it](https://docs.fatoority.com/rust/upgrading/0.9/#must-use) | A compiler warning |
| Use one of the [other changed names](https://docs.fatoority.com/rust/upgrading/0.9/#removed) | Follow the table | It does not compile |

## Before you deploy

**Did you renew credentials with 0.8?** In simulation and production you probably got *compliance* credentials, which cannot
report or clear invoices. 0.8 called them production credentials. Create them again as what they are, from the token,
secret and request ID that you stored:

```rust
let compliance = ComplianceCsid::new(environment, request_id, token, secret);
```

Then check your sample invoices with them and get the production credentials, before or after you upgrade. Your old
production credentials work until they expire.

**Did you log errors about credentials?** Messages of 0.8 could have the token and the secret of an unexpected response. If
you logged one, treat those credentials as leaked. 0.9 never shows them.

**Is there an old firewall or proxy?** The first TLS message is now about 1.5 KB, because it offers post-quantum
keys. A few old devices cannot handle that, so try one request from your production network first.

## Requests to ZATCA

### Reporting and clearing without a mode

The call decides what ZATCA's `Clearance-Status` header says. With the modes below your requests stay
the same. The calls that start with `prepare_` changed too:

```rust
// 0.8
client.report_simplified_invoice(&invoice, &credentials, ClearanceMode::Disabled, None).await?;
client.clear_standard_invoice(&invoice, &credentials, ClearanceMode::Enabled, None).await?;
// 0.9
client.report_simplified_invoice(&invoice, &credentials, None).await?;
client.clear_standard_invoice(&invoice, &credentials, None).await?;
```

If you cleared with the mode *disabled* to try that case in the sandbox, use `ZatcaClient::builder(environment).disable_sandbox_clearance()`
for the client. In simulation and production it is an error.

### Renewing credentials

A renewal now says which kind of credentials you got:

```rust
// 0.8
let credentials = client.renew_csid(&current, &csr, otp, None).await?;
// 0.9
let credentials = match client.renew_csid(&current, &csr, otp, None).await? {
    RenewalOutcome::Renewed(credentials) => credentials,
    RenewalOutcome::ComplianceRequired(compliance) => {
        // Check your sample invoices with `compliance` first.
        client.request_production_csid(&compliance).await?
    }
};
```

`prepare_renew_csid` now returns a `RenewalRequest`, which decodes to the outcome.
See [the whole renewal](https://docs.fatoority.com/rust/reference/credentials/#renewal), with the sample invoices.

### Your own test server

`FATOORA_ZATCA_BASE_URL` no longer changes the address, because a forgotten variable could send your credentials to
another server. While it is set, a client without an endpoint is an error. Remove it:

```rust
// 0.8, with FATOORA_ZATCA_BASE_URL=http://localhost:8080
let client = ZatcaClient::new(Config::new(Environment::NonProduction))?;
// 0.9
let client = ZatcaClient::builder(Environment::NonProduction)
    .endpoint("http://localhost:8080")
    .build()?;
```

A production client only takes an `https` address, or `http` to the same machine.

### Limits you now have

A request now ends after 60 seconds, a connection attempt after 10 seconds, and a response can have at most 16 MiB. A timeout that you set yourself stays.
Change them in the [client settings](https://docs.fatoority.com/rust/reference/api-client/#client-settings): a timeout can be
days long, but not endless. After a timeout ZATCA may still have the invoice, so [send the same signed XML again](https://docs.fatoority.com/rust/reference/send-again/).

The client no longer repeats a request that the server refused at the HTTP/2 level, and never uses the system proxy for
plain `http` addresses.

### The language of ZATCA's messages

Pass `en`, `ar` or nothing. `ar-SA` and `AR` work too: they silently gave you English. So did every other language,
which is now an error before anything is sent. If you pass on the language of your user, map it first.

## Errors

### A refused request for credentials

A wrong OTP was a parse error, with the status only in its text. Now it is `ErrorKind::Api` with the HTTP status, and
HTTP 401 is `ErrorKind::Unauthorized`. ZATCA's reason, such as `Invalid-OTP`, is in
`HttpResponseError::body()`:

```rust
match client.request_compliance_csid(&csr, otp).await {
    // 0.8
    Err(ZatcaError::InvalidResponse(text)) if text.contains("400") => ask_for_a_new_otp(),
    // 0.9
    Err(error) if error.http_status() == Some(400) => ask_for_a_new_otp(),
    // ...
}
```

**ZATCA takes an OTP only once.** If such a request failed, get a new OTP. 0.8 said that you can send it again.

### Other changed errors

| When | 0.8 | 0.9 |
| --- | --- | --- |
| No complete response to a request with an OTP | `NetworkError`, `ResponseRead` or `ResponseTooLarge`, transient | `CredentialsResponseLost`, not transient. HTTP 429 and 5xx are not transient here either. |
| A renewal response that is not clear | Accepted if it had credentials | `RenewalResponse` |
| A successful response for credentials that cannot be used | `InvalidResponse` | `ResponseDecode` |
| A response that stops in the middle, for credentials | `NetworkError` | `ResponseRead`, with the status |
| An error status of an invoice request whose body breaks off | `ResponseRead` | The error of the status. HTTP 303, 400 and 409 stay `ResponseRead`. |
| A successful response that is not UTF-8 | `ResponseDecode`, `InvalidResponse`, or accepted with replaced characters | `ResponseEncoding` |
| No connection | `NetworkError` | `ConnectFailed` |
| The CSR cannot be encoded | `InvalidResponse` | `Http` |
| The request does not fit, such as credentials of another environment | `ClientState(text)`, kind `Internal` | `ClientState(ClientStateProblem)`, kind `InvalidInput` |
| ZATCA says that clearance is disabled | `Response` | `ClearanceDisabled` |
| The timeout is zero | `InvalidTimeout` | `ClientConfig(ClientConfigProblem::InvalidTimeout)` |
| The cleared invoice cannot be read | `ClearedInvoice { message, .. }` | `ClearedInvoice { problem, .. }`, always of the kind `Parse` |
| The body of a clearance duplicate cannot be read | `cleared_invoice_xml()` is `None` | The same error |
| `HttpResponseError::validation_response()` for HTTP 400 with `REPORTED` | Accepted | Unknown. Only a 2xx status can be accepted. |
| A CSR cannot be read | `CsrError::DerEncode`, kind `Crypto` | `CsrError::Decode`, kind `InvalidInput` |
| A signed invoice was changed | `ParseError::Qr`, with the code in the text | `ParseError::Integrity(finding)`, with `finding.code` |
| That check cannot run, because of a relative namespace for example | `ParseError::Qr` | `ParseError::XmlParse`, kind `Xml` |
| An invoice is too large to sign or hash | `SigningError::Xml` or `SigningError` | `SigningError::TooLarge`, kind `InvalidInput` |
| XML of an invoice without lines | `MissingField("VatCategory")` | `MissingField("InvoiceLine")` |

The first rows are variants of `ZatcaError`. The `type` in `details_json()` changed in the same way: `invalid_timeout`
is now `client_config` with a `reason`.

To see whether to send an invoice again, ask for both `error.should_resend_to_confirm()` and `error.is_transient()`.
`transient` alone misses a successful response that cannot be read. A cleared invoice in the error
details is now `<redacted>`, and `Debug` of invoices, responses and HTTP errors leaves their content out. Do not compare the text of messages, because some of it changed too.

### The field that an error names

`InvoiceField` now names the value to correct. These changed:

**The old and the new names**

| Problem | 0.8 | 0.9 |
| --- | --- | --- |
| Blank line ID | `LineItemDescription` | `LineItemId` |
| Negative quantity | `LineItemUnitPrice` | `LineItemQuantity` |
| VAT rate of a line | `LineItemUnitPrice` | `LineItemVatRate` |
| Gross price, price discount or base quantity | `LineItemUnitPrice` | `LineItemGrossPrice`, `LineItemPriceDiscount`, `LineItemPriceBaseQuantity` |
| Blank unit of the base quantity | `LineItemUnitCode` | `LineItemPriceBaseQuantityUnitCode` |
| Line amount with VAT | `LineItemTotalAmount` | `LineItemGrossAmount` |
| Allowance or charge of a line | `InvoiceLevelDiscount` | `LineItemAllowance`, `LineItemCharge` |
| Charge of the document | Sometimes `InvoiceLevelDiscount` | `InvoiceLevelCharge` |
| Prepaid or rounding amount | `InvoiceLevelCharge` or `InvoiceLevelDiscount` | `PrepaidAmount`, `PayableRoundingAmount` |
| VAT in the tax currency | `InvoiceLevelCharge` or `Currency` | `TaxCurrencyAmount` |
| VAT breakdown | `VatCategory` | `VatBreakdownRate`, `VatBreakdownTaxableAmount`, `VatBreakdownTaxAmount` |
| Two exemption reasons for one VAT rate | `VatCategory` | `TaxExemption` |
| Amounts on a prepayment line that must be zero | `LineItemTotalAmount` | The field that is not zero |

A base quantity of zero or less is now a validation error, `OutOfRange`, instead of `InvoiceError::Decimal`. A missing one that has a unit, and a reason without payment
means, are `Missing`.

## CSR properties

The library now checks the formats of ZATCA's guideline, also in a properties file. Until now ZATCA refused such a
CSR, and the OTP was gone.

- **VAT number**: 15 digits that start and end with 3
- **Serial number**: `1-…|2-…|3-…`, with something in each part
- **Invoice type**: a `1` as the first or second digit
- **Unit name**: the 10-digit TIN of the member, if the 11th digit of the VAT number is 1 (a VAT group)

The error is `CsrError::Validation` and names the `field`. See [all properties](https://docs.fatoority.com/rust/reference/csr/#properties).

## Dates and times

### Issue time

An invoice now states Riyadh time. 0.8 wrote UTC, which has the date of the day before between 00:00 and 03:00 in
Riyadh. That can put a sale into the wrong VAT period.

- **Writing**: `issue_datetime` takes an `IssueTimestamp`, and `Timestamp::now().into()` gives you Riyadh time. Text with a `Z`
  still stays in UTC, and text without it is now Riyadh time. Calls with `.parse()?` compile as before.
- **Reading**: `data.issue_datetime()` has the offset of the invoice, also as text. For UTC, use
  `.timestamp().to_utc_string()` instead of `.as_str()`. `==` compares the clock too, so compare `.timestamp()` for the moment.
- **The ZATCA check** reads the dates of an invoice in Riyadh time. If you check again at a moment from an old report,
  `BR-KSA-04` and `BR-KSA-98` can differ. The time in the report ends in `+03:00`.
- **Signed invoices**: a time without an offset in the QR code is Riyadh time too. If it is three hours off, you get
  `QR_TIMESTAMP`. fatoority 0.8 and ZATCA's SDK never write that.

### Signing time

A signature now states when you signed, and 0.8 used the issue time. So signing the same invoice twice no longer gives the same
XML, but the invoice hash stays the same. For a test, use `FinalizedInvoice::sign_at`.

## Building an invoice

### Identifiers of a party

`seller_identifier` now adds to the seller that is set at that moment, so set the party first. Otherwise `build` fails. Another seller
starts without the identifiers of the one before; in 0.8 they moved to it. The same goes for buyers.

### Notes on credit and debit notes

The reason is now the first note of **every** payment means of a credit or debit note, and the notes of the payment
follow. So some invoices gain a note, and none loses one. In 0.8 only the first payment means had the reason, so a second one
without a note failed `BR-KSA-17`, and a reason that you set after the notes deleted them. A payment means that you copy from
another invoice keeps its old reason, behind the new one.

To state another reason on one payment means,
do not call `payment_instruction`, and add a note to every payment means with `with_instruction_note`.
Other invoices only change if you called `payment_instruction` after you added a payment means that has notes.

### VAT amounts

- **A line that is zero-rated, exempt or out of scope** has a VAT amount of zero. Leave it out, or correct the
  category. The error is `Mismatch` for `LineItemVatAmount`.
- **A line for an advance payment** has a VAT that fits its rate. It can differ by 1.00 or by 1% of the
  amount before VAT, whichever is more, but by at most 100.00. The error is `Mismatch` for `VatBreakdownTaxAmount`.
- **One line or more sells something.** ZATCA refuses an invoice that only deducts advance payments.

You can still read invoices that break the first two. A line that you read and add to another invoice only has to meet the second.
### Text

- **Blank IDs** are `Empty`: do not set the purchase order, the contract, or the identifier of a party or an item then. A blank
  seller name is an error too.
- **Characters that XML cannot have**, such as U+001D from a barcode scanner, are `InvalidFormat`.
- **Spaces around IDs, their schemes, unit codes and payment codes** are removed. If you store such an ID yourself, store it without them.

0.8 failed later, or signed an invoice that could not be read again.

## Validating documents from other software

Ordinary invoices do not have these. The checks now refuse:

- a currency code with a character such as `|` or `.`, as in `USD|SAR`
- a no-break space, or another space that XML does not know, between two elements
- the time `24:00:00` with a very small fraction
- `xmlns:p=""`, a reference such as `&#xD800;`, and a processing instruction named `XML` or with a colon in its name. These are
  XML errors, and some also stop reading and signing.
- XML above the [new limits](https://docs.fatoority.com/rust/reference/invoice-validation/#limits), such as 256 attributes on one element

The schema check now accepts Base64 that is wrapped in lines, and stops after 1,000 errors.

## Dates and times without `chrono`

`fatoora_core::Timestamp` replaces the `DateTime` of `chrono` and `InvoiceTimestamp`. Remove the feature `chrono`
in `Cargo.toml`.

| 0.8 | 0.9 |
| --- | --- |
| `Utc::now().into()` for `issue_datetime` | `Timestamp::now().into()` |
| `evaluated_at: Some(Utc::now().into())` | `evaluated_at: Some(Timestamp::now())` |
| `certificate.not_after().to_rfc3339()` | `certificate.not_after().to_string()`, now in Riyadh time |
| `signing_time().as_str()` | `signing_time().to_utc_string()` |
| `sold_at.into()`, a `DateTime` | `Timestamp::try_from(SystemTime::from(sold_at))?.into()` |
| `delivered_on.into()`, a `NaiveDate` | `delivered_on.to_string().parse()?` |

`DateTime::<Utc>::from(SystemTime::from(timestamp))` converts back. For the `time` and `jiff` crates, see
[dates and times](https://docs.fatoority.com/rust/reference/package/#dates-and-times). fatoority no longer depends on `chrono`, so remove an exception for
RUSTSEC-2026-0543 that you only had for it.

## Data that you saved

**Credentials** now have a `kind`, `"compliance"` or `"production"`, and load only as that. Those of 0.8 have none:

- **From a renewal with 0.8** in simulation or production: load them as `ComplianceCsid`, [because that is what they are](https://docs.fatoority.com/rust/upgrading/0.9/#before-you-deploy). If you save them as
  `ProductionCsid`, no later check finds the mistake.
- **In JSON**: they load as the type that you ask for. Save them again to add the kind.
- **In `bincode`, `postcard` and similar formats**: they do not load. Convert each record once:

```rust
let old: LegacyCsidCredentials = bincode::deserialize(&saved)?;
let credentials: ProductionCsid = old.into_production(); // or `into_compliance()`
```

Do not use `LegacyCsidCredentials` as a fallback when a record does not load. It also reads new records, without their
kind. Keep track of what you converted. If the credentials are a field of your own type, load that with a copy of the type that has
`LegacyCsidCredentials` in this field.

**`InvoiceData`** of 0.7 and 0.8 still loads. Data of 0.6 or earlier can fail, if it has a discount or charge
without an entry in `adjustments`, or with `charge` instead of `kind`. Load it with 0.8 and save it again, or read the
invoice from its XML. JSON that you wrote yourself needs every field that is not optional, and an issue date and time that
fit the moment.

`evaluated_at` in saved `ZatcaValidationOptions` is written in Riyadh time.

## Results that you ignore

`ValidationResponse`, `ZatcaValidationReport` and `ValidationReport` are `#[must_use]`. `report_simplified_invoice(..).await?;`
drops a rejection, so it now gives a warning, or an error with `#![deny(warnings)]`. Call `ensure_accepted()`,
`is_valid()` or `has_errors()`, or write `let _ =` if you mean it.

## Other changed names

| 0.8 | 0.9 |
| --- | --- |
| `ZatcaClient::new(Default::default())` | `ZatcaClient::new(Config::default())`. It takes an `Environment` too, so Rust needs the type. |
| `MessageList` from `info_messages()` | A slice, like `warning_messages()` |
| `DocumentAdjustment::from(entry)` | `builder.adjustment(entry)`. The old way could turn a charge into a discount. |
| `XmlFormat::default()` | `XmlFormat::Compact` for the same XML. That is not the XML that `sign` signs. |
| `invoice::QrPayload` | Removed. Read the code with `SignedInvoice::qr_code`. |
| `invoice_type.clone()` | `InvoiceType` is `Copy`. Clippy points to the calls. |
| `InvoiceField` as a number, or in sorted order | Both changed, because it has new variants. |

`to_xml` now refuses an invoice with more than 100,000 elements, which could not be read again.

## Deprecated names

They still work, with a compiler warning. A later release will remove them. Values and invoices stay the same.

| 0.8 | 0.9 |
| --- | --- |
| `invoice.hash()` | `invoice.compute_invoice_hash()` |
| `invoice::hash_xml(xml)` | `invoice::compute_invoice_hash(xml)` |
| `builder.vat_category(...)` on the invoice builder | Remove it. It has no effect, because every line has its own category. |
| `invoice.data().vat_category()` | `invoice.totals().vat_breakdown()` |
| `request.decode(status, &body)` | `request.decode_response(&HttpResponse::new(status, headers, body))` |
| `parse_signed_invoice_xml`, `parse_finalized_invoice_xml` | `SignedInvoice::from_xml`, `FinalizedInvoice::from_xml` |
| The same with `_file` | `from_file` |
| `builder.seller(seller).seller_identifier(id)`, and the same for buyers | `builder.seller(seller.identifier(id))` |
| `seller_identifiers(ids)`, `buyer_identifiers(ids)` | `builder.seller(ids.into_iter().fold(seller, Party::identifier))` |
| `LineItem::from_totals`, `LineItem::try_from_parts` | `LineItem::builder()`, which names each value. `LineItem::new` stays. |

For the next invoice you need no calculation: `signed.invoice_hash()` is [the stored hash](https://docs.fatoority.com/rust/reference/invoice-hash/).

## New in 0.9

- [A strict check](https://docs.fatoority.com/rust/reference/invoice-validation/#issuance) before you send: `validate_for_issuance`
- [Chain positions](https://docs.fatoority.com/rust/reference/invoice-model/#chain-position), the counter and previous hash in one value
- [The certificate in the credentials](https://docs.fatoority.com/rust/guides/api/#use-the-certificate), without decoding the `binarySecurityToken`
- [A check of the cleared invoice](https://docs.fatoority.com/rust/reference/cleared-invoices/): `match_cleared_invoice`
- [Reports of standard invoices](https://docs.fatoority.com/rust/reference/clearance-disabled/) while clearance is disabled
- [What happened to a request](https://docs.fatoority.com/rust/reference/send-again/), and how long to wait
- [ZATCA's response as it came](https://docs.fatoority.com/rust/reference/stored-responses/#send), to [decode later](https://docs.fatoority.com/rust/reference/stored-responses/)
- [The JSON for ZATCA](https://docs.fatoority.com/rust/reference/xml/#submission-json), for your own HTTP code: `to_submission_json`
- [Lines for advance payments](https://docs.fatoority.com/rust/guides/invoice-recipes/#deduct-a-prepayment), with a prepaid amount that adds itself up
- [A saved CSR and key](https://docs.fatoority.com/rust/reference/csr/#saved-csr): see that they belong together
