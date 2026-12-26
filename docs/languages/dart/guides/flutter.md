---
title: ZATCA E-Invoicing in a Flutter App
description: Build a Flutter checkout screen that signs a ZATCA invoice on the device and shows its QR code, even offline.
---

# Flutter

Build a checkout screen that issues a signed invoice and shows its QR code. It
works without a connection and without a server.

You need Flutter 3.38.1 or later. Android, iOS, macOS, Windows and Linux are
supported; Flutter Web is not.

## Create the app

```sh
flutter create zatca_demo && cd zatca_demo
flutter pub add fatoority qr_flutter uuid
mkdir assets
curl -o assets/certificate.pem https://docs.fatoority.com/assets/examples/certificate.pem
curl -o assets/private-key.pem https://docs.fatoority.com/assets/examples/private-key.pem
```

The certificate and key are public practice files. Add them to `pubspec.yaml`:

```yaml
flutter:
  assets:
    - assets/certificate.pem
    - assets/private-key.pem
```

Save this as `lib/checkout_page.dart` ([download](/assets/examples/sdk/flutter/checkout_page.dart)):

```dart
--8<-- "docs/assets/examples/sdk/flutter/checkout_page.dart"
```

Replace `lib/main.dart`:

```dart
import 'package:flutter/material.dart';
import 'checkout_page.dart';

void main() => runApp(const MaterialApp(home: CheckoutPage()));
```

Run it with `flutter run` and tap **Issue invoice**. You see a QR code and:

```text
Total with VAT: 115 SAR
Invoice 1 signed and validated
```

## Report when online

Save the signed XML, and send it when the device has a connection:

```dart
--8<-- "bindings/dart/example/api.dart:report"
```

Two platforms need permission to use the network:

- **Android:** add this to `android/app/src/main/AndroidManifest.xml`. Flutter adds it
  to debug builds only, so a release build fails without it.

    ```xml
    <uses-permission android:name="android.permission.INTERNET"/>
    ```

- **macOS:** add the `com.apple.security.network.client` entitlement.

## Before production

- Never ship a private key in the app. Create one on each device with
  `SigningKey.generate()` and keep it in secure storage.
- Save the counter and the last hash with each invoice, in one database transaction.
- Run the [strict check](#strict-check) before you store and send an invoice. For a report of the
  problems, use `Xml.validateZatcaAsync`, so the screen stays responsive.
- Try it on your own hardware. So far we have tested emulators and simulators only.

### Run the strict check in the background { #strict-check }

`validateForIssuance` also compares the invoice with its
[place in the chain](../reference/invoice-model.md#chain-position) and with the certificate. It blocks
until all the rules have run, so run it on another isolate. Signed invoices and chain positions
cannot go there. Write a function that only takes the XML, and the counter and hash of the invoice
before this one:

```dart
import 'dart:isolate';

Future<void> checkBeforeIssuing(String xml, int previousCounter, String previousHash) =>
    Isolate.run(() {
      final invoice = SignedInvoice.fromXml(xml);
      final position = ChainPosition.after(previousCounter, previousHash);
      invoice.validateForIssuance(position).dispose();
      invoice.dispose();
    });
```

If a check fails, it throws an `IssuanceValidationException` with the `findings`. For a device's first
invoice, use `ChainPosition.first()`.

## Questions

**Can I sell while the device is offline?** Yes. Creating, signing and validating need no
connection. Report the invoices within 24 hours.

**Do I need a server, or ZATCA's own SDK?** No. The package has the schemas and all 257 business
rules inside.

**Does it work in a Flutter web app?** No. The package uses a native library.

**Which QR code package do I need?** Any that draws text. The example uses `qr_flutter`.

## Next

- [Get credentials and report](api.md)
- [Go live](go-live.md)
- [Memory and isolates](../reference/package.md)
