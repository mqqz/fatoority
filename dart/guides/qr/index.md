# Read the QR code

Source: https://docs.fatoority.com/dart/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [a project with the package installed](https://docs.fatoority.com/dart/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/dart/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
```

Save this file, or [download it](https://github.com/mqqz/fatoority/blob/main/bindings/dart/example/qr.dart):

```dart title="bin/main.dart"
// Reads the QR code from a signed invoice.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

String readQr(String signedXml) {
  final invoice = SignedInvoice.fromXml(signedXml);
  try {
    return invoice.qrCode;
  } finally {
    invoice.dispose();
  }
}

void main() {
  final payload = readQr(File('signed.xml').readAsStringSync());
  File('qr.txt').writeAsStringSync(payload);
  print(payload);
}

```

Run it:

```sh
dart run bin/main.dart
```

The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

In Flutter, a common choice is `qr_flutter`: `QrImageView(data: payload)`. The
[Flutter guide](https://docs.fatoority.com/dart/guides/flutter/) uses it on a checkout screen.

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Next

- [What the QR code contains](https://docs.fatoority.com/dart/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/dart/guides/validation/)
