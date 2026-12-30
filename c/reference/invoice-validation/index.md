# Invoice validation

Source: https://docs.fatoority.com/c/reference/invoice-validation/

For a walkthrough, see the [validation guide](https://docs.fatoority.com/c/guides/validation/).

## Checks

| Step | What it tells you |
| --- | --- |
| Build an invoice | The fields are present and in range, and the amounts add up |
| Check the schema | The XML has the structure of UBL 2.1 |
| Run the ZATCA check | The XML also passes the European and Saudi business rules, and its signature, QR code and previous invoice hash are right |
| Read a signed invoice | Its signature, hashes and QR code match its content |
| [Run the strict check](https://docs.fatoority.com/c/reference/invoice-validation/#issuance) | A signed invoice passes the ZATCA check, and fits its place in the chain and its certificate |

Signing an invoice does not check it against the business rules. No local check proves that
ZATCA will accept the invoice, or that the certificate is trusted or still in force.

Before you send an invoice, use the [strict check](https://docs.fatoority.com/c/reference/invoice-validation/#issuance). It is the only one that fails
when the invoice does not pass. The ZATCA check returns a report for a rejected invoice too, so you
have to read it, and the schema check says nothing about the business rules.

## The strict check

**New in 0.9** `fatoora_signed_invoice_validate_for_issuance` is the last step before you store and send an invoice. It gives you a
locally validated invoice, or an error, so you cannot forget to look at a report. It needs the
[chain position](https://docs.fatoority.com/c/reference/invoice-model/#chain-position) that the invoice must have, from your own records.

```c
FatooraStatus fatoora_signed_invoice_validate_for_issuance(const FatooraSignedInvoice *self,
    const FatooraChainPosition *position, const char *evaluated_at,
    FatooraLocallyValidatedInvoice **out, FatooraError **error);
FatooraStatus fatoora_locally_validated_invoice_invoice(const FatooraLocallyValidatedInvoice *self,
    FatooraSignedInvoice **out, FatooraError **error);
FatooraStatus fatoora_locally_validated_invoice_report(const FatooraLocallyValidatedInvoice *self,
    FatooraIssuanceReport **out, FatooraError **error);
FatooraStatus fatoora_locally_validated_invoice_warnings_len(const FatooraLocallyValidatedInvoice *self,
    size_t *out, FatooraError **error);
FatooraStatus fatoora_locally_validated_invoice_warning(const FatooraLocallyValidatedInvoice *self,
    size_t index, FatooraZatcaFinding **out, FatooraError **error);
void fatoora_locally_validated_invoice_free(FatooraLocallyValidatedInvoice *self);

/* FATOORA_ISSUANCE_PASSED, FATOORA_ISSUANCE_REJECTED or FATOORA_ISSUANCE_INCOMPLETE */
FatooraStatus fatoora_issuance_report_outcome(const FatooraIssuanceReport *self,
    FatooraIssuanceOutcome *out, FatooraError **error);
FatooraStatus fatoora_issuance_report_profile_report(const FatooraIssuanceReport *self,
    FatooraZatcaValidationReport **out, FatooraError **error);
FatooraStatus fatoora_issuance_report_additional_findings_len(const FatooraIssuanceReport *self,
    size_t *out, FatooraError **error);
FatooraStatus fatoora_issuance_report_additional_finding(const FatooraIssuanceReport *self,
    size_t index, FatooraZatcaFinding **out, FatooraError **error);
FatooraStatus fatoora_issuance_report_to_json(const FatooraIssuanceReport *self,
    char **out, FatooraError **error);
void fatoora_issuance_report_free(FatooraIssuanceReport *self);
```

`evaluated_at` is text such as `2026-10-15T12:30:00+03:00`, or `NULL` for now. You own the result
and each object you read from it: free them all, in any order.

For a program, see the [guide](https://docs.fatoority.com/c/guides/validation/#before-you-send-an-invoice).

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
| Outcome | The verdict: `FATOORA_ISSUANCE_PASSED`, `FATOORA_ISSUANCE_REJECTED` if a check found an error, or `FATOORA_ISSUANCE_INCOMPLETE` if the check stopped early and says nothing about the invoice |
| Profile report | The [report of the ZATCA check](https://docs.fatoority.com/c/reference/invoice-validation/#local-zatca-report), with the rules and the moment that were used |
| Additional findings | The findings about the counter and the certificate, [which ZATCA's SDK does not check](https://docs.fatoority.com/c/reference/invoice-validation/#when-it-fails) |

Only the outcome says whether the invoice passed. The profile report does not cover the counter or
the certificate, so it is valid for an invoice that was rejected because of them.

The JSON has `schema_version`, `outcome` (`passed`, `rejected` or `incomplete`), `profile_report` and
`additional_findings`.

You cannot get a locally validated invoice from a stored report: read the signed XML and check it again.

### When it fails

The status is `FATOORA_VALIDATION`, and the [details](https://docs.fatoority.com/c/reference/errors/#issuance-validation) have every finding,
warnings too, and the [issuance report](https://docs.fatoority.com/c/reference/invoice-validation/#issuance-report).
If the check [could not finish](https://docs.fatoority.com/c/reference/invoice-validation/#when-a-check-could-not-finish), you get the same error as from the
ZATCA check.

ZATCA's SDK does not have these checks, so the ZATCA check does not report them:

| Code | Layer | Meaning |
| --- | --- | --- |
| `ICV_MISMATCH` | `FATOORA_VALIDATION_LAYER_INVOICE_COUNTER` | The invoice has another counter than the chain position |
| `CERTIFICATE_VAT_MISMATCH` | `FATOORA_VALIDATION_LAYER_CERTIFICATE` | The certificate belongs to another VAT number |
| `CERTIFICATE_INVOICE_TYPE_MISMATCH` | `FATOORA_VALIDATION_LAYER_CERTIFICATE` | The certificate does not permit this type of invoice |
| `CERTIFICATE_EXPIRED`, `CERTIFICATE_NOT_YET_VALID` | `FATOORA_VALIDATION_LAYER_CERTIFICATE` | The certificate is not valid at that moment |
| `CERTIFICATE_VAT_UNKNOWN`, `CERTIFICATE_INVOICE_TYPES_UNKNOWN` | `FATOORA_VALIDATION_LAYER_CERTIFICATE` | A warning: the certificate does not say, so nothing was compared |

Another previous hash is `PIH_MISMATCH`, from the ZATCA check. The
[evidence page](https://docs.fatoority.com/development/issuance-evidence/) has the sources.

## The schema check and the ZATCA check

Give both the whole XML, exactly as you will send it. They work offline.

```c
FatooraStatus fatoora_xml_validate(const char *xml, bool *out, FatooraError **error);
FatooraStatus fatoora_xml_validate_zatca_with_previous_invoice_hash(const char *xml,
    const char *previous_invoice_hash, const char *evaluated_at,
    FatooraZatcaValidationReport **out, FatooraError **error);
FatooraStatus fatoora_xml_validate_zatca(const char *xml, const char *options_json,
    FatooraZatcaValidationReport **out, FatooraError **error);
```

`fatoora_xml_validate` returns `FATOORA_OK` when the XML follows the schema and an error status
when it does not. It never writes `false`.

`fatoora_xml_validate_zatca_with_previous_invoice_hash` returns `FATOORA_OK` for a rejected invoice too, so read
`fatoora_zatca_validation_report_is_valid`. Pass `NULL` for an option that you do not have.
`fatoora_xml_validate_zatca` does the same with options that you keep as JSON, such as in a file: an object
of at most 4096 bytes with the two names below, or `NULL`.
`fatoora_zatca_validation_report_to_json` gives the whole report as JSON.

Free the report with `fatoora_zatca_validation_report_free`. The stages and findings you read
from it are separate objects with their own `_free` functions.

## Options

Both options belong to the ZATCA check.

| Option | Value | Without it |
| --- | --- | --- |
| `previous_invoice_hash` | The hash of the invoice before this one | The last stage cannot run, so the report is incomplete and not valid |
| `evaluated_at` | The moment to check against, with its time zone, such as `2026-10-15T12:30:00+03:00` | The current time |

The library cannot know your earlier invoices, so take the hash from your own records.

The time zone of the moment does not matter. Dates on an invoice are in Riyadh time, and are read that way.

## The report

Each function takes the object, a pointer for the result and `FatooraError **error`.

| Function | Meaning |
| --- | --- |
| `fatoora_zatca_validation_report_is_valid` | Every stage ran, and there are no errors. Warnings are allowed. |
| `fatoora_zatca_validation_report_is_complete` | Every stage that applies ran to the end |
| `fatoora_zatca_validation_report_has_errors` | There is at least one error |
| `fatoora_zatca_validation_report_stages_len`, `fatoora_zatca_validation_report_stage` | The stages, in the order below |
| `fatoora_zatca_validation_report_evaluated_at` | The moment the invoice was checked against |
| `fatoora_zatca_validation_report_profile` | The rules that were used, now `zatca-sdk-238-R3.4.8` |
| `fatoora_zatca_validation_report_schema_version` | The version of the report format, now `1` |

A report without errors can still be incomplete, so always look at
`fatoora_zatca_validation_report_is_valid`.

### Stages

| Function | Meaning |
| --- | --- |
| `fatoora_zatca_stage_report_stage` | Which stage it is |
| `fatoora_zatca_stage_report_status` | How far it got |
| `fatoora_zatca_stage_report_findings_len`, `fatoora_zatca_stage_report_finding` | The problems it found |
| `fatoora_zatca_stage_report_evaluated_assertions_len`, `fatoora_zatca_stage_report_evaluated_assertion` | The rules it ran |
| `fatoora_zatca_stage_report_provenance` | The rule file it used and its SHA-256, if any |

| Stage | What it checks |
| --- | --- |
| `FATOORA_ZATCA_STAGE_XSD` | The structure of the XML |
| `FATOORA_ZATCA_STAGE_CEN` | The European business rules |
| `FATOORA_ZATCA_STAGE_KSA` | The Saudi business rules |
| `FATOORA_ZATCA_STAGE_SIGNATURE` | The signature. Not for standard invoices. |
| `FATOORA_ZATCA_STAGE_QR` | The QR code. Not for standard invoices. |
| `FATOORA_ZATCA_STAGE_PREVIOUS_INVOICE_HASH` | The previous invoice hash, against the one you gave |

| Status | Meaning |
| --- | --- |
| `FATOORA_ZATCA_STAGE_STATUS_COMPLETED` | It ran to the end, and may have found errors |
| `FATOORA_ZATCA_STAGE_STATUS_NOT_RUN` | An earlier stage failed, so it was skipped |
| `FATOORA_ZATCA_STAGE_STATUS_NOT_APPLICABLE` | This invoice does not need it |
| `FATOORA_ZATCA_STAGE_STATUS_CONTEXT_REQUIRED` | You did not give the previous invoice hash |
| `FATOORA_ZATCA_STAGE_STATUS_EVALUATION_FAILED` | It stopped before the end |

A stage, status or layer that this version does not know is `FATOORA_ZATCA_STAGE_UNKNOWN` or the matching value.

### Findings

| Function | Meaning |
| --- | --- |
| `fatoora_zatca_finding_code` | The rule that failed, such as `BR-KSA-CL-02`. Use this in your code. |
| `fatoora_zatca_finding_severity` | `FATOORA_SEVERITY_ERROR` or `FATOORA_SEVERITY_WARNING` |
| `fatoora_zatca_finding_message` | An explanation for people. The wording can change. |
| `fatoora_zatca_finding_layer` | `FATOORA_VALIDATION_LAYER_FIELD_CHECKS`, `FATOORA_VALIDATION_LAYER_XSD`, `FATOORA_VALIDATION_LAYER_BUSINESS_RULES`, `FATOORA_VALIDATION_LAYER_SIGNATURE`, `FATOORA_VALIDATION_LAYER_QR` or `FATOORA_VALIDATION_LAYER_PREVIOUS_INVOICE_HASH`. The [strict check](https://docs.fatoority.com/c/reference/invoice-validation/#issuance) also has `FATOORA_VALIDATION_LAYER_INVOICE_COUNTER` and `FATOORA_VALIDATION_LAYER_CERTIFICATE` |
| `fatoora_zatca_finding_location_kind` | What the location is: an invoice field, an XPath, or a line in the XML |
| `fatoora_zatca_finding_location_path` | The field, such as `line_items[0].quantity`, or the XPath |
| `fatoora_zatca_finding_location_line`, `fatoora_zatca_finding_location_column` | The place in the XML, starting at 1 |
| `fatoora_zatca_finding_assertion_site` | The exact rule in the rule file, if known |

Some findings have no location. The codes for schema problems are `XSD_INVALID`, and for invoice
fields `FIELD_REQUIRED`, `FIELD_EMPTY`, `FIELD_INVALID_FORMAT`, `FIELD_OUT_OF_RANGE` and
`FIELD_MISMATCH`.

## When a check could not finish

Malformed XML, a document type declaration (DTD), a wrong option or a document that is too large
is an error, not a report.
The details of the error can hold a partial report. See
[Errors](https://docs.fatoority.com/c/reference/errors/#local-zatca-execution-failures).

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
