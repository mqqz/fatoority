# Sign an invoice

Source: https://docs.fatoority.com/c/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [a project with the package installed](https://docs.fatoority.com/c/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/c/signing.c):

```c title="signing.c"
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

```

Run it:

```sh
cc -std=c11 -Iinclude signing.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o signing
./signing invoice.xml certificate.pem private-key.pem > signed.xml
```

The signed invoice is now in `signed.xml`.

An invoice that you just built needs no XML first: sign it with `fatoora_invoice_signer_sign`. That uses it up, so
read what you need from it before. You still have to free its handle.

**Keep the signed XML as it is**

Store and send exactly this text. Reformatting it breaks the signature.

## Use your own certificate

The certificate comes from ZATCA, issued for the private key you made with your
[CSR](https://docs.fatoority.com/c/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/c/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/c/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/c/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/c/guides/qr/)
- [Signing reference](https://docs.fatoority.com/c/reference/invoice-signing/)
