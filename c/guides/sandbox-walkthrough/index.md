# Send your first sandbox invoice

Source: https://docs.fatoority.com/c/guides/sandbox-walkthrough/

You run one program that creates an invoice for SAR 115, signs it, checks it and
sends it to ZATCA's test system. First you run it offline, then for real.

## 1. Download the project

[Download the C project](https://docs.fatoority.com/assets/examples/journey/c.zip)

Extract it into an empty folder, open a terminal there, and prepare it:

This project is for Linux and macOS. Extract the `fatoora-ffi-*` archive from
[GitHub Releases](https://github.com/mqqz/fatoority/releases/tag/v0.9.0) into a
folder named `fatoora` inside the project, then:

```sh
make
```

**Read the program**

```c
/* One simplified invoice: create, sign, validate, report, inspect the result.
   For Linux and macOS. Build with: make FATOORA=/path/to/extracted/fatoora-ffi */
#define _POSIX_C_SOURCE 200809L
#include "fatoora.h"
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>

/* Edit these to match your sandbox device. After the first invoice, use a new ID, and the
   counter and hash of the last invoice. */
#define INVOICE_ID "SANDBOX-1001"
#define LAST_COUNTER 0 /* 0: there is no last invoice. */
#define LAST_HASH ""
static const FatooraAddressOptions SELLER_ADDRESS = {
    .country_code = "SA", .city = "Riyadh", .street = "King Fahd Road",
    .building_number = "1234", .postal_code = "12222",
    .additional_number = "5678", .district = "Olaya"
};
#define SELLER_NAME "Example Store"
#define SELLER_VAT_ID "399999999900003"
#define SELLER_CRN "7003339333"
#define SANDBOX FATOORA_NON_PRODUCTION /* Integration Sandbox only. */

#define TRY(call) do { status = (call); if (status != FATOORA_OK) goto cleanup; } while (0)

static char output[64]; /* runs/<uuid> */

static const char *required(const char *name) {
    const char *value = getenv(name);
    if (!value || !*value) { fprintf(stderr, "Stopped: Set %s first\n", name); exit(1); }
    return value;
}

static void read_pem(const char *path, char *text, size_t size) {
    FILE *file = fopen(path, "rb");
    if (!file) { perror(path); exit(1); }
    text[fread(text, 1, size - 1, file)] = '\0';
    fclose(file);
}

static FILE *create_file(const char *name) {
    char path[128];
    snprintf(path, sizeof path, "%s/%s", output, name);
    FILE *file = fopen(path, "wb");
    if (!file) { perror(path); exit(1); }
    return file;
}

static void save(const char *name, const char *text) {
    FILE *file = create_file(name);
    if (fputs(text, file) < 0 || fclose(file)) { perror(name); exit(1); }
}

/* Version 4 UUID from the system's random source. */
static void new_uuid(char text[37]) {
    unsigned char b[16];
    FILE *file = fopen("/dev/urandom", "rb");
    if (!file || fread(b, 1, sizeof b, file) != sizeof b) { perror("/dev/urandom"); exit(1); }
    fclose(file);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    snprintf(text, 37, "%02x%02x%02x%02x-%02x%02x-%02x%02x-%02x%02x-%02x%02x%02x%02x%02x%02x",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]);
}

static void put_json(FILE *file, const char *text) {
    if (!text) { fputs("null", file); return; }
    fputc('"', file);
    for (const unsigned char *c = (const unsigned char *)text; *c; c++) {
        if (*c == '"' || *c == '\\') fprintf(file, "\\%c", *c);
        else if (*c < 0x20) fprintf(file, "\\u%04x", *c);
        else fputc(*c, file);
    }
    fputc('"', file);
}

typedef FatooraStatus (*MessageAt)(const FatooraValidationResults *, size_t, FatooraValidationMessage **, FatooraError **);

static FatooraStatus put_messages(FILE *file, const char *label, const FatooraValidationResults *results,
                                  size_t count, MessageAt at, FatooraError **error) {
    FatooraValidationMessage *item = NULL;
    char *code = NULL, *message = NULL;
    FatooraStatus status = FATOORA_OK;
    fprintf(file, ",\n  \"%s\": [", label);
    for (size_t i = 0; i < count; i++) {
        TRY(at(results, i, &item, error));
        TRY(fatoora_validation_message_code(item, &code, error));
        TRY(fatoora_validation_message_message(item, &message, error));
        fputs(i ? ",\n    {\"code\": " : "\n    {\"code\": ", file);
        put_json(file, code);
        fputs(", \"message\": ", file);
        put_json(file, message);
        fputs("}", file);
        printf("%s: %s %s\n", label, code ? code : "", message ? message : "");
        fatoora_string_free(message);
        fatoora_string_free(code);
        fatoora_validation_message_free(item);
        item = NULL;
        code = message = NULL;
    }
    fputs("]", file);
cleanup:
    fatoora_string_free(message);
    fatoora_string_free(code);
    fatoora_validation_message_free(item);
    return status;
}

/* Save the response, then check whether ZATCA accepted the invoice. */
static FatooraStatus handle_response(const FatooraValidationResponse *response, FatooraError **error) {
    FatooraValidationResults *results = NULL;
    char *reporting = NULL, *validation = NULL;
    size_t infos = 0, warnings = 0, errors = 0;
    uint16_t http_status = 0;
    bool present = false;
    FatooraStatus status = FATOORA_OK;
    FILE *file = create_file("response.json");
    TRY(fatoora_validation_response_http_status(response, &http_status, &present, error));
    TRY(fatoora_validation_response_reporting_status_raw(response, &reporting, error));
    TRY(fatoora_validation_response_validation_results(response, &results, error));
    TRY(fatoora_validation_results_status_raw(results, &validation, error));
    TRY(fatoora_validation_results_info_len(results, &infos, error));
    TRY(fatoora_validation_results_warning_len(results, &warnings, error));
    TRY(fatoora_validation_results_error_len(results, &errors, error));
    printf("HTTP %d, reporting status: %s\n", http_status, reporting ? reporting : "none");
    fprintf(file, "{\n  \"http_status\": %d,\n  \"reporting_status\": ", http_status);
    put_json(file, reporting);
    fputs(",\n  \"validation_status\": ", file);
    put_json(file, validation);
    TRY(put_messages(file, "info", results, infos, fatoora_validation_results_info_message, error));
    TRY(put_messages(file, "warnings", results, warnings, fatoora_validation_results_warning_message, error));
    TRY(put_messages(file, "errors", results, errors, fatoora_validation_results_error_message, error));
    fputs("\n}\n", file);
    fflush(file);
    TRY(fatoora_validation_response_ensure_accepted(response, error)); /* HTTP 200 alone is insufficient. */
    puts("Sandbox reporting accepted. Keep any warnings in response.json.");
cleanup:
    fclose(file);
    fatoora_string_free(validation);
    fatoora_string_free(reporting);
    fatoora_validation_results_free(results);
    return status;
}

static FatooraStatus build_invoice(const char *uuid, const FatooraChainPosition *position,
                                   FatooraFinalizedInvoice **invoice, FatooraError **error) {
    FatooraInvoiceBuilder *builder = NULL;
    FatooraAddress *address = NULL;
    FatooraPaymentMeans *cash = NULL;
    FatooraStatus status = FATOORA_OK;
    char now[32];
    time_t seconds = time(NULL) + 3 * 60 * 60; /* Riyadh is three hours ahead of UTC. */
    strftime(now, sizeof now, "%Y-%m-%dT%H:%M:%S", gmtime(&seconds));
    FatooraInvoiceOptions options = {.kind = FATOORA_TAX, .subtype = FATOORA_SIMPLIFIED};
    FatooraLineItemOptions item = {
        .description = "دفتر", .quantity = "2", .unit_code = "PCE",
        .unit_price = "50", .vat_rate = "15", .category = FATOORA_VAT_STANDARD
    };
    TRY(fatoora_invoice_builder_new(&options, &builder, error));
    TRY(fatoora_invoice_builder_set_id(builder, INVOICE_ID, error));
    TRY(fatoora_invoice_builder_set_uuid(builder, uuid, error));
    TRY(fatoora_invoice_builder_set_issue_datetime(builder, now, error));
    TRY(fatoora_invoice_builder_set_currency(builder, "SAR", error));
    TRY(fatoora_invoice_builder_set_chain_position(builder, position, error));
    TRY(fatoora_address_new(&SELLER_ADDRESS, &address, error));
    FatooraPartyOptions seller = {
        .name = SELLER_NAME, .address = address, .vat_id = SELLER_VAT_ID,
        .other_id = SELLER_CRN, .scheme = "CRN"
    };
    TRY(fatoora_invoice_builder_set_seller(builder, &seller, error));
    TRY(fatoora_payment_means_new("10", NULL, &cash, error));
    TRY(fatoora_invoice_builder_add_payment_means(builder, cash, error));
    TRY(fatoora_invoice_builder_add_line_item(builder, &item, error));
    TRY(fatoora_invoice_builder_build(builder, invoice, error));
cleanup:
    fatoora_payment_means_free(cash);
    fatoora_address_free(address);
    fatoora_invoice_builder_free(builder);
    return status;
}

/* Check the invoice strictly and keep the report. If a check fails, the details of the error
   have every finding. */
static FatooraStatus validate(const FatooraSignedInvoice *invoice, const FatooraChainPosition *position,
                              FatooraError **error) {
    FatooraLocallyValidatedInvoice *validated = NULL;
    FatooraIssuanceReport *report = NULL;
    char *json = NULL;
    FatooraStatus status = fatoora_signed_invoice_validate_for_issuance(invoice, position, NULL, &validated, error);
    if (status != FATOORA_OK) {
        save("validation.json", fatoora_error_details_json(*error));
        return status;
    }
    TRY(fatoora_locally_validated_invoice_report(validated, &report, error));
    TRY(fatoora_issuance_report_to_json(report, &json, error));
    save("validation.json", json);
cleanup:
    fatoora_string_free(json);
    fatoora_issuance_report_free(report);
    fatoora_locally_validated_invoice_free(validated);
    return status;
}

static FatooraStatus report_invoice(const FatooraSignedInvoice *invoice, const char *token,
                                    const char *secret, FatooraError **error) {
    FatooraConfig *config = NULL;
    FatooraZatcaClient *client = NULL;
    FatooraProductionCsid *credentials = NULL;
    FatooraValidationResponse *response = NULL;
    FatooraStatus status = FATOORA_OK;
    TRY(fatoora_config_new(SANDBOX, &config, error));
    TRY(fatoora_zatca_client_new(config, &client, error));
    TRY(fatoora_production_csid_new(SANDBOX, NULL, token, secret, &credentials, error));
    TRY(fatoora_zatca_client_report_simplified_invoice(client, invoice, credentials,
        "en", &response, error));
    TRY(handle_response(response, error));
cleanup:
    fatoora_validation_response_free(response);
    fatoora_production_csid_free(credentials);
    fatoora_zatca_client_free(client);
    fatoora_config_free(config);
    return status;
}

int main(int argc, char **argv) {
    bool submit = argc == 2 && !strcmp(argv[1], "--submit");
    if (argc > 1 && !submit) { fprintf(stderr, "Usage: %s [--submit]\n", argv[0]); return 1; }
    /* Read credentials before creating an invoice; never write them into artifacts. */
    static char certificate[16384], key[16384];
    read_pem(required("ZATCA_CERT_PATH"), certificate, sizeof certificate);
    read_pem(required("ZATCA_KEY_PATH"), key, sizeof key);
    const char *token = submit ? required("ZATCA_TOKEN") : NULL;
    const char *secret = submit ? required("ZATCA_SECRET") : NULL;

    char uuid[37];
    new_uuid(uuid);
    snprintf(output, sizeof output, "runs/%s", uuid);
    if ((mkdir("runs", 0777) && errno != EEXIST) || mkdir(output, 0777)) { perror(output); return 1; }
    printf("Artifacts: %s\n", output);

    FatooraError *error = NULL;
    FatooraChainPosition *position = NULL;
    FatooraFinalizedInvoice *invoice = NULL;
    FatooraInvoiceSigner *signer = NULL;
    FatooraSignedInvoice *signed_invoice = NULL;
    char *xml = NULL, *signed_xml = NULL;
    FatooraStatus status = FATOORA_OK;
    int exit_code = 1;

    if (LAST_COUNTER) TRY(fatoora_chain_position_after(LAST_COUNTER, LAST_HASH, &position, &error));
    else TRY(fatoora_chain_position_first(&position, &error));
    TRY(build_invoice(uuid, position, &invoice, &error));
    TRY(fatoora_finalized_invoice_xml(invoice, &xml, &error));
    save("invoice.xml", xml);
    puts("Created: SAR 100 net + SAR 15 VAT = SAR 115 payable");

    TRY(fatoora_invoice_signer_from_pem(certificate, key, &signer, &error));
    TRY(fatoora_invoice_signer_sign(signer, invoice, &signed_invoice, &error));
    TRY(fatoora_signed_invoice_xml(signed_invoice, &signed_xml, &error));
    save("signed.xml", signed_xml);

    TRY(validate(signed_invoice, position, &error));
    puts("Local validation passed; inspect validation.json for warnings");
    if (submit) TRY(report_invoice(signed_invoice, token, secret, &error));
    else puts("Local run complete. No reporting request sent. Use --submit with sandbox credentials.");
    exit_code = 0;
cleanup:
    if (status != FATOORA_OK) {
        fprintf(stderr, "Stopped: %s\n%s\n", fatoora_error_message(error), fatoora_error_details_json(error));
        fputs("No automatic retry. Inspect saved artifacts before another run.\n", stderr);
    }
    fatoora_string_free(signed_xml);
    fatoora_string_free(xml);
    fatoora_signed_invoice_free(signed_invoice);
    fatoora_invoice_signer_free(signer);
    fatoora_finalized_invoice_free(invoice);
    fatoora_chain_position_free(position);
    fatoora_error_free(error);
    return exit_code;
}

```

## 2. Run it offline

Use the public practice certificate first. Nothing is sent.

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

**Linux, macOS**

```sh
export ZATCA_CERT_PATH=certificate.pem
export ZATCA_KEY_PATH=private-key.pem
./journey
```

You should see:

```text
Artifacts: runs/<uuid>
Created: SAR 100 net + SAR 15 VAT = SAR 115 payable
Local validation passed; inspect validation.json for warnings
Local run complete. No reporting request sent. Use --submit with sandbox credentials.
```

The invoice is in `runs/<uuid>/signed.xml`.

If a check fails, for example because the VAT number is not the one in the certificate, the program
stops and prints the code of each error. `runs/<uuid>/validation.json` has
the details of the error, with every finding and the report.

## 3. Get sandbox credentials

Follow [get credentials](https://docs.fatoority.com/c/guides/api/#get-credentials) with the sandbox. You end up with:

| You need | Where it comes from |
| --- | --- |
| Token | `binarySecurityToken` in the final response |
| Secret | `secret` in the final response |

ZATCA's [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
(PDF) shows the portal's screens.

Keep the practice certificate and key. The sandbox does not issue a final certificate for your own
key: everyone gets this sample, so only its key can sign. In simulation and production you
[sign with the certificate in your credentials](https://docs.fatoority.com/c/guides/api/#use-the-certificate).

## 4. Send it to ZATCA

Set the token and secret:

**Linux, macOS**

```sh
export ZATCA_TOKEN='...'
export ZATCA_SECRET='...'
./journey --submit
```

When ZATCA accepts the invoice, the last line is:

```text
Sandbox reporting accepted. Keep any warnings in response.json.
```

ZATCA's full response is in `response.json`, next to the invoice. For anything else,
see [what each result means](https://docs.fatoority.com/c/guides/api/#read-the-result) and
[common errors](https://docs.fatoority.com/c/guides/troubleshooting/).

## Send another one

Before the next run, change these at the top of `main.c`:

- `INVOICE_ID`: a new number
- `LAST_COUNTER`: the counter of the last invoice, `1` for the second run
- `LAST_HASH`: its hash, from `fatoora_signed_invoice_invoice_hash`

In a real application your database does this for you.

## What the sandbox cannot show

The sandbox checks the form of your requests but keeps no state about your devices or invoices, so
some of your code never runs there. Test these parts in [simulation](https://docs.fatoority.com/c/guides/go-live/) before production.

| | The sandbox | Expected in simulation and production | So you cannot test here |
| --- | --- | --- | --- |
| The same invoice twice | Accepts it again, as if it were new | Return HTTP 208 for a clearance and HTTP 409 for a report of a simplified invoice, for 24 hours | What your code does with a [duplicate](https://docs.fatoority.com/c/reference/send-again/), and sending an invoice again after a lost response |
| The cleared invoice | Has the public sample certificate, and a signature that is not from its key | Has ZATCA's signature | [Checking the signature](https://docs.fatoority.com/c/reference/cleared-invoices/) of a cleared invoice. It always fails here. Matching it with your invoice works. |
| The production certificate | The same sample for everyone, whatever key your CSR has | A certificate for the key of your CSR | Signing with your own key and the certificate from your credentials |
| A renewal | Returns the final credentials at once | Returns HTTP 428 with compliance credentials. You run the compliance checks and then ask for the final ones. | The [steps of a renewal](https://docs.fatoority.com/c/reference/credentials/#renewal) |
| An old invoice | A simplified invoice with an issue time 30 hours ago got no warning | Warn with `BR-KSA-98` after 24 hours | That your invoices arrive in time |

The first column is what we saw in sandbox calls with synthetic data in December 2026. ZATCA can change
the sandbox, and does not document these points. The second column is from ZATCA's documents and
announcements, not from calls of our own. The announcement about duplicates only names production. The pages on
[cleared invoices](https://docs.fatoority.com/development/cleared-invoice-evidence/), [renewals](https://docs.fatoority.com/development/renewal-evidence/)
and [credentials](https://docs.fatoority.com/development/binary-security-token-evidence/) have the sources.

## Next

- [Clear a standard (B2B) invoice](https://docs.fatoority.com/c/guides/api/#clear-a-standard-invoice)
- [Go live](https://docs.fatoority.com/c/guides/go-live/)
