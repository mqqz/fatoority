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
    ./validation invoice.xml previous-hash.txt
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

## Before you send an invoice

{% if slug == "cli" %}
Send a signed invoice only if both of these commands end with exit code 0:
{% else %}
The report is for finding mistakes. As the last step before you store and send a signed invoice, use the
strict check instead:
{% endif %}

=== "CLI"

    ```sh
    fatoora qr-read --invoice signed.xml > /dev/null &&
      fatoora validate --invoice signed.xml --profile zatca --previous-invoice-hash "$PREVIOUS_HASH" &&
      echo "Local checks passed"
    ```

    You need the first one for a **standard** invoice: `qr-read` fails unless the signature, the stored
    invoice hash and the QR code match the invoice. The ZATCA check skips them for a standard invoice,
    so on its own it does not notice a change after signing.

    Neither command looks at the invoice counter or at the certificate. Compare the counter with your
    own records, and read the certificate's VAT number, invoice types and expiry date with
    `fatoora cert-info --cert certificate.pem`.

=== "Rust"

    ```rust
    let now = chrono::Utc::now().into();
    match Validator::new().validate_for_issuance(&signed, &position, now) {
        Ok(validated) => {
            for warning in validated.warnings() {
                println!("{}: {}", warning.code(), warning.message());
            }
            let invoice = validated.invoice(); // store its xml(), then send it
            let record = serde_json::json!(validated.report()); // what you checked
        }
        Err(error) => {
            for finding in error.findings() {
                eprintln!("{}: {}", finding.code(), finding.message());
            }
            let record = serde_json::json!(error.report()); // the same shape
        }
    }
    ```

=== "Python"

    ```python
    try:
        validated = signed.validate_for_issuance(position)
    except IssuanceValidationError as error:
        for finding in error.findings:
            print(finding.code, finding.message)
        raise
    for warning in validated.warnings:
        print(warning.code, warning.message)
    invoice = validated.invoice  # store its xml, then send it
    record = validated.report.to_json()  # what you checked; error.report has the same shape
    ```

=== "JavaScript"

    ```javascript
    try {
      const validated = signed.validateForIssuance(position);
      for (const warning of validated.warnings()) console.log(warning.code, warning.message);
      const invoice = validated.invoice(); // store its xml, then send it
      const record = JSON.stringify(validated.report()); // what you checked; error.report has the same shape
    } catch (error) {
      if (!(error instanceof IssuanceValidationError)) throw error;
      for (const finding of error.findings) console.error(finding.code, finding.message);
    }
    ```

=== "C#"

    ```csharp
    try
    {
        using var validated = signed.ValidateForIssuance(position);
        foreach (var warning in validated.Warnings)
            Console.WriteLine($"{warning.Code}: {warning.Message}");
        using var invoice = validated.Invoice(); // store its Xml, then send it
        using var report = validated.Report();
        var record = report.ToJson(); // what you checked; error.Report has the same shape
    }
    catch (IssuanceValidationException error)
    {
        foreach (var finding in error.Findings)
            Console.Error.WriteLine($"{finding.Code}: {finding.Message}");
    }
    ```

=== "Kotlin"

    ```kotlin
    try {
        signed.validateForIssuance(position).use { validated ->
            for (warning in validated.warnings) println("${warning.code}: ${warning.message}")
            val invoice = validated.invoice() // store its xml, then send it and close it
            val record = validated.report().use { it.toJson() } // what you checked; error.report has the same shape
        }
    } catch (error: IssuanceValidationException) {
        for (finding in error.findings) System.err.println("${finding.code}: ${finding.message}")
    }
    ```

=== "Java"

    ```java
    try (LocallyValidatedInvoice validated = signed.validateForIssuance(position);
         SignedInvoice invoice = validated.invoice()) {
        for (ZatcaFindingData warning : validated.getWarnings()) {
            System.out.println(warning.getCode() + ": " + warning.getMessage());
        }
        // Store invoice.getXml(), then send invoice.
        try (IssuanceReport report = validated.report()) {
            String record = report.toJson(); // what you checked; error.getReport() has the same shape
        }
    } catch (IssuanceValidationException error) {
        for (ZatcaFindingData finding : error.getFindings()) {
            System.err.println(finding.getCode() + ": " + finding.getMessage());
        }
    }
    ```

=== "Dart"

    ```dart
    try {
      final validated = signed.validateForIssuance(position);
      for (final warning in validated.warnings) {
        print('${warning.code}: ${warning.message}');
      }
      final invoice = validated.invoice(); // store its xml, then send it
      final record = jsonEncode(validated.report.toJson()); // what you checked; error.report has the same shape
      validated.dispose();
    } on IssuanceValidationException catch (error) {
      for (final finding in error.findings) {
        print('${finding.code}: ${finding.message}');
      }
    }
    ```

    The check runs all the rules before it returns. In a Flutter app,
    [run it on another isolate](flutter.md#strict-check).

=== "C"

    ```c
    FatooraError *error = NULL;
    FatooraLocallyValidatedInvoice *validated = NULL;
    FatooraStatus status = fatoora_signed_invoice_validate_for_issuance(
        signed_invoice, position, NULL, &validated, &error);
    if (status == FATOORA_OK) {
        /* The same XML as in signed_invoice: store it, then send it. */
        FatooraSignedInvoice *invoice = NULL;
        status = fatoora_locally_validated_invoice_invoice(validated, &invoice, &error);
        fatoora_signed_invoice_free(invoice);
    } else {
        /* The details of a failed check have every finding. */
        fprintf(stderr, "%s\n", fatoora_error_details_json(error));
    }
    fatoora_error_free(error);
    fatoora_locally_validated_invoice_free(validated);
    ```

{% if slug != "cli" %}
It fails unless the invoice passes the ZATCA check, has the right
[place in the chain](../reference/invoice-model.md#chain-position), and its certificate fits it.
The result and the error have the same [report](../reference/invoice-validation.md#issuance-report) to
store, with the outcome of the whole run.
See [check before issuing](../reference/invoice-validation.md#issuance) for the details.
{% endif %}

## Next

- [What local validation proves](../concepts/validation.md), and what only ZATCA can tell
- [Send the invoice to ZATCA](api.md)
- [Validation reference](../reference/invoice-validation.md)
