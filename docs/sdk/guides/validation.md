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

## Before you send an invoice

{% if slug == "cli" %}
Send a signed invoice only if the ZATCA check ends with exit code 0:
{% else %}
The report is for finding mistakes. As the last step before you store and send a signed invoice, use the
strict check instead:
{% endif %}

=== "CLI"

    ```sh
    fatoora validate --invoice signed.xml --profile zatca --previous-invoice-hash "$PREVIOUS_HASH" &&
      echo "Ready to send"
    ```

    This does not look at the invoice counter or at the certificate. Compare the counter with your
    own records, and read the certificate's VAT number, invoice types and expiry date with
    `fatoora cert-info --cert certificate.pem`.

=== "Rust"

    ```rust
    let now = chrono::Utc::now().into();
    let validated = Validator::new().validate_for_issuance(&signed, &position, now)?;
    for warning in validated.warnings() {
        println!("{}: {}", warning.finding.code, warning.finding.message);
    }
    let invoice = validated.invoice(); // store its xml(), then send it
    ```

=== "Python"

    ```python
    validated = signed.validate_for_issuance(position)
    for warning in validated.warnings:
        print(warning.code, warning.message)
    invoice = validated.invoice  # store its xml, then send it
    ```

=== "JavaScript"

    ```javascript
    const validated = signed.validateForIssuance(position);
    for (const warning of validated.warnings()) console.log(warning.code, warning.message);
    const invoice = validated.invoice(); // store its xml, then send it
    ```

=== "C#"

    ```csharp
    using var validated = signed.ValidateForIssuance(position);
    for (nuint i = 0; i < validated.WarningsLen; i++)
    {
        using var warning = validated.Warning(i);
        Console.WriteLine($"{warning.Code}: {warning.Message}");
    }
    using var invoice = validated.Invoice(); // store its Xml, then send it
    ```

=== "Kotlin"

    ```kotlin
    signed.validateForIssuance(position).use { validated ->
        for (i in 0 until validated.warningsLen.toLong()) {
            validated.warning(BigInteger.valueOf(i)).use { println("${it.code}: ${it.message}") }
        }
        val invoice = validated.invoice() // store its xml, then send it and close it
    }
    ```

=== "Java"

    ```java
    try (LocallyValidatedInvoice validated = signed.validateForIssuance(position);
         SignedInvoice invoice = validated.invoice()) {
        for (int i = 0; i < validated.getWarningsLen().intValue(); i++) {
            try (ZatcaFinding warning = validated.warning(BigInteger.valueOf(i))) {
                System.out.println(warning.getCode() + ": " + warning.getMessage());
            }
        }
        // Store invoice.getXml(), then send invoice.
    }
    ```

=== "Dart"

    ```dart
    final validated = signed.validateForIssuance(position);
    for (final warning in validated.warnings) {
      print('${warning.code}: ${warning.message}');
    }
    final invoice = validated.invoice(); // store its xml, then send it
    validated.dispose();
    ```

=== "C"

    ```c
    FatooraLocallyValidatedInvoice *validated = NULL;
    FatooraStatus status = fatoora_signed_invoice_validate_for_issuance(
        signed_invoice, position, NULL, &validated, &error);
    if (status == FATOORA_OK) {
        /* The same XML as in signed_invoice: store it, then send it. */
        FatooraSignedInvoice *invoice = NULL;
        status = fatoora_locally_validated_invoice_invoice(validated, &invoice, &error);
        fatoora_signed_invoice_free(invoice);
    }
    fatoora_locally_validated_invoice_free(validated);
    ```

{% if slug != "cli" %}
It fails unless the report is valid, the invoice has the right
[place in the chain](../reference/invoice-model.md#chain-position), and the certificate fits the invoice.
See [check before issuing](../reference/invoice-validation.md#issuance) for the details.
{% endif %}

## Next

- [What local validation proves](../concepts/validation.md), and what only ZATCA can tell
- [Send the invoice to ZATCA](api.md)
- [Validation reference](../reference/invoice-validation.md)
