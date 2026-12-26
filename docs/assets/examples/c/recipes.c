/* Pricing, VAT, credit note and prepayment recipes. Each helper adds to creation.c:
   call it from main with TRY(add_pack_line(builder, &error)); */
#include "fatoora.h"
#include <stdio.h>
#include <string.h>

#define TRY(call) do { status = (call); if (status != FATOORA_OK) goto cleanup; } while (0)

/* --8<-- [start:price-per-pack] */
static FatooraStatus add_pack_line(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraLineItemBuilder *line = NULL;
    FatooraAdjustment *amount = NULL, *discount = NULL;
    FatooraInvoiceLineItem *item = NULL;
    FatooraStatus status = FATOORA_OK;
    TRY(fatoora_line_item_builder_new(&line, error));
    TRY(fatoora_line_item_builder_set_item_name(line, "Notebook", error));
    TRY(fatoora_line_item_builder_set_invoiced_quantity(line, "25", error));
    TRY(fatoora_line_item_builder_set_invoiced_quantity_unit_code(line, "PCE", error));
    TRY(fatoora_line_item_builder_set_item_net_price(line, "100", error)); /* SAR 100 for ... */
    TRY(fatoora_line_item_builder_set_item_price_base_quantity(line, "10", error)); /* ... every 10 units */
    TRY(fatoora_line_item_builder_set_vat_category(line, FATOORA_VAT_STANDARD, error));
    TRY(fatoora_line_item_builder_set_vat_rate(line, "15", error));
    TRY(fatoora_adjustment_amount("10", &amount, error));
    TRY(fatoora_adjustment_with_reason(amount, "Volume discount", NULL, &discount, error));
    TRY(fatoora_line_item_builder_add_allowance(line, discount, error));
    TRY(fatoora_line_item_builder_build(line, &item, error));
    TRY(fatoora_invoice_builder_add_item(builder, item, error));
cleanup:
    fatoora_invoice_line_item_free(item);
    fatoora_adjustment_free(discount);
    fatoora_adjustment_free(amount);
    fatoora_line_item_builder_free(line);
    return status;
}
/* --8<-- [end:price-per-pack] */

/* --8<-- [start:document-discount] */
static FatooraStatus add_discount(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraAdjustment *amount = NULL, *discount = NULL;
    FatooraTaxExemption *none = NULL; /* The discount is standard-rated. */
    FatooraStatus status = FATOORA_OK;
    TRY(fatoora_adjustment_amount("10", &amount, error));
    TRY(fatoora_adjustment_with_reason(amount, "Loyalty discount", NULL, &discount, error));
    TRY(fatoora_tax_exemption_new(NULL, NULL, &none, error));
    TRY(fatoora_invoice_builder_add_allowance(builder, discount, FATOORA_VAT_STANDARD, "15", none, error));
cleanup:
    fatoora_tax_exemption_free(none);
    fatoora_adjustment_free(discount);
    fatoora_adjustment_free(amount);
    return status;
}
/* --8<-- [end:document-discount] */

/* --8<-- [start:mixed-vat] */
static FatooraStatus add_medicine(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraTaxExemption *exemption = NULL;
    FatooraStatus status = FATOORA_OK;
    FatooraLineItemOptions medicine = {
        .description = "Medicine", .quantity = "1", .unit_code = "PCE",
        .unit_price = "50", .vat_rate = "0", .category = FATOORA_VAT_ZERO
    };
    TRY(fatoora_invoice_builder_add_line_item(builder, &medicine, error));
    TRY(fatoora_tax_exemption_new("VATEX-SA-35", "Medicines and medical equipment", &exemption, error));
    TRY(fatoora_invoice_builder_add_tax_exemption(builder, FATOORA_VAT_ZERO, "0", exemption, error));
cleanup:
    fatoora_tax_exemption_free(exemption);
    return status;
}
/* --8<-- [end:mixed-vat] */

static FatooraStatus new_credit_note(FatooraInvoiceBuilder **builder, FatooraError **error) {
    /* --8<-- [start:credit-note] */
    FatooraInvoiceOptions options = {
        .kind = FATOORA_CREDIT_NOTE, .subtype = FATOORA_SIMPLIFIED,
        .original_id = "INV-1001", .reason = "Return of goods"
    };
    /* --8<-- [end:credit-note] */
    return fatoora_invoice_builder_new(&options, builder, error);
}

/* --8<-- [start:prepayment] */
static FatooraStatus add_advance(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraInvoiceLineItem *line = NULL, *referenced = NULL, *advance = NULL;
    FatooraOriginalInvoiceRef *original = NULL;
    FatooraTaxExemption *none = NULL;
    FatooraVatBreakdown *paid = NULL;
    FatooraStatus status = FATOORA_OK;
    TRY(fatoora_invoice_line_item_new("Advance payment", "0", "PCE", "0", "15", FATOORA_VAT_STANDARD, &line, error));
    TRY(fatoora_original_invoice_ref_new("PRE-1001", "b2a43c49-3aab-4e3b-9d67-0da45a5e33cc",
        "2026-10-25", "09:00:00Z", "386", &original, error));
    TRY(fatoora_invoice_line_item_with_document_reference(line, original, &referenced, error));
    TRY(fatoora_tax_exemption_new(NULL, NULL, &none, error));
    TRY(fatoora_vat_breakdown_new(FATOORA_VAT_STANDARD, "15", "20", "3", none, &paid, error));
    TRY(fatoora_invoice_line_item_with_tax_subtotal(referenced, paid, &advance, error));
    TRY(fatoora_invoice_builder_add_item(builder, advance, error));
    TRY(fatoora_invoice_builder_set_prepaid_amount(builder, "23", error));
cleanup:
    fatoora_vat_breakdown_free(paid);
    fatoora_tax_exemption_free(none);
    fatoora_original_invoice_ref_free(original);
    fatoora_invoice_line_item_free(advance);
    fatoora_invoice_line_item_free(referenced);
    fatoora_invoice_line_item_free(line);
    return status;
}
/* --8<-- [end:prepayment] */

static FatooraStatus add_notebooks(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraLineItemOptions item = {
        .description = "Notebook", .quantity = "2", .unit_code = "PCE",
        .unit_price = "50", .vat_rate = "15", .category = FATOORA_VAT_STANDARD
    };
    return fatoora_invoice_builder_add_line_item(builder, &item, error);
}

static FatooraStatus new_invoice(FatooraInvoiceBuilder **builder, FatooraError **error) {
    FatooraInvoiceOptions options = {.kind = FATOORA_TAX, .subtype = FATOORA_SIMPLIFIED};
    return fatoora_invoice_builder_new(&options, builder, error);
}

static FatooraStatus set_header(FatooraInvoiceBuilder *builder, FatooraError **error) {
    FatooraAddress *address = NULL;
    FatooraPaymentMeans *cash = NULL;
    FatooraStatus status = FATOORA_OK;
    FatooraAddressOptions location = {
        .country_code = "SA", .city = "Riyadh", .street = "King Fahd Road",
        .building_number = "1234", .postal_code = "12222",
        .additional_number = "5678", .district = "Olaya"
    };
    TRY(fatoora_invoice_builder_set_id(builder, "INV-1002", error));
    TRY(fatoora_invoice_builder_set_uuid(builder, "0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11", error));
    TRY(fatoora_invoice_builder_set_issue_datetime(builder, "2026-10-26T09:30:00Z", error));
    TRY(fatoora_invoice_builder_set_currency(builder, "SAR", error));
    TRY(fatoora_invoice_builder_set_invoice_counter(builder, 2, error));
    TRY(fatoora_invoice_builder_set_previous_invoice_hash(builder,
        "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==", error));
    TRY(fatoora_invoice_builder_set_vat_category(builder, FATOORA_VAT_STANDARD, error));
    TRY(fatoora_address_new(&location, &address, error));
    FatooraPartyOptions seller = {.name = "Example Store", .address = address, .vat_id = "399999999900003"};
    TRY(fatoora_invoice_builder_set_seller(builder, &seller, error));
    TRY(fatoora_payment_means_new("10", NULL, &cash, error));
    TRY(fatoora_invoice_builder_add_payment_means(builder, cash, error));
cleanup:
    fatoora_payment_means_free(cash);
    fatoora_address_free(address);
    return status;
}

typedef FatooraStatus (*Create)(FatooraInvoiceBuilder **, FatooraError **);
typedef FatooraStatus (*Add)(FatooraInvoiceBuilder *, FatooraError **);

/* Build one invoice, print its totals and compare them with the expected text. */
static int check(const char *name, Create create, Add first, Add second, const char *expected) {
    FatooraError *error = NULL;
    FatooraInvoiceBuilder *builder = NULL;
    FatooraFinalizedInvoice *invoice = NULL;
    FatooraInvoiceTotals *totals = NULL;
    char *vat = NULL, *payable = NULL, line[128];
    FatooraStatus status = FATOORA_OK;
    int failed = 1;
    TRY(create(&builder, &error));
    TRY(set_header(builder, &error));
    TRY(first(builder, &error));
    if (second) TRY(second(builder, &error));
    TRY(fatoora_invoice_builder_build(builder, &invoice, &error));
    TRY(fatoora_finalized_invoice_totals(invoice, &totals, &error));
    TRY(fatoora_invoice_totals_tax_amount(totals, &vat, &error));
    TRY(fatoora_invoice_totals_payable_amount(totals, &payable, &error));
    snprintf(line, sizeof line, "%s: VAT %s, payable %s", name, vat, payable);
    puts(line);
    failed = strcmp(line, expected) != 0;
cleanup:
    if (status != FATOORA_OK) fprintf(stderr, "%s: %s\n", name, fatoora_error_message(error));
    fatoora_string_free(payable);
    fatoora_string_free(vat);
    fatoora_invoice_totals_free(totals);
    fatoora_finalized_invoice_free(invoice);
    fatoora_invoice_builder_free(builder);
    fatoora_error_free(error);
    return failed;
}

int main(void) {
    int failed = 0;
    failed |= check("price-per-pack", new_invoice, add_pack_line, NULL, "price-per-pack: VAT 36, payable 276");
    failed |= check("document-discount", new_invoice, add_notebooks, add_discount, "document-discount: VAT 13.5, payable 103.5");
    failed |= check("mixed-vat", new_invoice, add_notebooks, add_medicine, "mixed-vat: VAT 15, payable 165");
    failed |= check("credit-note", new_credit_note, add_notebooks, NULL, "credit-note: VAT 15, payable 115");
    failed |= check("prepayment", new_invoice, add_notebooks, add_advance, "prepayment: VAT 15, payable 92");
    return failed;
}
