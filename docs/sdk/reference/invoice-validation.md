---
title: ZATCA Invoice Validation Reference
description: Check ZATCA invoices with fatoority for {{ language }}. The schema check, the local ZATCA check, its options, and every field of the report.
---

{% macro v(name, prefix="") %}`{% if slug == "cli" %}{{ name }}{% elif slug == "c" %}FATOORA_{{ prefix }}_{{ name.upper() }}{% elif slug == "python" %}{{ name.upper() }}{% elif slug == "dart" %}{{ name.split("_")[0] }}{{ name.split("_")[1:]|map("title")|join }}{% else %}{{ name.split("_")|map("title")|join }}{% endif %}`{% endmacro %}
{% macro f(owner, field) %}`{% if slug == "c" %}fatoora_zatca_{{ owner }}_{{ field }}{% elif slug == "java" and field.split("_")[0] not in ("is", "has") %}get{{ name("x_" + field)[1:] }}(){% elif slug == "java" or (slug == "rust" and field.split("_")[0] in ("is", "has")) %}{{ name(field) }}(){% else %}{{ name(field) }}{% endif %}`{% endmacro %}

# Invoice validation

For a walkthrough, see the [validation guide](../guides/validation.md).

## Checks

| Step | What it tells you |
| --- | --- |
{% if slug != "cli" %}
| Build an invoice | The fields are present and in range, and the amounts add up |
{% endif %}
| Check the schema | The XML has the structure of UBL 2.1 |
| Run the ZATCA check | The XML also passes the European and Saudi business rules, and its signature, QR code and previous invoice hash are right |
{% if slug != "cli" %}
| Read a signed invoice | Its signature, hashes and QR code match its content |
| [Check before issuing](#issuance) | A signed invoice passes the ZATCA check, and fits its place in the chain and its certificate |
{% endif %}

Signing an invoice does not check it against the business rules. No local check proves that
ZATCA will accept the invoice, or that the certificate is trusted or still in force.

{% if slug != "cli" %}
Before you send an invoice, use the [check before issuing](#issuance). It is the only one that fails
when the invoice does not pass. The ZATCA check returns a report for a rejected invoice too, so you
have to read it, and the schema check says nothing about the business rules.
{% endif %}

Give both checks the whole XML, exactly as you will send it. They work offline.

=== "Rust"

    Import `Validator` and the report types from `fatoora_core::invoice::validation`.

    ```rust
    Validator::new() -> Validator
    validator.validate_xml(xml: &str) -> Result<(), XmlValidationError>
    validator.validate_xml_report(xml: &str) -> Result<ValidationReport, XmlValidationError>
    validator.validate_zatca(xml: &str, options: &ZatcaValidationOptions)
        -> Result<ZatcaValidationReport, ZatcaValidationError>
    ```

    `Validator` is `Copy`. The schemas and rules are inside the crate.

    `validate_xml` returns `Err` when the XML breaks the schema. `validate_xml_report` returns the
    problems as a report instead, so check `report.has_errors()`. Both return `Err` for XML that
    cannot be read.

    `ValidationReport` has `layers_checked: Vec<ValidationLayer>` and
    `issues: Vec<ValidationFinding>`. You can turn a builder error into one with
    `ValidationReport::from(&validation_error)`.

    `ZatcaValidationOptions` has `previous_invoice_hash: Option<InvoiceHash>` and
    `evaluated_at: Option<Timestamp>`. `Default::default()` leaves out
    both. On WebAssembly there is no clock, so set `evaluated_at`.

    `report.validation_report()` collects the findings of every stage in one `ValidationReport`.
    When the check stops, `error.report` holds what was found so far, and `error.kind`, `stage`,
    `assertion_site`, `location` and `message` say why.

=== "Python"

    ```python
    validate_xml(xml: str) -> bool
    validate_zatca(
        xml: str,
        *,
        previous_invoice_hash: str | None = None,
        evaluated_at: datetime | str | None = None,
    ) -> ZatcaReport
    ```

    `validate_xml` returns `True`, or raises an exception when the XML breaks the schema. It never
    returns `False`.

    `validate_zatca` returns a report, also for a rejected invoice, so check `report.is_valid`.
    `evaluated_at` is a `datetime` with a time zone, or RFC 3339 text.

    The report is a frozen dataclass. `report.findings`, `report.errors` and `report.warnings`
    collect the findings of every stage. `report.to_json()` gives the JSON and
    `report.to_dict()` a dictionary.

=== "JavaScript"

    ```javascript
    Xml.validate(xml)                    // true
    Xml.validateZatca(xml, options = null) // ZatcaValidationReport
    ```

    `Xml.validate` returns `true`, or throws when the XML breaks the schema. It never returns
    `false`.

    `Xml.validateZatca` returns a report, also for a rejected invoice, so check `report.isValid`.
    `options` is `{ previousInvoiceHash, evaluatedAt }`, and `evaluatedAt` can be a `Date`. Both
    functions are synchronous.

    The report is plain data, so `JSON.stringify(report)` saves it. Stages, statuses, layers and
    severities are strings, such as `'Ksa'` and `'Error'`.

=== "C#"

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

=== "Kotlin"

    ```kotlin
    Xml.validate(xml: String): Boolean
    Xml.validateZatca(xml: String, options: ZatcaValidationOptions? = null): ZatcaValidationReport
    ```

    `Xml.validate` returns `true`, or throws when the XML breaks the schema. It never returns
    `false`.

    `Xml.validateZatca` returns a report, also for a rejected invoice, so check `report.isValid`.
    Set the options by name: `ZatcaValidationOptions(previousInvoiceHash = hash)`. `report.toJson()`
    gives the whole report as JSON.

    Close the report with `use`. The stages and findings are copies: they stay valid after that, and have
    nothing to close.

=== "Java"

    ```java
    boolean Xml.validate(String xml)
    ZatcaValidationReport Xml.validateZatca(String xml)
    ZatcaValidationReport Xml.validateZatca(String xml, ZatcaValidationOptions options)
    new ZatcaValidationOptions(String previousInvoiceHash)
    new ZatcaValidationOptions(String previousInvoiceHash, OffsetDateTime evaluatedAt)
    ```

    `Xml.validate` returns `true`, or throws when the XML breaks the schema. It never returns
    `false`.

    `Xml.validateZatca` returns a report, also for a rejected invoice, so check
    `report.isValid()`. Pass `null` for an option that you do not have. `report.toJson()` gives the whole
    report as JSON.

    Close the report with try-with-resources. The stages and findings are copies: they stay valid after that,
    and have nothing to close.

=== "Dart"

    ```dart
    void Xml.validate(String xml)
    Future<void> Xml.validateAsync(String xml)
    ZatcaValidationReport Xml.validateZatca(String xml, {String? previousInvoiceHash, DateTime? evaluatedAt})
    Future<ZatcaValidationReport> Xml.validateZatcaAsync(String xml, {String? previousInvoiceHash, DateTime? evaluatedAt})
    ```

    `Xml.validate` throws a `ValidationException` when the XML breaks the schema, and an
    `XmlException` when it is malformed.

    `Xml.validateZatca` returns a report, also for a rejected invoice, so check `report.isValid`.
    `report.toJson()` gives the whole report as a `Map`.

    The `Async` versions run on another isolate. Use them in Flutter, so the screen stays smooth.
    The report is plain data: there is nothing to dispose, and you can send it to another isolate.

=== "C"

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

=== "CLI"

    ```sh
    fatoora validate --invoice invoice.xml
    fatoora validate --invoice invoice.xml --profile zatca --format json
    ```

    The first command checks only the schema. `--profile zatca` runs every check, and
    `--format json` prints the report below.

    | Exit code | Meaning |
    | --- | --- |
    | 0 | The invoice is valid |
    | 2 | The invoice was rejected |
    | 3 | The check could not finish |
    | 4 | The report is incomplete, because something it needs was missing |

## Options

Both options belong to the ZATCA check.

{% set hash, time = ("--previous-invoice-hash", "--evaluated-at") if slug == "cli" else ("PreviousInvoiceHash", "EvaluatedAt") if slug == "csharp" else ("previousInvoiceHash", "evaluatedAt") if slug in ("javascript", "dart", "kotlin", "java") else ("previous_invoice_hash", "evaluated_at") %}
| Option | Value | Without it |
| --- | --- | --- |
| `{{ hash }}` | The hash of the invoice before this one | The last stage cannot run, so the report is incomplete and not valid |
| `{{ time }}` | The moment to check against, {{ "a `DateTimeOffset`" if slug == "csharp" else "a `java.time.OffsetDateTime`" if slug in ("kotlin", "java") else "with its time zone, such as `2026-10-15T12:30:00+03:00`" }} | The current time |

The library cannot know your earlier invoices, so take the hash from your own records.

The time zone of the moment does not matter. Dates on an invoice are in Riyadh time, and are read that way.

## The report { #local-zatca-report }

{% if slug == "cli" %}
These are the fields of the JSON report.
{% elif slug == "c" %}
Each function takes the object, a pointer for the result and `FatooraError **error`.
{% endif %}

| {{ "Function" if slug == "c" else "Field" if slug == "cli" else "Member" }} | Meaning |
| --- | --- |
| {{ f("validation_report", "is_valid") }} | Every stage ran, and there are no errors. Warnings are allowed. |
| {{ f("validation_report", "is_complete") }} | Every stage that applies ran to the end |
| {{ f("validation_report", "has_errors") }} | There is at least one error |
{% if slug == "c" %}
| {{ f("validation_report", "stages_len") }}, `fatoora_zatca_validation_report_stage` | The stages, in the order below |
{% else %}
| {{ f("validation_report", "stages") }} | The stages, in the order below |
{% endif %}
| {{ f("validation_report", "evaluated_at") }} | The moment the invoice was checked against |
| {{ f("validation_report", "profile") }} | The rules that were used, now `zatca-sdk-238-R3.4.8` |
| {{ f("validation_report", "schema_version") }} | The version of the report format, now `1` |

A report without errors can still be incomplete, so always look at
{{ f("validation_report", "is_valid") }}.

### Stages

| {{ "Function" if slug == "c" else "Field" if slug == "cli" else "Member" }} | Meaning |
| --- | --- |
| {{ f("stage_report", "stage") }} | Which stage it is |
| {{ f("stage_report", "status") }} | How far it got |
{% if slug == "c" %}
| {{ f("stage_report", "findings_len") }}, `fatoora_zatca_stage_report_finding` | The problems it found |
| {{ f("stage_report", "evaluated_assertions_len") }}, `fatoora_zatca_stage_report_evaluated_assertion` | The rules it ran |
| `fatoora_zatca_stage_report_provenance` | The rule file it used and its SHA-256, if any |
{% else %}
| {{ f("stage_report", "findings") }} | The problems it found |
| {{ f("stage_report", "evaluated_assertions") }} | The rules it ran |
| {{ f("stage_report", "provenance") }} | The rule file it used and its SHA-256, if any |
{% endif %}

| Stage | What it checks |
| --- | --- |
| {{ v("xsd", "ZATCA_STAGE") }} | The structure of the XML |
| {{ v("cen", "ZATCA_STAGE") }} | The European business rules |
| {{ v("ksa", "ZATCA_STAGE") }} | The Saudi business rules |
| {{ v("signature", "ZATCA_STAGE") }} | The signature. Not for standard invoices. |
| {{ v("qr", "ZATCA_STAGE") }} | The QR code. Not for standard invoices. |
| {{ v("previous_invoice_hash", "ZATCA_STAGE") }} | The previous invoice hash, against the one you gave |

| Status | Meaning |
| --- | --- |
| {{ v("completed", "ZATCA_STAGE_STATUS") }} | It ran to the end, and may have found errors |
| {{ v("not_run", "ZATCA_STAGE_STATUS") }} | An earlier stage failed, so it was skipped |
| {{ v("not_applicable", "ZATCA_STAGE_STATUS") }} | This invoice does not need it |
| {{ v("context_required", "ZATCA_STAGE_STATUS") }} | You did not give the previous invoice hash |
| {{ v("evaluation_failed", "ZATCA_STAGE_STATUS") }} | It stopped before the end |

{% if slug not in ("cli", "rust") %}
A stage, status or layer that this version does not know is {{ v("unknown", "ZATCA_STAGE") }}{{ " or the matching value" if slug == "c" }}.
{% endif %}

### Findings { #findings }

{% if slug == "rust" %}
A `ZatcaFinding` has a method for each, such as `finding.code()` and `finding.message()`.
{% endif %}

| {{ "Function" if slug == "c" else "Field" if slug == "cli" else "Member" }} | Meaning |
| --- | --- |
| {{ f("finding", "code") }} | The rule that failed, such as `BR-KSA-CL-02`. Use this in your code. |
| {{ f("finding", "severity") }} | {{ v("error", "SEVERITY") }} or {{ v("warning", "SEVERITY") }} |
| {{ f("finding", "message") }} | An explanation for people. The wording can change. |
| {{ f("finding", "layer") }} | {{ v("field_checks", "VALIDATION_LAYER") }}, {{ v("xsd", "VALIDATION_LAYER") }}, {{ v("business_rules", "VALIDATION_LAYER") }}, {{ v("signature", "VALIDATION_LAYER") }}, {{ v("qr", "VALIDATION_LAYER") }} or {{ v("previous_invoice_hash", "VALIDATION_LAYER") }}{% if slug != "cli" %}. The [check before issuing](#issuance) also has {{ v("invoice_counter", "VALIDATION_LAYER") }} and {{ v("certificate", "VALIDATION_LAYER") }}{% endif %} |
{% if slug in ("csharp", "kotlin", "java", "c", "dart") %}
| {{ f("finding", "location_kind") }} | What the location is: an invoice field, an XPath, or a line in the XML |
| {{ f("finding", "location_path") }} | The field, such as `line_items[0].quantity`, or the XPath |
| {{ f("finding", "location_line") }}, {{ f("finding", "location_column") }} | The place in the XML, starting at 1 |
{% else %}
| {{ f("finding", "location") }} | The place: a field such as `line_items[0].quantity`, an XPath, or a line and column that start at 1 |
{% endif %}
| {{ f("finding", "assertion_site") }} | The exact rule in the rule file, if known |

Some findings have no location. The codes for schema problems are `XSD_INVALID`, and for invoice
fields `FIELD_REQUIRED`, `FIELD_EMPTY`, `FIELD_INVALID_FORMAT`, `FIELD_OUT_OF_RANGE` and
`FIELD_MISMATCH`.

{% if slug != "cli" %}
## Check before issuing { #issuance }

{% set strict = {"rust": "Validator::validate_for_issuance", "python": "SignedInvoice.validate_for_issuance", "csharp": "SignedInvoice.ValidateForIssuance", "c": "fatoora_signed_invoice_validate_for_issuance"}.get(slug, "SignedInvoice.validateForIssuance") %}

`{{ strict }}` is the strict check for the last step before you store and send an invoice. The ZATCA
check above gives you a report to look at. This one gives you a locally validated invoice, or an error,
so you cannot forget to look. It needs the [chain position](invoice-model.md#chain-position) that the
invoice must have, from your own records.

=== "CLI"

    The command line does not have this check.

=== "Rust"

    ```rust
    validator.validate_for_issuance(
        invoice: &SignedInvoice,
        position: &ChainPosition,
        evaluated_at: DateTime<FixedOffset>,
    ) -> Result<LocallyValidatedInvoice, IssuanceValidationError>

    validated.invoice() -> &SignedInvoice
    validated.into_invoice() -> SignedInvoice
    validated.report() -> &IssuanceReport
    validated.warnings() -> impl Iterator<Item = &ZatcaFinding>

    report.outcome() -> IssuanceOutcome // Passed, Rejected or Incomplete
    report.profile_report() -> &ZatcaValidationReport
    report.additional_findings() -> &[ZatcaFinding]
    report.findings() -> impl Iterator<Item = &ZatcaFinding>
    ```

    `IssuanceReport` implements `serde::Serialize`.

    `evaluated_at` is the moment to check against, a [`Timestamp`](package.md#dates-and-times). Pass
    `Timestamp::now()` for now. The other languages use it if you leave the time out.

    `Debug` of the error lists the code, severity and location of each finding, without the messages, because a
    message can quote your invoice. That is also what `?` in `main` prints. Read the messages from `error.findings()`.

=== "Python"

    ```python
    signed.validate_for_issuance(
        position: ChainPosition,
        *,
        evaluated_at: datetime | str | None = None,
    ) -> LocallyValidatedInvoice

    validated.invoice: SignedInvoice
    validated.report: IssuanceReport
    validated.warnings: tuple[ZatcaFinding, ...]

    report.outcome: IssuanceOutcome  # PASSED, REJECTED or INCOMPLETE
    report.profile_report: ZatcaReport
    report.additional_findings: tuple[ZatcaFinding, ...]
    report.findings: tuple[ZatcaFinding, ...]  # also report.errors and report.warnings
    report.to_json() -> str
    report.to_dict() -> dict
    ```

=== "JavaScript"

    ```javascript
    signed.validateForIssuance(position, { evaluatedAt } = {}) // LocallyValidatedInvoice

    validated.invoice()  // SignedInvoice
    validated.report()   // IssuanceReport
    validated.warnings() // ZatcaFinding[]

    report.outcome            // 'Passed', 'Rejected' or 'Incomplete'
    report.profileReport      // ZatcaValidationReport
    report.additionalFindings // ZatcaFinding[]
    ```

    The report is a plain object, so `JSON.stringify` stores it.

    `evaluatedAt` is a `Date` or a string with a time zone.

=== "C#"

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

=== "Kotlin"

    ```kotlin
    signed.validateForIssuance(position: ChainPosition, evaluatedAt: OffsetDateTime? = null): LocallyValidatedInvoice

    validated.invoice(): SignedInvoice
    validated.report(): IssuanceReport
    validated.warnings: List<ZatcaFindingData>

    report.outcome: IssuanceOutcome // Passed, Rejected or Incomplete
    report.profileReport(): ZatcaValidationReport
    report.additionalFindings: List<ZatcaFindingData>
    report.toJson(): String
    ```

    `evaluatedAt` is a `java.time.OffsetDateTime`. Close the result, the invoice and both reports.
    They do not depend on each other. The findings have nothing to close.

=== "Java"

    ```java
    LocallyValidatedInvoice signed.validateForIssuance(ChainPosition position)
    LocallyValidatedInvoice signed.validateForIssuance(ChainPosition position, OffsetDateTime evaluatedAt)

    SignedInvoice validated.invoice()
    IssuanceReport validated.report()
    List<ZatcaFindingData> validated.getWarnings()

    IssuanceOutcome report.getOutcome() // Passed, Rejected or Incomplete
    ZatcaValidationReport report.profileReport()
    List<ZatcaFindingData> report.getAdditionalFindings()
    String report.toJson()
    ```

    `evaluatedAt` is a `java.time.OffsetDateTime`. Close the result, the invoice and both reports.
    They do not depend on each other. The findings have nothing to close.

=== "Dart"

    ```dart
    LocallyValidatedInvoice signed.validateForIssuance(ChainPosition position, {DateTime? evaluatedAt})

    SignedInvoice validated.invoice()
    IssuanceReport validated.report
    List<ZatcaFinding> validated.warnings

    IssuanceOutcome report.outcome // passed, rejected or incomplete
    ZatcaValidationReport report.profileReport
    List<ZatcaFinding> report.additionalFindings
    Map<String, Object?> report.toJson()
    ```

    Dispose the result and the invoice you read from it. They do not depend on each other.
    The call blocks until all the rules have run. In a Flutter app,
    [run it on another isolate](../guides/flutter.md#strict-check).

=== "C"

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

For a program, see the [guide](../guides/validation.md#before-you-send-an-invoice).

Success means that:

- every stage of the ZATCA check that applies to the invoice ran to the end, without errors
- the invoice has the counter and the previous hash of the chain position
- the certificate in the invoice has the seller's VAT number, permits this type of invoice (standard
  or simplified), and has not expired. For a self-billed invoice, it needs the *buyer's* VAT number.

The signature, the invoice hash and the QR code were already checked when you signed or read the
invoice, also for a standard one.

**It is still only a local check.** ZATCA can reject the invoice, and the check cannot tell whether
the certificate is trusted or revoked, or whether you used the chain position twice.

### The issuance report { #issuance-report }

The result and the error have the same report of the whole run. Store it as the record of what you
checked.

| Part | Meaning |
| --- | --- |
| Outcome | The verdict: {{ v("passed", "ISSUANCE") }}, {{ v("rejected", "ISSUANCE") }} if a check found an error, or {{ v("incomplete", "ISSUANCE") }} if the check stopped early and says nothing about the invoice |
| Profile report | The [report of the ZATCA check](#local-zatca-report), with the rules and the moment that were used |
| Additional findings | The findings about the counter and the certificate, [which ZATCA's SDK does not check](#when-it-fails) |

Only the outcome says whether the invoice passed. The profile report does not cover the counter or
the certificate, so it is valid for an invoice that was rejected because of them.

The JSON has `schema_version`, `outcome` (`passed`, `rejected` or `incomplete`), `profile_report` and
`additional_findings`.

You cannot get a locally validated invoice from a stored report: read the signed XML and check it again.

### When it fails

{% if slug == "rust" %}
`error.report()` is the [issuance report](#issuance-report), and `error.findings()` goes through all its
findings. `IssuanceValidationError::Invalid` is a rejected invoice. `IssuanceValidationError::Execution`
means that the check [could not finish](#when-a-check-could-not-finish): its report has the outcome
`Incomplete` and what was found until then, and its `source` says what stopped it.
{% else %}
{% if slug == "c" %}
The status is `FATOORA_VALIDATION`, and the [details](errors.md#issuance-validation) have every finding,
warnings too, and the [issuance report](#issuance-report).
{% else %}
You get an `IssuanceValidation{{ "Error" if slug in ("python", "javascript") else "Exception" }}`. `{{ "Findings" if slug == "csharp" else "getFindings()" if slug == "java" else "findings" }}`
has every finding, warnings too, and `{{ "Report" if slug == "csharp" else "getReport()" if slug == "java" else "report" }}` is the [issuance report](#issuance-report), with the outcome *rejected*.
{% endif %}
If the check [could not finish](#when-a-check-could-not-finish), you get the same error as from the
ordinary ZATCA check.
{% endif %}

ZATCA's SDK does not have these checks, so the ordinary ZATCA check does not report them:

| Code | Layer | Meaning |
| --- | --- | --- |
| `ICV_MISMATCH` | {{ v("invoice_counter", "VALIDATION_LAYER") }} | The invoice has another counter than the chain position |
| `CERTIFICATE_VAT_MISMATCH` | {{ v("certificate", "VALIDATION_LAYER") }} | The certificate belongs to another VAT number |
| `CERTIFICATE_INVOICE_TYPE_MISMATCH` | {{ v("certificate", "VALIDATION_LAYER") }} | The certificate does not permit this type of invoice |
| `CERTIFICATE_EXPIRED`, `CERTIFICATE_NOT_YET_VALID` | {{ v("certificate", "VALIDATION_LAYER") }} | The certificate is not valid at that moment |
| `CERTIFICATE_VAT_UNKNOWN`, `CERTIFICATE_INVOICE_TYPES_UNKNOWN` | {{ v("certificate", "VALIDATION_LAYER") }} | A warning: the certificate does not say, so nothing was compared |

Another previous hash is `PIH_MISMATCH`, from the ZATCA check. The
[evidence page](https://docs.fatoority.com/development/issuance-evidence/) has the sources.
{% endif %}

## When a check could not finish

Malformed XML, a document type declaration (DTD), a wrong option or a document that is too large
{{ "stops the command with exit code 3" if slug == "cli" else "is an error, not a report" }}.
{% if exists("reference/errors.md") %}
The details of the error can hold a partial report. See
[Errors](errors.md#local-zatca-execution-failures).
{% endif %}

## Limits { #limits }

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
