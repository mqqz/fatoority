# Invoice validation

Source: https://docs.fatoority.com/cli/reference/invoice-validation/

For a walkthrough, see the [validation guide](https://docs.fatoority.com/cli/guides/validation/).

## Checks

| Step | What it tells you |
| --- | --- |
| Check the schema | The XML has the structure of UBL 2.1 |
| Run the ZATCA check | The XML also passes the European and Saudi business rules, and its signature, QR code and previous invoice hash are right |

Signing an invoice does not check it against the business rules. No local check proves that
ZATCA will accept the invoice, or that the certificate is trusted or still in force.

## The schema check and the ZATCA check

Give both the whole XML, exactly as you will send it. They work offline.

```sh
fatoora validate --invoice invoice.xml
fatoora validate --invoice invoice.xml --profile zatca --format json
```

The first command checks only the schema. `--profile zatca` runs every check, and
`--format json` prints the report below.

The two commands do not use the same [exit codes](https://docs.fatoority.com/cli/reference/exit-codes/) for an invoice that is not valid.

## Options

Both options belong to the ZATCA check.

| Option | Value | Without it |
| --- | --- | --- |
| `--previous-invoice-hash` | The hash of the invoice before this one | The last stage cannot run, so the report is incomplete and not valid |
| `--evaluated-at` | The moment to check against, with its time zone, such as `2026-10-15T12:30:00+03:00` | The current time |

The library cannot know your earlier invoices, so take the hash from your own records.

The time zone of the moment does not matter. Dates on an invoice are in Riyadh time, and are read that way.

## The report

These are the fields of the JSON report.

| Field | Meaning |
| --- | --- |
| `is_valid` | Every stage ran, and there are no errors. Warnings are allowed. |
| `is_complete` | Every stage that applies ran to the end |
| `has_errors` | There is at least one error |
| `stages` | The stages, in the order below |
| `evaluated_at` | The moment the invoice was checked against |
| `profile` | The rules that were used, now `zatca-sdk-238-R3.4.8` |
| `schema_version` | The version of the report format, now `1` |

A report without errors can still be incomplete, so always look at
`is_valid`.

### Stages

| Field | Meaning |
| --- | --- |
| `stage` | Which stage it is |
| `status` | How far it got |
| `findings` | The problems it found |
| `evaluated_assertions` | The rules it ran |
| `provenance` | The rule file it used and its SHA-256, if any |

| Stage | What it checks |
| --- | --- |
| `xsd` | The structure of the XML |
| `cen` | The European business rules |
| `ksa` | The Saudi business rules |
| `signature` | The signature. Not for standard invoices. |
| `qr` | The QR code. Not for standard invoices. |
| `previous_invoice_hash` | The previous invoice hash, against the one you gave |

| Status | Meaning |
| --- | --- |
| `completed` | It ran to the end, and may have found errors |
| `not_run` | An earlier stage failed, so it was skipped |
| `not_applicable` | This invoice does not need it |
| `context_required` | You did not give the previous invoice hash |
| `evaluation_failed` | It stopped before the end |

### Findings

| Field | Meaning |
| --- | --- |
| `code` | The rule that failed, such as `BR-KSA-CL-02`. Use this in your code. |
| `severity` | `error` or `warning` |
| `message` | An explanation for people. The wording can change. |
| `layer` | `field_checks`, `xsd`, `business_rules`, `signature`, `qr` or `previous_invoice_hash` |
| `location` | The place: a field such as `line_items[0].quantity`, an XPath, or a line and column that start at 1 |
| `assertion_site` | The exact rule in the rule file, if known |

Some findings have no location. The codes for schema problems are `XSD_INVALID`, and for invoice
fields `FIELD_REQUIRED`, `FIELD_EMPTY`, `FIELD_INVALID_FORMAT`, `FIELD_OUT_OF_RANGE` and
`FIELD_MISMATCH`.

## When a check could not finish

Malformed XML, a document type declaration (DTD), a wrong option or a document that is too large
is an error with its own [exit code](https://docs.fatoority.com/cli/reference/exit-codes/), not a report.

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
