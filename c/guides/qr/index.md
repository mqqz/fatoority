# Read the QR code

Source: https://docs.fatoority.com/c/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [a project with the package installed](https://docs.fatoority.com/c/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/c/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/c/qr.c):

```c title="qr.c"
#include "fatoora.h"
#include <stdio.h>

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(stderr, "Usage: %s signed-invoice.xml\n", argv[0]);
        return 1;
    }
    FatooraSignedInvoice *invoice = NULL;
    FatooraError *error = NULL;
    char *qr = NULL;
    FatooraStatus status =
        fatoora_signed_invoice_from_file(argv[1], &invoice, &error);
    if (status == FATOORA_OK)
        status = fatoora_signed_invoice_qr_code(invoice, &qr, &error);
    if (status == FATOORA_OK) puts(qr);
    else fprintf(stderr, "Error %d: %s\n", (int)status,
                 fatoora_error_message(error));
    fatoora_string_free(qr);
    fatoora_signed_invoice_free(invoice);
    fatoora_error_free(error);
    return status == FATOORA_OK ? 0 : 1;
}

```

Run it:

```sh
cc -std=c11 -Iinclude qr.c src/fatoora.c -L. -lfatoora_ffi -Wl,-rpath,'$ORIGIN' -o qr
./qr signed.xml > qr.txt
```

The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

A common choice is [libqrencode](https://fukuchi.org/works/qrencode/). Its
`QRcode_encodeString` takes the text and gives you the modules to print. To make an image
from the command line: `qrencode -o qr.png < qr.txt`.

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Next

- [What the QR code contains](https://docs.fatoority.com/c/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/c/guides/validation/)
