# Create an invoice

Source: https://docs.fatoority.com/c/guides/invoice-creation/

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [a project with the package installed](https://docs.fatoority.com/c/#set-up-a-project).

Save this file, or [download it](https://docs.fatoority.com/assets/examples/c/creation.c):

```c title="creation.c"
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

```

Run it:

```sh
cc -std=c11 -Iinclude creation.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o creation
./creation
```

You should see:

```text
VAT: 15 SAR
Payable: 115 SAR
Saved invoice.xml
```

## What you provide

- An ID of your own, such as `INV-1001`, and a new random UUID for each invoice.
- The issue time. Between midnight and 03:00 in Riyadh, the date in UTC is the day
  before; see [time of issue](https://docs.fatoority.com/c/reference/invoice-model/#issue-time).
- Its place in the chain: its counter, and the hash of the
  [invoice before it](https://docs.fatoority.com/c/concepts/e-invoicing/#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](https://docs.fatoority.com/c/reference/invoice-model/#chain-position).
- The seller, with a VAT number and address. A standard (B2B) invoice also needs the buyer.
- At least one item, with its price before VAT.

Pass amounts as decimal strings, such as `"50"`, so nothing is rounded on the way in.

## Next

- [Add discounts, other VAT rates and credit notes](https://docs.fatoority.com/c/guides/invoice-recipes/)
- [Sign the invoice](https://docs.fatoority.com/c/guides/invoice-signing/)
- [Every field you can set](https://docs.fatoority.com/c/reference/invoice-model/)
