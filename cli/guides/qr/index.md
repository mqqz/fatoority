# Read the QR code

Source: https://docs.fatoority.com/cli/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [the command line installed](https://docs.fatoority.com/cli/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/cli/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
```

```sh
fatoora qr-read --invoice signed.xml > qr.txt
```

`qr.txt` now holds the text. It starts with `AQ` and looks like random letters.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

With [qrencode](https://fukuchi.org/works/qrencode/) installed:

```sh
qrencode -o qr.png < qr.txt
```

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Make a QR code without signing

`fatoora qr --invoice invoice.xml` creates the text for an unsigned invoice. It
has only the five basic fields, so it is not enough for a Phase 2 receipt.

## Next

- [What the QR code contains](https://docs.fatoority.com/cli/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/cli/guides/validation/)
