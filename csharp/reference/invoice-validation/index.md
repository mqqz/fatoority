# Invoice validation

Source: https://docs.fatoority.com/csharp/reference/invoice-validation/

For a walkthrough, see the [validation guide](https://docs.fatoority.com/csharp/guides/validation/).

## Checks

| Step | What it tells you |
| --- | --- |
| Build an invoice | The fields are present and in range, and the amounts add up |
| Check the schema | The XML has the structure of UBL 2.1 |
| Run the ZATCA check | The XML also passes the European and Saudi business rules, and its signature, QR code and previous invoice hash are right |
| Read a signed invoice | Its signature, hashes and QR code match its content |
| [Run the strict check](https://docs.fatoority.com/csharp/reference/invoice-validation/#issuance) | A signed invoice passes the ZATCA check, and fits its place in the chain and its certificate |

Signing an invoice does not check it against the business rules. No local check proves that
ZATCA will accept the invoice, or that the certificate is trusted or still in force.

Before you send an invoice, use the [strict check](https://docs.fatoority.com/csharp/reference/invoice-validation/#issuance). It is the only one that fails
when the invoice does not pass. The ZATCA check returns a report for a rejected invoice too, so you
have to read it, and the schema check says nothing about the business rules.

## The strict check

**New in 0.9** `SignedInvoice.ValidateForIssuance` is the last step before you store and send an invoice. It gives you a
locally validated invoice, or an error, so you cannot forget to look at a report. It needs the
[chain position](https://docs.fatoority.com/csharp/reference/invoice-model/#chain-position) that the invoice must have, from your own records.

```csharp
LocallyValidatedInvoice signed.ValidateForIssuance(ChainPosition position, DateTimeOffset? evaluatedAt = null)

SignedInvoice validated.Invoice()
IssuanceReport validated.Report()
IReadOnlyList<ZatcaFindingData> validated.Warnings

IssuanceOutcome report.Outcome // Passed, Rejected or Incomplete
ZatcaValidationReport report.ProfileReport()
IReadOnlyList<ZatcaFindingData> report.AdditionalFindings
string report.ToJson()
```

Dispose the result, the invoice and both reports. They do not depend on each other. The findings
have nothing to dispose.

For a program, see the [guide](https://docs.fatoority.com/csharp/guides/validation/#before-you-send-an-invoice).

Success means that:

- every stage of the ZATCA check that applies to the invoice ran to the end, without errors
- the invoice has the counter and the previous hash of the chain position
- the certificate in the invoice has the seller's VAT number, permits this type of invoice (standard
  or simplified), and has not expired. For a self-billed invoice, it needs the *buyer's* VAT number.

The signature, the invoice hash and the QR code were already checked when you signed or read the
invoice, also for a standard one.

**It is still only a local check.** ZATCA can reject the invoice, and the check cannot tell whether
the certificate is trusted or revoked, or whether you used the chain position twice.

### The issuance report

The result and the error have the same report of the whole run. Store it as the record of what you
checked.

| Part | Meaning |
| --- | --- |
| Outcome | The verdict: `Passed`, `Rejected` if a check found an error, or `Incomplete` if the check stopped early and says nothing about the invoice |
| Profile report | The [report of the ZATCA check](https://docs.fatoority.com/csharp/reference/invoice-validation/#local-zatca-report), with the rules and the moment that were used |
| Additional findings | The findings about the counter and the certificate, [which ZATCA's SDK does not check](https://docs.fatoority.com/csharp/reference/invoice-validation/#when-it-fails) |

Only the outcome says whether the invoice passed. The profile report does not cover the counter or
the certificate, so it is valid for an invoice that was rejected because of them.

The JSON has `schema_version`, `outcome` (`passed`, `rejected` or `incomplete`), `profile_report` and
`additional_findings`.

You cannot get a locally validated invoice from a stored report: read the signed XML and check it again.

### When it fails

You get an `IssuanceValidationException`. `Findings`
has every finding, warnings too, and `Report` is the [issuance report](https://docs.fatoority.com/csharp/reference/invoice-validation/#issuance-report), with the outcome *rejected*.
If the check [could not finish](https://docs.fatoority.com/csharp/reference/invoice-validation/#when-a-check-could-not-finish), you get the same error as from the
ZATCA check.

ZATCA's SDK does not have these checks, so the ZATCA check does not report them:

| Code | Layer | Meaning |
| --- | --- | --- |
| `ICV_MISMATCH` | `InvoiceCounter` | The invoice has another counter than the chain position |
| `CERTIFICATE_VAT_MISMATCH` | `Certificate` | The certificate belongs to another VAT number |
| `CERTIFICATE_INVOICE_TYPE_MISMATCH` | `Certificate` | The certificate does not permit this type of invoice |
| `CERTIFICATE_EXPIRED`, `CERTIFICATE_NOT_YET_VALID` | `Certificate` | The certificate is not valid at that moment |
| `CERTIFICATE_VAT_UNKNOWN`, `CERTIFICATE_INVOICE_TYPES_UNKNOWN` | `Certificate` | A warning: the certificate does not say, so nothing was compared |

Another previous hash is `PIH_MISMATCH`, from the ZATCA check. The
[evidence page](https://docs.fatoority.com/development/issuance-evidence/) has the sources.

## The schema check and the ZATCA check

Give both the whole XML, exactly as you will send it. They work offline.

```csharp
bool Xml.Validate(string xml)
ZatcaValidationReport Xml.ValidateZatca(string xml, ZatcaValidationOptions? options = null)
```

`Xml.Validate` returns `true`, or throws when the XML breaks the schema. It never returns
`false`.

`Xml.ValidateZatca` returns a report, also for a rejected invoice, so check `report.IsValid`.
Set the options by name: `new ZatcaValidationOptions { PreviousInvoiceHash = hash }`. `report.ToJson()`
gives the whole report as JSON.

Dispose the report with `using`. The stages and findings are copies: they stay valid after that, and have
nothing to dispose.

## Options

Both options belong to the ZATCA check.

| Option | Value | Without it |
| --- | --- | --- |
| `PreviousInvoiceHash` | The hash of the invoice before this one | The last stage cannot run, so the report is incomplete and not valid |
| `EvaluatedAt` | The moment to check against, a `DateTimeOffset` | The current time |

The library cannot know your earlier invoices, so take the hash from your own records.

The time zone of the moment does not matter. Dates on an invoice are in Riyadh time, and are read that way.

## The report

| Member | Meaning |
| --- | --- |
| `IsValid` | Every stage ran, and there are no errors. Warnings are allowed. |
| `IsComplete` | Every stage that applies ran to the end |
| `HasErrors` | There is at least one error |
| `Stages` | The stages, in the order below |
| `EvaluatedAt` | The moment the invoice was checked against |
| `Profile` | The rules that were used, now `zatca-sdk-238-R3.4.8` |
| `SchemaVersion` | The version of the report format, now `1` |

A report without errors can still be incomplete, so always look at
`IsValid`.

### Stages

| Member | Meaning |
| --- | --- |
| `Stage` | Which stage it is |
| `Status` | How far it got |
| `Findings` | The problems it found |
| `EvaluatedAssertions` | The rules it ran |
| `Provenance` | The rule file it used and its SHA-256, if any |

| Stage | What it checks |
| --- | --- |
| `Xsd` | The structure of the XML |
| `Cen` | The European business rules |
| `Ksa` | The Saudi business rules |
| `Signature` | The signature. Not for standard invoices. |
| `Qr` | The QR code. Not for standard invoices. |
| `PreviousInvoiceHash` | The previous invoice hash, against the one you gave |

| Status | Meaning |
| --- | --- |
| `Completed` | It ran to the end, and may have found errors |
| `NotRun` | An earlier stage failed, so it was skipped |
| `NotApplicable` | This invoice does not need it |
| `ContextRequired` | You did not give the previous invoice hash |
| `EvaluationFailed` | It stopped before the end |

A stage, status or layer that this version does not know is `Unknown`.

### Findings

| Member | Meaning |
| --- | --- |
| `Code` | The rule that failed, such as `BR-KSA-CL-02`. Use this in your code. |
| `Severity` | `Error` or `Warning` |
| `Message` | An explanation for people. The wording can change. |
| `Layer` | `FieldChecks`, `Xsd`, `BusinessRules`, `Signature`, `Qr` or `PreviousInvoiceHash`. The [strict check](https://docs.fatoority.com/csharp/reference/invoice-validation/#issuance) also has `InvoiceCounter` and `Certificate` |
| `LocationKind` | What the location is: an invoice field, an XPath, or a line in the XML |
| `LocationPath` | The field, such as `line_items[0].quantity`, or the XPath |
| `LocationLine`, `LocationColumn` | The place in the XML, starting at 1 |
| `AssertionSite` | The exact rule in the rule file, if known |

Some findings have no location. The codes for schema problems are `XSD_INVALID`, and for invoice
fields `FIELD_REQUIRED`, `FIELD_EMPTY`, `FIELD_INVALID_FORMAT`, `FIELD_OUT_OF_RANGE` and
`FIELD_MISMATCH`.

## When a check could not finish

Malformed XML, a document type declaration (DTD), a wrong option or a document that is too large
is an error, not a report.
The details of the error can hold a partial report. See
[Errors](https://docs.fatoority.com/csharp/reference/errors/#local-zatca-execution-failures).

## Limits

A document made on purpose could keep a check busy for a long time, so there are limits. An ordinary invoice
does not come near them.

- XML has at most 8 MiB, 100,000 elements, 200,000 attributes, 256 attributes on one element, and a depth of 128
  elements. The number of namespaces has a limit too.
- A value that is a whole number has at most 10,000 digits. Base64, such as an embedded PDF, is not a number.
- The values that state their type with `xsi:type` have at most 1,000,000 words together. An ordinary invoice has
  no such values, so the length of its texts does not matter.
- The schema check stops after 1,000 errors, or after 8 MiB of messages. Its last error then says so. Correct the
  errors that you have and check again.
- The ZATCA check stops with `capacity_exceeded` after 10,000 findings, when the rules have to compare too many elements
  with each other, or for a number with more than 400 digits, also as an intermediate result.
