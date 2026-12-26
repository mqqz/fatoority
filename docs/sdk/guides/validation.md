---
title: "Validate a ZATCA Invoice{{ in_language }}"
description: Check an invoice against ZATCA's schema and business rules in {{ language }}, offline, and read the report.
---

# Validate an invoice

Find mistakes before ZATCA does. There are two checks, and both work offline:

- The **schema check** is quick and tells you the XML has the right structure.
- The **ZATCA check** runs the business rules and checks the signature, the QR code and the hash chain.

You need [{{ "the command line installed" if slug == "cli" else "a project with the package installed" }}](../index.md#set-up-a-project) and
a sample invoice:

=== "C"

    {{ files("signed.xml", "invoice.xml", "validation-options.json") }}

=== "Other languages"

    {{ files("signed.xml", "invoice.xml", "previous-hash.txt") }}

=== "Rust"

    {{ files("invoice.xml", "previous-hash.txt") }}

    The example prints the report as JSON, so add `serde_json`:

    ```sh
    cargo add serde_json
    ```

## Check the schema

=== "CLI"

    ```sh
    fatoora validate --invoice invoice.xml
    ```

    It prints `OK`.

=== "C"

    {{ example("validation", output="XSD valid: true") }}

=== "Other languages"

    {{ example("validation", output="XSD valid") }}

## Run the ZATCA check

=== "CLI"

    === "Linux, macOS"

        ```sh
        fatoora validate --invoice invoice.xml --profile zatca --format json \
          --previous-invoice-hash "$(cat previous-hash.txt)"
        ```

    === "PowerShell"

        ```powershell
        fatoora validate --invoice invoice.xml --profile zatca --format json `
          --previous-invoice-hash (Get-Content -Raw previous-hash.txt).Trim()
        ```

=== "C"

    ```sh
    ./validation invoice.xml validation-options.json
    ```

=== "Other languages"

    Run the same program with `--zatca`:

    ```sh
    {{ run("validation", "--zatca") }}
    ```

This sample is **not signed**, so the report lists signature and QR errors. That is
expected here. Run it on [an invoice you signed](invoice-signing.md) to see it pass.

The previous hash is the hash of the invoice before this one. In your
application, take it from your own records, not from the invoice you are checking.

## Read the report

{% if slug == "cli" %}
The exit code says it all: `0` valid, `2` rejected, `3` the check failed to run,
`4` incomplete. The JSON has the details.
{% endif %}

| Result | What to do |
| --- | --- |
| Valid | Continue. Keep any warnings. |
| Not valid, with errors | Fix the invoice data. Each finding has a rule code and a message. |
| Not valid, but no errors | The check is incomplete. Usually the previous hash is missing. |

=== "CLI"

    Read `is_valid`, `is_complete` and the findings in `stages`.

=== "Python"

    Check {{ api("ZatcaReport.is_valid") }} first, then loop over
    {{ api("ZatcaReport.errors") }}.

=== "Dart"

    Check {{ api("ZatcaValidationReport.is_valid") }} first, then loop over the findings in
    {{ api("ZatcaValidationReport.stages") }}. In a Flutter app, use
    {{ api("Xml.validate_zatca_async") }} so the screen stays responsive.

=== "Other languages"

    Check {{ api("ZatcaValidationReport.is_valid", python="ZatcaReport.is_valid") }} first,
    then go through the findings of each stage.

## Next

- [What local validation proves](../concepts/validation.md), and what only ZATCA can tell
- [Send the invoice to ZATCA](api.md)
- [Validation reference](../reference/invoice-validation.md)
