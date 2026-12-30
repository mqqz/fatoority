# Read the QR code

Source: https://docs.fatoority.com/python/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [a project with the package installed](https://docs.fatoority.com/python/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/python/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/python/qr.py):

```python title="qr.py"
from pathlib import Path
from fatoora import SignedInvoice

with SignedInvoice.from_file("signed.xml") as invoice:
    payload = invoice.qr_code
Path("qr.txt").write_text(payload, encoding="utf-8")
print(payload)

```

Run it:

```sh
python qr.py
```

The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

```sh
pip install "qrcode[pil]"
```

```python
import qrcode

qrcode.make(open("qr.txt").read().strip()).save("qr.png")
```

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Next

- [What the QR code contains](https://docs.fatoority.com/python/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/python/guides/validation/)
