#include "fatoora.h"
#include <stdio.h>
#include <stdlib.h>

/* Read a file into a NUL-terminated string. */
static char *read_text(const char *path) {
    FILE *file = fopen(path, "rb");
    if (!file) return NULL;
    char *data = NULL;
    if (fseek(file, 0, SEEK_END)) goto done;
    long size = ftell(file);
    if (size <= 0 || size > 1024 * 1024) goto done;
    rewind(file);
    data = malloc((size_t)size + 1);
    if (!data) goto done;
    if (fread(data, 1, (size_t)size, file) != (size_t)size) {
        free(data);
        data = NULL;
    } else {
        data[size] = '\0';
    }
done:
    fclose(file);
    return data;
}

int main(int argc, char **argv) {
    if (argc != 4) {
        fprintf(stderr,
                "Usage: %s invoice.xml certificate.pem private-key.pem\n",
                argv[0]);
        return 1;
    }
    char *xml = read_text(argv[1]);
    char *cert = read_text(argv[2]);
    char *key = read_text(argv[3]);
    if (!xml || !cert || !key) {
        fputs("Unable to read the invoice, certificate or private key.\n",
              stderr);
        free(xml);
        free(cert);
        free(key);
        return 1;
    }
    FatooraInvoiceSigner *signer = NULL;
    FatooraError *error = NULL;
    char *signed_xml = NULL;
    FatooraStatus status = FATOORA_OK;
    int exit_code = 1;
#define TRY(call) \
    do { \
        status = (call); \
        if (status != FATOORA_OK) goto cleanup; \
    } while (0)
    TRY(fatoora_invoice_signer_from_pem(cert, key, &signer, &error));
    TRY(fatoora_invoice_signer_sign_xml(signer, xml, &signed_xml, &error));
    puts(signed_xml);
    exit_code = 0;
cleanup:
    if (exit_code) {
        fprintf(stderr, "Error %d: %s\n", (int)status,
                fatoora_error_message(error));
    }
    fatoora_string_free(signed_xml);
    fatoora_invoice_signer_free(signer);
    fatoora_error_free(error);
    free(xml);
    free(cert);
    free(key);
    return exit_code;
}
