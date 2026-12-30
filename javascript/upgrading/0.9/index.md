# Upgrade from 0.8 to 0.9

Source: https://docs.fatoority.com/javascript/upgrading/0.9/

```sh
npm install fatoority@0.9.0
```

## What you must change

Follow the rows that fit your code. "Silent" means that the program still runs, but does something else.

| If you… | Do this | How you notice |
| --- | --- | --- |
| Report or clear invoices | [Leave out the `ClearanceMode`](https://docs.fatoority.com/javascript/upgrading/0.9/#clearance-mode) | `SyntaxError` for the import, or a type error in TypeScript |
| Renew production credentials | [Handle two outcomes](https://docs.fatoority.com/javascript/upgrading/0.9/#renewal) | An error, but only **after** ZATCA has renewed them |
| Need more than 60 seconds or 16 MiB for a request | [Set your own limits](https://docs.fatoority.com/javascript/upgrading/0.9/#limits) | `NetworkError` |
| Catch errors when you ask for credentials | [Check the HTTP status](https://docs.fatoority.com/javascript/upgrading/0.9/#request-errors) | Silent: another error |
| Look at the kind, type or text of an error | [Compare with the table](https://docs.fatoority.com/javascript/upgrading/0.9/#changed-errors) | Silent |
| Compare the `field` of a validation error | [Check its new name](https://docs.fatoority.com/javascript/upgrading/0.9/#error-fields) | Silent |
| Ask for messages in a language other than English or Arabic | [Pass no language](https://docs.fatoority.com/javascript/upgrading/0.9/#message-language) | `InvalidInputError` |
| Create a CSR | [Check the formats](https://docs.fatoority.com/javascript/upgrading/0.9/#csr-properties) | An error for the property |
| Give an invoice its issue time, or read it | [Expect Riyadh time](https://docs.fatoority.com/javascript/upgrading/0.9/#riyadh-issue-time) | Silent |
| Pass a date such as `2026-3-1`, or the time `23:59:60` | Write `2026-03-01`, without a leap second | An error, also in XML |
| Compare signed XML with a saved copy | [Sign at a fixed time](https://docs.fatoority.com/javascript/upgrading/0.9/#signing-time) | Silent: each signing differs |
| Add an identifier to a seller or buyer | [Set the party first](https://docs.fatoority.com/javascript/upgrading/0.9/#party-identifiers) | An error, or silent if you replace the party |
| Put a reason or notes on a credit or debit note | [Check its notes](https://docs.fatoority.com/javascript/upgrading/0.9/#payment-instruction) | Silent |
| Supply VAT amounts yourself | [Check them](https://docs.fatoority.com/javascript/upgrading/0.9/#vat-amounts) | An error when you build |
| Pass on text from a form or a scanner | [Remove what is blank or unreadable](https://docs.fatoority.com/javascript/upgrading/0.9/#unreadable-text) | An error when you build |
| Read the VAT category of an invoice | Read its [VAT breakdown](https://docs.fatoority.com/javascript/guides/invoice-recipes/#vat-breakdown) | Silent: you get the category of the first line |
| Validate documents from other software | [Expect a few more errors](https://docs.fatoority.com/javascript/upgrading/0.9/#schema-check) | Another result |
| Call `new` on a class that has a factory | [Call the factory](https://docs.fatoority.com/javascript/upgrading/0.9/#constructors) | `TypeError` |
| Pass look-alike objects in TypeScript, such as test doubles | [Add a cast](https://docs.fatoority.com/javascript/upgrading/0.9/#nominal-types) | It does not compile |

## Before you deploy

**Did you renew credentials with 0.8?** In simulation and production you probably got *compliance* credentials, which cannot
report or clear invoices. 0.8 called them production credentials. Create them again as what they are, from the token,
secret and request ID that you stored:

```javascript
const compliance = ComplianceCsid.create(environment, requestId, token, secret);
```

Then check your sample invoices with them and get the production credentials, before or after you upgrade. Your old
production credentials work until they expire.

**Did you log errors about credentials?** Messages of 0.8 could have the token and the secret of an unexpected response. If
you logged one, treat those credentials as leaked. 0.9 never shows them.

## Requests to ZATCA

### Reporting and clearing without a mode

The call decides what ZATCA's `Clearance-Status` header says. With the modes below your requests stay
the same. The calls that start with `prepare` changed too:

```javascript
// 0.8
await client.reportSimplifiedInvoice(invoice, credentials, ClearanceMode.Disabled, 'ar');
await client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled);
// 0.9
await client.reportSimplifiedInvoice(invoice, credentials, 'ar');
await client.clearStandardInvoice(invoice, credentials);
```

The language moves to the third place, and the options with the `signal` to the fourth.

If you cleared with the mode *disabled* to try that case in the sandbox, use `{ disableSandboxClearance: true }`
for the client. In simulation and production it is an error.

### Renewing credentials

A renewal now says which kind of credentials you got:

```javascript
// 0.8
const credentials = await client.renewCsid(current, csr, otp);
// 0.9
const outcome = await client.renewCsid(current, csr, otp);
let credentials;
if (outcome.kind === 'Renewed') {
  credentials = outcome.credentials;
} else {
  // Check your sample invoices with `outcome.credentials` first.
  credentials = await client.requestProductionCsid(outcome.credentials);
}
```

**Change this before you renew.** Old code only fails when it reads the credentials. The error still has the outcome, as
`error.outcome`, so you do not have to renew again.
`prepareRenewCsid` now returns a `RenewalRequest`, which decodes to the outcome as the class from `fatoority/raw`.
See [the whole renewal](https://docs.fatoority.com/javascript/reference/credentials/#renewal), with the sample invoices.

### Your own test server

You can now set the address, so you need no `fetch` of your own for that:

```javascript
// 0.8: only by rewriting the address in your own `fetch`
// 0.9
const client = new ZatcaClient(config, { endpoint: 'http://localhost:8080' });
```

A production client only takes an `https` address, or `http` to the same machine.

### Limits you now have

A request now ends after 60 seconds, and a response can have at most 16 MiB. `sendPrepared` has the same limits. An `AbortSignal` still works, but cannot give more time.
Change them in the [client settings](https://docs.fatoority.com/javascript/reference/api-client/#client-settings): a timeout can be
days long, but not endless. After a timeout ZATCA may still have the invoice, so [send the same signed XML again](https://docs.fatoority.com/javascript/reference/send-again/).

### The language of ZATCA's messages

Pass `en`, `ar` or nothing. `ar-SA` and `AR` work too: they silently gave you English. So did every other language,
which is now an error before anything is sent. If you pass on the language of your user, map it first.

## Errors

### A refused request for credentials

A wrong OTP was a parse error, with the status only in its text. Now it is `ApiError` with the HTTP status, and
HTTP 401 is `UnauthorizedError`. ZATCA's reason, such as `Invalid-OTP`, is in
`body` in the [error details](https://docs.fatoority.com/javascript/reference/errors/#details):

```javascript
try {
  credentials = await client.requestComplianceCsid(csr, otp);
} catch (error) {
  // 0.8
  if (error instanceof ParseError) askForANewOtp();
  // 0.9
  if (error.httpStatus === 400) askForANewOtp();
}
```

**ZATCA takes an OTP only once.** If such a request failed, get a new OTP. 0.8 said that you can send it again.

### Other changed errors

| When | 0.8 | 0.9, with the [`type` in the details](https://docs.fatoority.com/javascript/reference/errors/#details) |
| --- | --- | --- |
| No complete response to a request with an OTP | Transient `NetworkError` | `api_credentials_response_lost`, not transient. HTTP 429 and 5xx are not transient here either. |
| An error status of an invoice request whose body breaks off | `NetworkError` | The error of the status, such as `UnauthorizedError`. HTTP 303, 400 and 409 stay as they were. |
| A renewal response that is not clear | Accepted if it had credentials | `ParseError`, `api_renewal_response` |
| A successful response that is not UTF-8 | Often accepted, with replaced characters | `ParseError`, `api_response_encoding` |
| The request does not fit, such as credentials of another environment | `InternalError` | `InvalidInputError`, `client_state` with a `reason` |
| ZATCA says that clearance is disabled | `NetworkError` | `ApiError`, `api_clearance_disabled` |
| Another redirect, such as HTTP 303 | Transient `NetworkError` | `ApiError` with its status. A browser hides that, so there it is a `NetworkError` that is not transient. |
| The body of a clearance duplicate cannot be read | No cleared invoice | `ParseError` when you read it, `api_cleared_invoice` |
| A CSR cannot be read | `CryptoError`, `der_encode` | `InvalidInputError`, `csr_decode` |
| A signed invoice was changed | `InvalidInputError`, `qr_invalid_field` | The same, `invoice_integrity`, with the code in `findings` |
| That check cannot run, because of a relative namespace for example | `InvalidInputError` | `XmlError`, `xml_parse` |
| An invoice is too large to sign or hash | `XmlError` or `CryptoError` | `InvalidInputError`, `invoice_too_large` |
| XML of an invoice without lines | `VatCategory` in the details | `InvoiceLine` |

A response that stops in the middle now keeps its HTTP status.

To see whether to send an invoice again, ask for both `error.shouldResendToConfirm` and `error.isTransient`.
`transient` alone misses a successful response that cannot be read. A cleared invoice in the error
details is now `<redacted>`. Do not compare the text of messages, because some of it changed too.

### The field that an error names

`field` now names the value to correct. These changed:

**The old and the new names**

| Problem | 0.8 | 0.9 |
| --- | --- | --- |
| Blank line ID | `line_item_description` | `line_item_id` |
| Negative quantity | `line_item_unit_price` | `line_item_quantity` |
| VAT rate of a line | `line_item_unit_price` | `line_item_vat_rate` |
| Gross price, price discount or base quantity | `line_item_unit_price` | `line_item_gross_price`, `line_item_price_discount`, `line_item_price_base_quantity` |
| Blank unit of the base quantity | `line_item_unit_code` | `line_item_price_base_quantity_unit_code` |
| Line amount with VAT | `line_item_total_amount` | `line_item_gross_amount` |
| Allowance or charge of a line | `invoice_level_discount` | `line_item_allowance`, `line_item_charge` |
| Charge of the document | Sometimes `invoice_level_discount` | `invoice_level_charge` |
| Prepaid or rounding amount | `invoice_level_charge` or `invoice_level_discount` | `prepaid_amount`, `payable_rounding_amount` |
| VAT in the tax currency | `invoice_level_charge` or `currency` | `tax_currency_amount` |
| VAT breakdown | `vat_category` | `vat_breakdown_rate`, `vat_breakdown_taxable_amount`, `vat_breakdown_tax_amount` |
| Two exemption reasons for one VAT rate | `vat_category` | `tax_exemption` |
| Amounts on a prepayment line that must be zero | `line_item_total_amount` | The field that is not zero |

A base quantity of zero or less is now a validation error, `out_of_range`, instead of `decimal_out_of_range`. A missing one that has a unit, and a reason without payment
means, are `missing`.

## CSR properties

The library now checks the formats of ZATCA's guideline, also in a properties file. Until now ZATCA refused such a
CSR, and the OTP was gone.

- **VAT number**: 15 digits that start and end with 3
- **Serial number**: `1-…|2-…|3-…`, with something in each part
- **Invoice type**: a `1` as the first or second digit
- **Unit name**: the 10-digit TIN of the member, if the 11th digit of the VAT number is 1 (a VAT group)

The error is `ValidationError` of the type `csr_validation` and names the `field`. See [all properties](https://docs.fatoority.com/javascript/reference/csr/#properties).

## Dates and times

### Issue time

An invoice now states Riyadh time. 0.8 wrote UTC, which has the date of the day before between 00:00 and 03:00 in
Riyadh. That can put a sale into the wrong VAT period.

- **Writing**: pass a `Date` instead of text. Text with a `Z` still stays in UTC, and text without it is
  now Riyadh time.
- **Reading**: the text has the offset of the invoice, such as `2026-03-01T00:30:00+03:00`. That is 25 characters, not
  20, and it sorts differently, so parse it. Invoices in UTC still give a `Z`.
- **The ZATCA check** reads the dates of an invoice in Riyadh time. If you check again at a moment from an old report,
  `BR-KSA-04` and `BR-KSA-98` can differ. The time in the report ends in `+03:00`.
- **Signed invoices**: a time without an offset in the QR code is Riyadh time too. If it is three hours off, you get
  `QR_TIMESTAMP`. fatoority 0.8 and ZATCA's SDK never write that.

### Signing time

A signature now states when you signed, and 0.8 used the issue time. So signing the same invoice twice no longer gives the same
XML, but the invoice hash stays the same. For a test, use `signer.signAt`.

## Building an invoice

### Identifiers of a party

`addSellerIdentifier` now adds to the seller that is set at that moment, so set the party first. Otherwise the call is an error. Another seller
starts without the identifiers of the one before; in 0.8 they moved to it. The same goes for buyers.

### Notes on credit and debit notes

The reason is now the first note of **every** payment means of a credit or debit note, and the notes of the payment
follow. So some invoices gain a note, and none loses one. In 0.8 only the first payment means had the reason, so a second one
without a note failed `BR-KSA-17`, and a reason that you set after the notes deleted them. A payment means that you copy from
another invoice keeps its old reason, behind the new one.

To state another reason on one payment means,
create the builder without a reason, do not call `setPaymentInstruction`, and give every payment means its own notes.
`newWithReference` requires a reason, so add the original invoice with `addBillingReference`.
Other invoices only change if you called `setPaymentInstruction` after you added a payment means that has notes.

### VAT amounts

- **A line that is zero-rated, exempt or out of scope** has a VAT amount of zero. Leave it out, or correct the
  category. The error is `mismatch` for `line_item_vat_amount`.
- **A line for an advance payment** has a VAT that fits its rate. It can differ by 1.00 or by 1% of the
  amount before VAT, whichever is more, but by at most 100.00. The error is `mismatch` for `vat_breakdown_tax_amount`.
- **One line or more sells something.** ZATCA refuses an invoice that only deducts advance payments.

You can still read invoices that break the first two. A line that you read and add to another invoice only has to meet the second.
### Text

- **Blank IDs** are `empty`: do not set the purchase order, the contract, or the identifier of a party or an item then. A blank
  seller name is an error too.
- **Characters that XML cannot have**, such as U+001D from a barcode scanner, are `invalid_format`.
- **Spaces around IDs, their schemes, unit codes and payment codes** are removed. If you store such an ID yourself, store it without them.

0.8 failed later, or signed an invoice that could not be read again.

## Validating documents from other software

Ordinary invoices do not have these. The checks now refuse:

- a currency code with a character such as `|` or `.`, as in `USD|SAR`
- a no-break space, or another space that XML does not know, between two elements
- the time `24:00:00` with a very small fraction
- `xmlns:p=""`, a reference such as `&#xD800;`, and a processing instruction named `XML` or with a colon in its name. These are
  XML errors, and some also stop reading and signing.
- XML above the [new limits](https://docs.fatoority.com/javascript/reference/invoice-validation/#limits), such as 256 attributes on one element

The schema check now accepts Base64 that is wrapped in lines, and stops after 1,000 errors.

## JavaScript and TypeScript

### `new` on a class with a factory

`new SignedInvoice(xml)` gave you an empty object whose hash was `''`. Now it throws a `TypeError` that names the
factory, such as `SignedInvoice.fromXml(xml)`. `ZatcaClient`, `HttpResponse`, the enums and the errors keep their constructors.

### Look-alike objects

TypeScript let you pass a `ComplianceCsid` as a `ProductionCsid`, because both had the same shape. That is now a compile
error, and so is one enum in place of another. If a test passes an object of its own, cast it: `fake as unknown as SignedInvoice`.
Nothing changes when the program runs.

### Wrong arguments

These now throw instead of giving a wrong result: a counter outside 64 bits (`-1n` became a huge number), an `ArrayBuffer` in
place of a `Uint8Array` (read as empty), a `Date` in place of the options of `Xml.validateZatca`, and an `evaluatedAt` that
is not a time.

## Deprecated names

They still work, and your editor marks them. A later release will remove them. Values and invoices stay the same.

| 0.8 | 0.9 |
| --- | --- |
| `invoice.hash` | `invoice.computeInvoiceHash()` |
| `Xml.hash(xml)` | `Xml.computeInvoiceHash(xml)` |
| `builder.setVatCategory(...)` on the invoice builder | Remove it. It has no effect, because every line has its own category. |
| `data.vatCategory` | `totals.vatBreakdown()` |
| `request.decode(status, body)` | `request.decodeResponse(new HttpResponse(status, headers, body))` |
| `results.warningLen`, `results.warningMessage(i)` | `results.warnings()`, an array. Do not forget the parentheses: `errors.length` is always 1. |

For the next invoice you need no calculation: `signed.invoiceHash` is [the stored hash](https://docs.fatoority.com/javascript/reference/invoice-hash/).
Every other length and index has [a list](https://docs.fatoority.com/javascript/reference/invoice-model/#lists) too.

## New in 0.9

- [A strict check](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance) before you send: `validateForIssuance`
- [Chain positions](https://docs.fatoority.com/javascript/reference/invoice-model/#chain-position), the counter and previous hash in one value
- [The certificate in the credentials](https://docs.fatoority.com/javascript/guides/api/#use-the-certificate), without decoding the `binarySecurityToken`
- [A check of the cleared invoice](https://docs.fatoority.com/javascript/reference/cleared-invoices/): `matchClearedInvoice`
- [Reports of standard invoices](https://docs.fatoority.com/javascript/reference/clearance-disabled/) while clearance is disabled
- [What happened to a request](https://docs.fatoority.com/javascript/reference/send-again/), and how long to wait
- [ZATCA's response as it came](https://docs.fatoority.com/javascript/reference/stored-responses/#send), to [decode later](https://docs.fatoority.com/javascript/reference/stored-responses/)
- [The JSON for ZATCA](https://docs.fatoority.com/javascript/reference/xml/#submission-json), for your own HTTP code: `toSubmissionJson`
- [Lines for advance payments](https://docs.fatoority.com/javascript/guides/invoice-recipes/#deduct-a-prepayment), with a prepaid amount that adds itself up
- [A saved CSR and key](https://docs.fatoority.com/javascript/reference/csr/#saved-csr): see that they belong together
- Defaults for the optional arguments at the end
