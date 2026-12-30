# Create a CSR and private key

Source: https://docs.fatoority.com/c/guides/csr/

A CSR introduces your device to ZATCA. You create it once per device, together
with the private key that will sign its invoices.

You need [a project with the package installed](https://docs.fatoority.com/c/#set-up-a-project) and
a file that describes the device. Start with the sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/csr.properties
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/c/csr.c):

```c title="csr.c"
#include "fatoora.h"
#include <stdio.h>

static int write_pem(const char *path, const char *pem) {
    FILE *file = fopen(path, "wb");
    if (!file) return 0;
    int written = fputs(pem, file) >= 0;
    return fclose(file) == 0 && written;
}

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(stderr, "Usage: %s csr.properties\n", argv[0]);
        return 1;
    }
    FatooraCsrProperties *properties = NULL;
    FatooraSigningKey *key = NULL;
    FatooraCsr *csr = NULL;
    FatooraError *error = NULL;
    char *csr_pem = NULL, *key_pem = NULL;
    FatooraStatus status = FATOORA_OK;
    int exit_code = 1;
#define TRY(call) \
    do { \
        status = (call); \
        if (status != FATOORA_OK) goto cleanup; \
    } while (0)
    TRY(fatoora_csr_properties_from_file(argv[1], &properties, &error));
    TRY(fatoora_signing_key_generate(&key, &error));
    TRY(fatoora_csr_properties_build(
        properties, key, FATOORA_NON_PRODUCTION, &csr, &error));
    TRY(fatoora_csr_to_pem(csr, &csr_pem, &error));
    TRY(fatoora_signing_key_to_pem(key, &key_pem, &error));
    if (!write_pem("key.pem", key_pem) || !write_pem("csr.pem", csr_pem)) {
        fputs("Unable to write key.pem or csr.pem.\n", stderr);
        goto cleanup;
    }
    puts("Saved csr.pem and key.pem");
    exit_code = 0;
cleanup:
    if (status != FATOORA_OK) {
        fprintf(stderr, "Error %d: %s\n", (int)status,
                fatoora_error_message(error));
    }
    fatoora_string_free(key_pem);
    fatoora_string_free(csr_pem);
    fatoora_csr_free(csr);
    fatoora_signing_key_free(key);
    fatoora_csr_properties_free(properties);
    fatoora_error_free(error);
    return exit_code;
}

```

Run it:

```sh
cc -std=c11 -Iinclude csr.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o csr
./csr csr.properties
```

You should see:

```text
Saved csr.pem and key.pem
```

**Keep `key.pem` secret**

Send ZATCA the CSR only. If you lose the key, you need a new CSR and a new
certificate.

## Describe your own device

| Property | Example | What it is |
| --- | --- | --- |
| `csr.common.name` | `TST-886431145-399999999900003` | A name for the device |
| `csr.serial.number` | `1-TST\|2-TST\|3-ed22f1d8-...` | Maker, model and serial number of your solution |
| `csr.organization.identifier` | `399999999900003` | Your VAT number |
| `csr.organization.unit.name` | `Riyadh Branch` | The branch |
| `csr.organization.name` | `Example Store LTD` | The legal name |
| `csr.country.name` | `SA` | The country |
| `csr.invoice.type` | `1100` | First digit: standard invoices. Second digit: simplified invoices. `1` means yes. |
| `csr.location.address` | `RRRD2929` | The branch address |
| `csr.industry.business.category` | `Retail` | Your line of business |

## Choose the environment

The example makes a CSR for the sandbox. Pass another
`FatooraEnvironment` for simulation or production. Use the same one for the API
client later.

## Next

- [Get credentials with the CSR](https://docs.fatoority.com/c/guides/api/#get-credentials)
- [Create a CSR for a key in an HSM or KMS](https://docs.fatoority.com/c/guides/external-signing/)
- [CSR reference](https://docs.fatoority.com/c/reference/csr/)
