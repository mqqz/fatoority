/* Build, sign and validate a ZATCA Phase 2 simplified invoice, offline. */
#include "fatoora.h"
#include <stdio.h>
#include <time.h>

/* Hash of the previous invoice from this device. A device's first invoice uses
   this fixed value; afterwards, store each invoice hash and pass it to the next. */
#define PREVIOUS_HASH "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ=="
#define TRY(call) do { status = (call); if (status != FATOORA_OK) goto cleanup; } while (0)

static int read_file(const char *path, char *text, size_t size) {
    FILE *file = fopen(path, "rb");
    if (!file) { perror(path); return 0; }
    text[fread(text, 1, size - 1, file)] = '\0';
    fclose(file);
    return 1;
}

/* 1. Build the invoice. Totals and VAT are calculated for you. */
static FatooraStatus build_invoice(FatooraFinalizedInvoice **invoice, FatooraError **error) {
    FatooraInvoiceBuilder *builder = NULL;
    FatooraAddress *address = NULL;
    FatooraPaymentMeans *cash = NULL;
    FatooraStatus status = FATOORA_OK;
    char now[32];
    time_t seconds = time(NULL);
    strftime(now, sizeof now, "%Y-%m-%dT%H:%M:%SZ", gmtime(&seconds));

    FatooraInvoiceOptions options = {.kind = FATOORA_TAX, .subtype = FATOORA_SIMPLIFIED};
    TRY(fatoora_invoice_builder_new(&options, &builder, error));
    TRY(fatoora_invoice_builder_set_id(builder, "INV-1001", error));
    /* Generate a new UUID for every invoice in your application. */
    TRY(fatoora_invoice_builder_set_uuid(builder, "8e6000cf-1a98-4174-b3e7-b5d5954bc10d", error));
    TRY(fatoora_invoice_builder_set_issue_datetime(builder, now, error));
    TRY(fatoora_invoice_builder_set_currency(builder, "SAR", error));
    TRY(fatoora_invoice_builder_set_invoice_counter(builder, 1, error));
    TRY(fatoora_invoice_builder_set_previous_invoice_hash(builder, PREVIOUS_HASH, error));
    TRY(fatoora_invoice_builder_set_vat_category(builder, FATOORA_VAT_STANDARD, error));

    FatooraAddressOptions location = {
        .country_code = "SA", .city = "Riyadh", .street = "King Fahd Road",
        .building_number = "1234", .postal_code = "12222",
        .additional_number = "5678", .district = "Olaya"
    };
    TRY(fatoora_address_new(&location, &address, error));
    FatooraPartyOptions seller = {
        .name = "Example Store", .address = address, .vat_id = "399999999900003",
        .other_id = "7003339333", .scheme = "CRN"
    };
    TRY(fatoora_invoice_builder_set_seller(builder, &seller, error));
    TRY(fatoora_payment_means_new("10", NULL, &cash, error)); /* 10 = cash */
    TRY(fatoora_invoice_builder_add_payment_means(builder, cash, error));
    FatooraLineItemOptions item = {
        .description = "Notebook", .quantity = "2", .unit_code = "PCE",
        .unit_price = "50", .vat_rate = "15", .category = FATOORA_VAT_STANDARD
    };
    TRY(fatoora_invoice_builder_add_line_item(builder, &item, error));
    TRY(fatoora_invoice_builder_build(builder, invoice, error));
cleanup:
    fatoora_payment_means_free(cash);
    fatoora_address_free(address);
    fatoora_invoice_builder_free(builder);
    return status;
}

int main(void) {
    static char certificate[16384], key[16384];
    if (!read_file("certificate.pem", certificate, sizeof certificate) ||
        !read_file("private-key.pem", key, sizeof key)) return 1;

    FatooraError *error = NULL;
    FatooraFinalizedInvoice *invoice = NULL;
    FatooraInvoiceTotals *totals = NULL;
    FatooraInvoiceSigner *signer = NULL;
    FatooraSignedInvoice *signed_invoice = NULL;
    FatooraZatcaValidationReport *report = NULL;
    char *net = NULL, *vat = NULL, *payable = NULL, *hash = NULL, *qr = NULL, *xml = NULL, *json = NULL;
    FILE *file = NULL;
    bool valid = false;
    FatooraStatus status = FATOORA_OK;
    int exit_code = 1;

    TRY(build_invoice(&invoice, &error));
    TRY(fatoora_finalized_invoice_totals(invoice, &totals, &error));
    TRY(fatoora_invoice_totals_line_extension(totals, &net, &error));
    TRY(fatoora_invoice_totals_tax_amount(totals, &vat, &error));
    TRY(fatoora_invoice_totals_payable_amount(totals, &payable, &error));
    printf("Net: %s SAR, VAT: %s SAR, payable: %s SAR\n", net, vat, payable);

    /* 2. Sign it. This adds the cryptographic stamp, the invoice hash and the QR code. */
    TRY(fatoora_invoice_signer_from_pem(certificate, key, &signer, &error));
    TRY(fatoora_invoice_signer_sign(signer, invoice, &signed_invoice, &error));
    TRY(fatoora_signed_invoice_invoice_hash(signed_invoice, &hash, &error));
    TRY(fatoora_signed_invoice_qr_code(signed_invoice, &qr, &error));
    TRY(fatoora_signed_invoice_xml(signed_invoice, &xml, &error));
    printf("Invoice hash: %s\nQR payload: %.32s...\n", hash, qr);

    /* 3. Validate locally: UBL schema, ZATCA business rules, signature, QR and hash chain. */
    TRY(fatoora_xml_validate_zatca(xml, "{\"previous_invoice_hash\":\"" PREVIOUS_HASH "\"}", &report, &error));
    TRY(fatoora_zatca_validation_report_is_valid(report, &valid, &error));
    if (!valid) {
        TRY(fatoora_zatca_validation_report_to_json(report, &json, &error));
        fprintf(stderr, "%s\nLocal ZATCA validation failed; nothing was saved\n", json);
        goto cleanup;
    }
    puts("Local ZATCA validation: passed");

    file = fopen("signed.xml", "wb");
    if (!file || fputs(xml, file) < 0) { perror("signed.xml"); goto cleanup; }
    puts("Saved signed.xml");
    exit_code = 0;
cleanup:
    if (status != FATOORA_OK) fprintf(stderr, "Error %d: %s\n", (int)status, fatoora_error_message(error));
    if (file) fclose(file);
    fatoora_string_free(json);
    fatoora_string_free(xml);
    fatoora_string_free(qr);
    fatoora_string_free(hash);
    fatoora_string_free(payable);
    fatoora_string_free(vat);
    fatoora_string_free(net);
    fatoora_zatca_validation_report_free(report);
    fatoora_signed_invoice_free(signed_invoice);
    fatoora_invoice_signer_free(signer);
    fatoora_invoice_totals_free(totals);
    fatoora_finalized_invoice_free(invoice);
    fatoora_error_free(error);
    return exit_code;
}
