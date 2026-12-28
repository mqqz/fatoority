/* --8<-- [start:example] */
#include "fatoora.h"
#include <stdio.h>
#include <stdlib.h>

/* File I/O belongs to the application. The NUL after the content makes the XML a string. */
static unsigned char *read_file(const char *path, size_t *length) {
    FILE *file = fopen(path, "rb");
    if (!file) return NULL;
    unsigned char *data = NULL;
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
        *length = (size_t)size;
    }
done:
    fclose(file);
    return data;
}

int main(int argc, char **argv) {
    if (argc != 4) {
        fprintf(stderr, "Usage: %s invoice.xml certificate.der private-key.der\n", argv[0]);
        return 1;
    }
    size_t xml_len = 0, cert_len = 0, key_len = 0;
    unsigned char *xml = read_file(argv[1], &xml_len);
    unsigned char *cert = read_file(argv[2], &cert_len);
    unsigned char *key = read_file(argv[3], &key_len);
    if (!xml || !cert || !key) {
        fputs("Unable to read the invoice, certificate or private key.\n", stderr);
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
#define TRY(call) do { status = (call); if (status != FATOORA_OK) goto cleanup; } while (0)
    TRY(fatoora_invoice_signer_from_der(cert, cert_len, key, key_len, &signer, &error));
    TRY(fatoora_invoice_signer_sign_xml(signer, (const char *)xml, &signed_xml, &error));
    puts(signed_xml);
    exit_code = 0;
cleanup:
    if (exit_code) fprintf(stderr, "Error %d: %s\n", (int)status, fatoora_error_message(error));
    fatoora_string_free(signed_xml);
    fatoora_invoice_signer_free(signer);
    fatoora_error_free(error);
    free(xml);
    free(cert);
    free(key);
    return exit_code;
}
/* --8<-- [end:example] */
