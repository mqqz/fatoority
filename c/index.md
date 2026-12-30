# ZATCA Phase 2 SDK for C and C++

Source: https://docs.fatoority.com/c/

Create, sign and validate a Saudi e-invoice (ZATCA Phase 2, Fatoora) in a few
minutes. This runs on your computer. You need no ZATCA account and no internet
connection after the install.

## Set up a project

Download the `fatoora-ffi-*` archive for your platform from
[GitHub Releases](https://github.com/mqqz/fatoority/releases/tag/v0.9.0) and
extract it. On Linux:

```sh
curl -LO https://github.com/mqqz/fatoority/releases/download/v0.9.0/fatoora-ffi-x86_64-unknown-linux-gnu.tar.gz
mkdir zatca-demo && tar -xzf fatoora-ffi-x86_64-unknown-linux-gnu.tar.gz -C zatca-demo
cd zatca-demo
```

For C++, see [the C++ headers](https://docs.fatoority.com/c/reference/cpp/).

Then download a practice certificate and key. They are public, so use them only
for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Your first invoice

This sells two notebooks at SAR 50 each, plus 15% VAT.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/sdk/c/quickstart.c):

```c title="quickstart.c"
/* Build, sign and validate a ZATCA Phase 2 simplified invoice, offline. */
#include "fatoora.h"
#include <stdio.h>
#include <time.h>

#define TRY(call) \
    do { \
        status = (call); \
        if (status != FATOORA_OK) goto cleanup; \
    } while (0)

static int read_file(const char *path, char *text, size_t size) {
    FILE *file = fopen(path, "rb");
    if (!file) { perror(path); return 0; }
    text[fread(text, 1, size - 1, file)] = '\0';
    fclose(file);
    return 1;
}

/* 1. Build the invoice. Totals and VAT are calculated for you. */
static FatooraStatus build_invoice(const FatooraChainPosition *position,
                                   FatooraFinalizedInvoice **invoice,
                                   FatooraError **error) {
    FatooraInvoiceBuilder *builder = NULL;
    FatooraAddress *address = NULL;
    FatooraPaymentMeans *cash = NULL;
    FatooraStatus status = FATOORA_OK;
    char now[32];
    /* Riyadh is three hours ahead of UTC. */
    time_t seconds = time(NULL) + 3 * 60 * 60;
    strftime(now, sizeof now, "%Y-%m-%dT%H:%M:%S", gmtime(&seconds));

    FatooraInvoiceOptions options = {
        .kind = FATOORA_TAX, .subtype = FATOORA_SIMPLIFIED
    };
    TRY(fatoora_invoice_builder_new(&options, &builder, error));
    TRY(fatoora_invoice_builder_set_id(builder, "INV-1001", error));
    /* Generate a new UUID for every invoice in your application. */
    TRY(fatoora_invoice_builder_set_uuid(
        builder, "8e6000cf-1a98-4174-b3e7-b5d5954bc10d", error));
    TRY(fatoora_invoice_builder_set_issue_datetime(builder, now, error));
    TRY(fatoora_invoice_builder_set_currency(builder, "SAR", error));
    TRY(fatoora_invoice_builder_set_chain_position(builder, position, error));

    FatooraAddressOptions location = {
        .country_code = "SA", .city = "Riyadh", .street = "King Fahd Road",
        .building_number = "1234", .postal_code = "12222",
        .additional_number = "5678", .district = "Olaya"
    };
    TRY(fatoora_address_new(&location, &address, error));
    FatooraPartyOptions seller = {
        .name = "Example Store", .address = address,
        .vat_id = "399999999900003",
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
    FatooraChainPosition *position = NULL;
    FatooraFinalizedInvoice *invoice = NULL;
    FatooraInvoiceTotals *totals = NULL;
    FatooraInvoiceSigner *signer = NULL;
    FatooraSignedInvoice *signed_invoice = NULL;
    FatooraLocallyValidatedInvoice *validated = NULL;
    FatooraZatcaFinding *warning = NULL;
    char *net = NULL, *vat = NULL, *payable = NULL;
    char *hash = NULL, *qr = NULL, *xml = NULL;
    char *code = NULL, *message = NULL;
    size_t warnings = 0;
    FILE *file = NULL;
    FatooraStatus status = FATOORA_OK;
    int exit_code = 1;

    /* The place of this invoice in the chain of the device. After the first
       one, store the counter and hash of each invoice, and use
       fatoora_chain_position_after. */
    TRY(fatoora_chain_position_first(&position, &error));
    TRY(build_invoice(position, &invoice, &error));
    TRY(fatoora_finalized_invoice_totals(invoice, &totals, &error));
    TRY(fatoora_invoice_totals_line_extension(totals, &net, &error));
    TRY(fatoora_invoice_totals_tax_amount(totals, &vat, &error));
    TRY(fatoora_invoice_totals_payable_amount(totals, &payable, &error));
    printf("Net: %s SAR, VAT: %s SAR, payable: %s SAR\n", net, vat, payable);

    /* 2. Sign it. This adds the cryptographic stamp, the invoice hash and
       the QR code. */
    TRY(fatoora_invoice_signer_from_pem(certificate, key, &signer, &error));
    TRY(fatoora_invoice_signer_sign(
        signer, invoice, &signed_invoice, &error));
    TRY(fatoora_signed_invoice_invoice_hash(signed_invoice, &hash, &error));
    TRY(fatoora_signed_invoice_qr_code(signed_invoice, &qr, &error));
    TRY(fatoora_signed_invoice_xml(signed_invoice, &xml, &error));
    printf("Invoice hash: %s\nQR payload: %.32s...\n", hash, qr);

    /* 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
       hash chain and certificate. If a check fails, the details of the error
       have every finding. */
    status = fatoora_signed_invoice_validate_for_issuance(
        signed_invoice, position, NULL, &validated, &error);
    if (status != FATOORA_OK) {
        fprintf(stderr,
                "%s\nLocal ZATCA validation failed; nothing was saved\n",
                fatoora_error_details_json(error));
        goto cleanup;
    }
    TRY(fatoora_locally_validated_invoice_warnings_len(
        validated, &warnings, &error));
    for (size_t i = 0; i < warnings; i++) {
        TRY(fatoora_locally_validated_invoice_warning(
            validated, i, &warning, &error));
        TRY(fatoora_zatca_finding_code(warning, &code, &error));
        TRY(fatoora_zatca_finding_message(warning, &message, &error));
        printf("Warning: %s %s\n", code, message);
        fatoora_string_free(message);
        fatoora_string_free(code);
        fatoora_zatca_finding_free(warning);
        code = message = NULL;
        warning = NULL;
    }
    puts("Local ZATCA validation: passed");

    file = fopen("signed.xml", "wb");
    if (!file || fputs(xml, file) < 0) { perror("signed.xml"); goto cleanup; }
    puts("Saved signed.xml");
    exit_code = 0;
cleanup:
    if (status != FATOORA_OK) {
        fprintf(stderr, "Error %d: %s\n", (int)status,
                fatoora_error_message(error));
    }
    if (file) fclose(file);
    fatoora_string_free(message);
    fatoora_string_free(code);
    fatoora_zatca_finding_free(warning);
    fatoora_string_free(xml);
    fatoora_string_free(qr);
    fatoora_string_free(hash);
    fatoora_string_free(payable);
    fatoora_string_free(vat);
    fatoora_string_free(net);
    fatoora_locally_validated_invoice_free(validated);
    fatoora_signed_invoice_free(signed_invoice);
    fatoora_invoice_signer_free(signer);
    fatoora_invoice_totals_free(totals);
    fatoora_finalized_invoice_free(invoice);
    fatoora_chain_position_free(position);
    fatoora_error_free(error);
    return exit_code;
}

```

Run it:

```sh
cc -std=c11 -Iinclude quickstart.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o quickstart
./quickstart
```

You should see:

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

`signed.xml` is a complete Phase 2 invoice, with its signature, hash and QR code.
Your hash will be different, because every invoice has its own ID and time.

## What happened

1. You gave the seller and the items, and fatoority calculated the VAT and wrote the XML.
2. Signing added the signature, the hash and the QR code.
3. The strict check ran all of ZATCA's business rules on your computer. It also compared the
   invoice with the certificate and with its place in the chain.

Nothing was sent to ZATCA. [How e-invoicing works](https://docs.fatoority.com/c/concepts/e-invoicing/) explains the
signature, the chain and the two kinds of invoice in five minutes.

## Add it to your application

There is a complete [CMake project](https://docs.fatoority.com/c/guides/cmake/) for C and C++ applications.

Wherever it runs, four things matter:

- Load the certificate and key once, when the application starts, and reuse the signer.
- Keep the counter and the last hash in your database, because every invoice contains the hash
  of the one before it. Lock the device while you issue an invoice, and save everything in one
  transaction.
- Store the signed XML exactly as you got it. Even formatting it breaks the signature.
- ZATCA must clear a standard (B2B) invoice before you give it to the buyer. You can hand over a
  simplified (B2C) invoice right away, and report it within 24 hours.

## Common errors

| You see | Do this |
| --- | --- |
| `undefined reference to fatoora_...` | Compile `src/fatoora.c` together with your program, and link `-lfatoora_ffi`. |
| `error while loading shared libraries: libfatoora_ffi` | Add `-Wl,-rpath,'$ORIGIN'` and keep the library next to your program, or install it where the loader looks. |
| `VCRUNTIME140.dll was not found` on Windows | Ship the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) with your installer. |
| A crash in a function you call after freeing | Free each object once, after its last use. |

[Fix common errors](https://docs.fatoority.com/c/guides/troubleshooting/) has the errors from building, validating and
sending. For a ZATCA code such as `BR-KSA-98`, see
[ZATCA errors explained](https://fatoority.com/errors/).

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually. The library checks the schema and all 257
business rules of ZATCA's SDK, but ZATCA has the final word. See
[what local validation proves](https://docs.fatoority.com/c/concepts/validation/).

**Which invoices can it create?** Standard (B2B) and simplified (B2C) tax invoices, credit notes,
debit notes and prepayments.

**Can I use it from C++?** Yes. There are [C++ headers](https://docs.fatoority.com/c/reference/cpp/) that free objects
for you.

**Can I call it from another language?** Yes, from any language that can call a C library.

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](https://docs.fatoority.com/c/reference/xml-and-schemas/#licenses).

## Next

- [Send your first sandbox invoice](https://docs.fatoority.com/c/guides/sandbox-walkthrough/)  
  One complete program that you run offline, then against ZATCA's test system.
- [Discounts, VAT and credit notes](https://docs.fatoority.com/c/guides/invoice-recipes/)  
  Short recipes, with prepayments and other VAT rates.
- [Validate an invoice](https://docs.fatoority.com/c/guides/validation/)  
  Check your own invoices, or those of another system.
- [Read the QR code](https://docs.fatoority.com/c/guides/qr/)  
  Get its text and draw it on a receipt.
- [Create a CSR and private key](https://docs.fatoority.com/c/guides/csr/)  
  The first step to register a device with ZATCA.
- [Report and clear invoices](https://docs.fatoority.com/c/guides/api/)  
  Get credentials, send invoices and read the result.
- [Sign with an HSM or KMS](https://docs.fatoority.com/c/guides/external-signing/)  
  Keep the private key out of your application.
- [Go live](https://docs.fatoority.com/c/guides/go-live/)  
  Move from the sandbox to production.
