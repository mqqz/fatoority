# Read the QR code

Source: https://docs.fatoority.com/javascript/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [a project with the package installed](https://docs.fatoority.com/javascript/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/javascript/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/javascript/qr.mjs):

```js title="qr.mjs"
import { readFileSync, writeFileSync } from 'node:fs';
import { SignedInvoice } from 'fatoority';

const invoice = SignedInvoice.fromXml(readFileSync('signed.xml', 'utf8'));
const payload = invoice.qrCode;
writeFileSync('qr.txt', payload);
console.log(payload);

```

Run it:

```sh
node qr.mjs
```

The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

```sh
npm install qrcode
```

```js
import { readFileSync } from 'node:fs';
import QRCode from 'qrcode';

await QRCode.toFile('qr.png', readFileSync('qr.txt', 'utf8').trim());
```

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Next

- [What the QR code contains](https://docs.fatoority.com/javascript/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/javascript/guides/validation/)
