# Flutter

Source: https://docs.fatoority.com/dart/guides/flutter/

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

Save this as `lib/checkout_page.dart` ([download](https://docs.fatoority.com/assets/examples/sdk/flutter/checkout_page.dart)):

```dart
// A Flutter screen that issues a signed ZATCA simplified invoice and shows
// its QR code. Needs: flutter pub add fatoority qr_flutter uuid
import 'dart:isolate';

import 'package:fatoority/fatoority.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show rootBundle;
import 'package:qr_flutter/qr_flutter.dart';
import 'package:uuid/uuid.dart';

/// Plain values, safe to keep after the native objects are disposed.
class IssuedInvoice {
  const IssuedInvoice(
    this.counter,
    this.hash,
    this.qrCode,
    this.total,
    this.xml,
  );
  final int counter;
  final String hash;
  final String qrCode; // Base64 text for the receipt's QR code.
  final Decimal total;
  final String xml; // Report this to ZATCA within 24 hours.
}

/// The place after [last], or the first one of the device.
ChainPosition positionAfter((int, String)? last) => switch (last) {
  (final counter, final hash) => ChainPosition.after(counter, hash),
  null => ChainPosition.first(),
};

/// The strict check, on another isolate, so the UI keeps drawing. Only
/// plain values can go there.
Future<void> checkBeforeIssuing(String xml, (int, String)? last) =>
    Isolate.run(() {
      final invoice = SignedInvoice.fromXml(xml);
      invoice.validateForIssuance(positionAfter(last)).dispose();
      invoice.dispose();
    });

/// [last] has the counter and hash of the device's last invoice.
Future<IssuedInvoice> issueInvoice({
  required InvoiceSigner signer,
  required String invoiceId,
  required (int, String)? last,
}) async {
  final position = positionAfter(last);
  final builder =
      InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
        ..setId(invoiceId)
        ..setUuid(const Uuid().v4())
        ..setIssueDateTime(DateTime.now())
        ..setChainPosition(position)
        ..setCurrency('SAR')
        ..setSeller(
          name: 'Example Store',
          vatId: '399999999900003',
          otherId: '7003339333',
          scheme: 'CRN',
          address: Address(
            countryCode: 'SA',
            city: 'Riyadh',
            street: 'King Fahd Road',
            buildingNumber: '1234',
            postalCode: '12222',
            district: 'Olaya',
          ),
        )
        ..addPaymentMeans(PaymentMeans('10'))
        ..addLineItem(
          description: 'Notebook',
          quantity: Decimal.fromInt(2),
          unitCode: 'PCE',
          unitPrice: Decimal.fromInt(50),
          vatRate: Decimal.fromInt(15),
          category: VatCategory.standard,
        );
  final invoice = builder.build();
  final total = invoice.totals.taxInclusive;
  final signed = signer.sign(invoice);
  try {
    // Throws if a check fails. The invoice was not issued then, so the
    // next one takes its place.
    await checkBeforeIssuing(signed.xml, last);
    return IssuedInvoice(
      position.invoiceCounter,
      signed.invoiceHash,
      signed.qrCode,
      total,
      signed.xml,
    );
  } finally {
    signed.dispose();
    invoice.dispose();
  }
}

class CheckoutPage extends StatefulWidget {
  const CheckoutPage({super.key});

  @override
  State<CheckoutPage> createState() => _CheckoutPageState();
}

class _CheckoutPageState extends State<CheckoutPage> {
  // The counter and hash of the last invoice. Persist them (for example with
  // sqflite or drift) and load them here.
  (int, String)? _last;
  InvoiceSigner? _signer;
  IssuedInvoice? _issued;
  String? _error;
  bool _busy = false;

  Future<void> _checkout() async {
    // One sale at a time: the next invoice needs this one's counter and hash.
    if (_busy) return;
    setState(() => _busy = true);
    try {
      // Demonstration files from assets; in production, read the
      // key from secure storage.
      _signer ??= InvoiceSigner.fromPem(
        certPem: await rootBundle.loadString('assets/certificate.pem'),
        keyPem: await rootBundle.loadString('assets/private-key.pem'),
      );
      final issued = await issueInvoice(
        signer: _signer!,
        invoiceId: 'INV-${(_last?.$1 ?? 0) + 1}',
        last: _last,
      );
      _issued = issued;
      _error = null;
      _last = (issued.counter, issued.hash);
    } on FatooraException catch (error) {
      _error = '${error.runtimeType} (code ${error.code}): ${error.message}';
    } finally {
      _busy = false;
      if (mounted) setState(() {});
    }
  }

  @override
  void dispose() {
    _signer?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final issued = _issued;
    return Scaffold(
      appBar: AppBar(title: const Text('ZATCA invoice')),
      body: Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            if (issued != null) ...[
              QrImageView(data: issued.qrCode, size: 220),
              Text('Total with VAT: ${issued.total} SAR'),
              Text('Invoice ${issued.counter} signed and validated'),
            ],
            if (_error != null)
              Text(_error!, style: const TextStyle(color: Colors.red)),
            FilledButton(
              onPressed: _busy ? null : _checkout,
              child: const Text('Issue invoice'),
            ),
          ],
        ),
      ),
    );
  }
}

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
/// Returns whether the invoice is settled. If not, send the same signed XML
/// again later. Never build it again: ZATCA would see a new invoice.
Future<bool> reportInvoice(
  ZatcaClient client,
  SignedInvoice invoice,
  ProductionCsid credentials,
) async {
  try {
    final response = await client.reportSimplifiedInvoice(invoice, credentials);
    for (final warning in response.validationResults.warnings) {
      print('${warning.code}: ${warning.message}');
    }
    response.ensureAccepted();
    return true;
  } on FatooraException catch (error) {
    if (!error.shouldResendToConfirm && !error.isTransient) rethrow;
    stderr.writeln(error.message);
    return false;
  }
}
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
- Keep the [strict check](https://docs.fatoority.com/dart/guides/flutter/#strict-check) before you store and send an invoice.
- Try it on your own hardware. So far we have tested emulators and simulators only.

### Run the strict check in the background

`validateForIssuance` also compares the invoice with its
[place in the chain](https://docs.fatoority.com/dart/reference/invoice-model/#chain-position) and with the certificate. It blocks
until all the rules have run, so run it on another isolate. Signed invoices and chain positions
cannot go there, but the XML and the counter and hash of the invoice before this one can. The function
`checkBeforeIssuing` in the example above does that.

If a check fails, it throws an `IssuanceValidationException` with the `findings`. If you want a report of the
problems instead, use `Xml.validateZatcaAsync`.

## Questions

**Can I sell while the device is offline?** Yes. Creating, signing and validating need no
connection. Report the invoices within 24 hours.

**Do I need a server, or ZATCA's own SDK?** No. The package has the schemas and all 257 business
rules inside.

**Does it work in a Flutter web app?** No. The package uses a native library.

**Which QR code package do I need?** Any that draws text. The example uses `qr_flutter`.

## Next

- [Get credentials and report](https://docs.fatoority.com/dart/guides/api/)
- [Go live](https://docs.fatoority.com/dart/guides/go-live/)
- [Memory and isolates](https://docs.fatoority.com/dart/reference/package/)
