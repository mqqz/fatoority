#include "fatoora.h"
#include <stdio.h>

#define TRY(call) \
    do { \
        status = (call); \
        if (status != FATOORA_OK) goto cleanup; \
    } while (0)

int main(void) {
    FatooraError *error = NULL;
    FatooraInvoiceBuilder *builder = NULL;
    FatooraChainPosition *position = NULL;
    FatooraAddress *address = NULL;
    FatooraPaymentMeans *cash = NULL;
    FatooraFinalizedInvoice *invoice = NULL;
    FatooraInvoiceTotals *totals = NULL;
    char *xml = NULL, *vat = NULL, *payable = NULL;
    FILE *file = NULL;
    FatooraStatus status = FATOORA_OK;
    int exit_code = 1;

    FatooraInvoiceOptions options = {
        .kind = FATOORA_TAX, .subtype = FATOORA_SIMPLIFIED
    };
    TRY(fatoora_invoice_builder_new(&options, &builder, &error));
    TRY(fatoora_invoice_builder_set_id(builder, "INV-1001", &error));
    TRY(fatoora_invoice_builder_set_uuid(
        builder, "8e6000cf-1a98-4174-b3e7-b5d5954bc10d", &error));
    TRY(fatoora_invoice_builder_set_issue_datetime(
        builder, "2026-10-26T12:00:00", &error));
    TRY(fatoora_invoice_builder_set_currency(builder, "SAR", &error));
    /* The device's first invoice. For the next one, use
       fatoora_chain_position_after. */
    TRY(fatoora_chain_position_first(&position, &error));
    TRY(fatoora_invoice_builder_set_chain_position(
        builder, position, &error));

    FatooraAddressOptions location = {
        .country_code = "SA", .city = "Riyadh", .street = "King Fahd Road",
        .building_number = "1234", .postal_code = "12222",
        .additional_number = "5678", .district = "Olaya"
    };
    TRY(fatoora_address_new(&location, &address, &error));
    FatooraPartyOptions seller = {
        .name = "Example Store", .address = address,
        .vat_id = "399999999900003",
        .other_id = "7003339333", .scheme = "CRN"
    };
    TRY(fatoora_invoice_builder_set_seller(builder, &seller, &error));
    TRY(fatoora_payment_means_new("10", NULL, &cash, &error)); /* 10 = cash */
    TRY(fatoora_invoice_builder_add_payment_means(builder, cash, &error));

    /* Amounts are exact decimal strings. */
    FatooraLineItemOptions item = {
        .description = "Notebook", .quantity = "2", .unit_code = "PCE",
        .unit_price = "50", .vat_rate = "15", .category = FATOORA_VAT_STANDARD
    };
    TRY(fatoora_invoice_builder_add_line_item(builder, &item, &error));

    TRY(fatoora_invoice_builder_build(builder, &invoice, &error));
    TRY(fatoora_finalized_invoice_xml(invoice, &xml, &error));
    TRY(fatoora_finalized_invoice_totals(invoice, &totals, &error));
    TRY(fatoora_invoice_totals_tax_amount(totals, &vat, &error));
    TRY(fatoora_invoice_totals_payable_amount(totals, &payable, &error));

    file = fopen("invoice.xml", "wb");
    if (!file || fputs(xml, file) < 0) {
        perror("invoice.xml");
        goto cleanup;
    }
    printf("VAT: %s SAR\nPayable: %s SAR\nSaved invoice.xml\n", vat, payable);
    exit_code = 0;
cleanup:
    if (status != FATOORA_OK) {
        fprintf(stderr, "Error %d: %s\n", (int)status,
                fatoora_error_message(error));
    }
    if (file) fclose(file);
    fatoora_string_free(payable);
    fatoora_string_free(vat);
    fatoora_string_free(xml);
    fatoora_invoice_totals_free(totals);
    fatoora_finalized_invoice_free(invoice);
    fatoora_payment_means_free(cash);
    fatoora_address_free(address);
    fatoora_chain_position_free(position);
    fatoora_invoice_builder_free(builder);
    fatoora_error_free(error);
    return exit_code;
}
