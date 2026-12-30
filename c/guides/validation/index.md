# Validate an invoice

Source: https://docs.fatoority.com/c/guides/validation/

Find mistakes before ZATCA does. Every check works offline. Which one you run depends on what you want to know:

| You want to | Use |
| --- | --- |
| Send an invoice | [The strict check](https://docs.fatoority.com/c/guides/validation/#before-you-send-an-invoice), which fails unless the invoice passes |
| See what is wrong with an invoice | [The ZATCA check](https://docs.fatoority.com/c/guides/validation/#run-the-zatca-check), which gives you a report |
| Know only that the XML has the right structure | [The schema check](https://docs.fatoority.com/c/guides/validation/#check-only-the-schema) |

You need [a project with the package installed](https://docs.fatoority.com/c/#set-up-a-project) and
a sample invoice:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/previous-hash.txt
```

## Run the ZATCA check

The ZATCA check runs the business rules and checks the signature, the QR code and the previous invoice hash.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/c/validation.c):

```c title="validation.c"
#include "fatoora.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char *read_text(const char *path) {
    FILE *file = fopen(path, "rb");
    if (!file) return NULL;
    char *text = NULL;
    if (fseek(file, 0, SEEK_END)) goto done;
    long size = ftell(file);
    if (size < 0 || size > 1024 * 1024) goto done;
    rewind(file);
    text = malloc((size_t)size + 1);
    if (!text) goto done;
    if (fread(text, 1, (size_t)size, file) != (size_t)size) {
        free(text);
        text = NULL;
    } else {
        text[size] = '\0';
    }
done:
    fclose(file);
    return text;
}

int main(int argc, char **argv) {
    if (argc != 2 && argc != 3) {
        fprintf(stderr, "Usage: %s invoice.xml [previous-hash.txt]\n",
                argv[0]);
        return 1;
    }
    FatooraError *error = NULL;
    char *xml = read_text(argv[1]);
    if (!xml) {
        fputs("Unable to read invoice XML.\n", stderr);
        return 1;
    }
    bool valid = false, complete = false;
    char *previous_hash = NULL, *json = NULL;
    FatooraZatcaValidationReport *report = NULL;
    FatooraStatus status = FATOORA_OK;
#define TRY(call) \
    do { \
        status = (call); \
        if (status != FATOORA_OK) goto cleanup; \
    } while (0)
    /* Validate original XML; parsing/reserializing would change the input. */
    if (argc == 3) {
        previous_hash = read_text(argv[2]);
        if (!previous_hash) {
            fputs("Unable to read the previous hash.\n", stderr);
            goto cleanup;
        }
        previous_hash[strcspn(previous_hash, "\r\n")] = '\0';
        /* The NULL is the time to check against: now. */
        TRY(fatoora_xml_validate_zatca_with_previous_invoice_hash(
            xml, previous_hash, NULL, &report, &error));
        TRY(fatoora_zatca_validation_report_is_valid(report, &valid, &error));
        TRY(fatoora_zatca_validation_report_is_complete(
            report, &complete, &error));
        TRY(fatoora_zatca_validation_report_to_json(report, &json, &error));
        puts(json);
        printf("valid: %s, complete: %s\n",
               valid ? "true" : "false", complete ? "true" : "false");
        /* Exit 0 means the report was produced, not that the invoice
           passed. */
        valid = true;
    } else {
        TRY(fatoora_xml_validate(xml, &valid, &error));
        printf("XSD valid: %s\n", valid ? "true" : "false");
    }
cleanup:
    if (status != FATOORA_OK)
        fprintf(stderr, "Error %d: %s\n", (int)status,
                fatoora_error_message(error));
    free(previous_hash);
    fatoora_string_free(json);
    fatoora_zatca_validation_report_free(report);
    free(xml);
    fatoora_error_free(error);
    return status == FATOORA_OK && valid ? 0 : 1;
}

```

Run it:

```sh
cc -std=c11 -Iinclude validation.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o validation
./validation invoice.xml previous-hash.txt
```

This sample is **not signed**, so the report lists signature and QR errors. That is
expected here. Run it on [an invoice you signed](https://docs.fatoority.com/c/guides/invoice-signing/) to see it pass.

The previous hash is the hash of the invoice before this one. In your
application, take it from your own records, not from the invoice you are checking.

## Read the report

| Result | What to do |
| --- | --- |
| Valid | Continue. Keep any warnings. |
| Not valid, with errors | Fix the invoice data. Each finding has a rule code and a message. |
| Not valid, but no errors | The check is incomplete. Usually the previous hash is missing. |

Check `fatoora_zatca_validation_report_is_valid` first,
then go through the findings of each stage.

## Before you send an invoice

**New in 0.9** The report is for finding mistakes, and it is easy to forget to read it. As the last step
before you store and send a signed invoice, use the strict check instead. It takes the signed invoice and its
[place in the chain](https://docs.fatoority.com/c/reference/invoice-model/#chain-position), and fails unless the invoice passes:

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

Besides the ZATCA check, it compares the invoice counter and the certificate with the invoice.
To keep a record of the check, store the [issuance report](https://docs.fatoority.com/c/reference/invoice-validation/#issuance-report).
The result and the error both have it.
See the [strict check](https://docs.fatoority.com/c/reference/invoice-validation/#issuance) for the details.

## Check only the schema

The schema check is quick, and tells you that the XML has the structure of UBL 2.1. It does not run the
business rules, so an invoice that passes can still be rejected.

Run the same program without the previous hash:

```sh
cc -std=c11 -Iinclude validation.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o validation
./validation invoice.xml
```

It prints `XSD valid: true`.

## Next

- [What local validation proves](https://docs.fatoority.com/c/concepts/validation/), and what only ZATCA can tell
- [Send the invoice to ZATCA](https://docs.fatoority.com/c/guides/api/)
- [Validation reference](https://docs.fatoority.com/c/reference/invoice-validation/)
