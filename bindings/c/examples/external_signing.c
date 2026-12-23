/* Print the prehash an external signer (HSM, KMS) must sign for an invoice.
 * Usage: external_signing invoice.xml certificate.der */
#include "fatoora.h"
#include <stdio.h>
#include <stdlib.h>

static unsigned char *read_file(const char *path, size_t *len) {
    FILE *file = fopen(path, "rb");
    if (!file) return NULL;
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    fseek(file, 0, SEEK_SET);
    unsigned char *data = size >= 0 ? malloc((size_t)size + 1) : NULL;
    if (data && fread(data, 1, (size_t)size, file) == (size_t)size) {
        data[size] = 0;
        *len = (size_t)size;
    } else {
        free(data);
        data = NULL;
    }
    fclose(file);
    return data;
}

int main(int argc, char **argv) {
    if (argc != 3) {
        fprintf(stderr, "usage: %s invoice.xml certificate.der\n", argv[0]);
        return 2;
    }
    size_t xml_len = 0, cert_len = 0;
    char *xml = (char *)read_file(argv[1], &xml_len);
    unsigned char *cert_der = read_file(argv[2], &cert_len);
    FatooraError *error = NULL;
    FatooraCertificate *certificate = NULL;
    FatooraPendingXmlSignature *pending = NULL;
    int code = 1;
    if (!xml || !cert_der) {
        fprintf(stderr, "cannot read input files\n");
        goto cleanup;
    }

    // --8<-- [start:example]
    if (fatoora_certificate_from_der(cert_der, cert_len, &certificate, &error) != FATOORA_OK ||
        fatoora_xml_begin_signing(xml, certificate, &pending, &error) != FATOORA_OK) goto failed;
    FatooraBytesView prehash = {0}; /* valid while `pending` is alive */
    if (fatoora_pending_xml_signature_prehash(pending, &prehash, &error) != FATOORA_OK) goto failed;
    for (size_t i = 0; i < prehash.len; i++) printf("%02x", prehash.data[i]);
    printf("\n");
    /* Sign the 32 bytes as-is with the HSM, then call
     * fatoora_pending_xml_signature_finish_der (DER) or ..._finish_raw (r || s). */
    // --8<-- [end:example]
    code = 0;
    goto cleanup;

failed:
    fprintf(stderr, "%s\n", fatoora_error_message(error));
    fatoora_error_free(error);
cleanup:
    fatoora_pending_xml_signature_free(pending);
    fatoora_certificate_free(certificate);
    free(cert_der);
    free(xml);
    return code;
}
