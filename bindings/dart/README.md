# fatoority: ZATCA Phase 2 SDK for Dart and Flutter

fatoority is an open-source Dart package for Saudi e-invoicing (Fatoora), for Flutter apps and plain
Dart. It builds, signs and checks ZATCA invoices on the device, also offline, and submits them to
ZATCA.

[Documentation](https://docs.fatoority.com/dart/) · [Free ZATCA tools](https://fatoority.com/tools/) ·
[ZATCA errors explained](https://fatoority.com/errors/) · [Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

- Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL 2.1 XML
- VAT and totals, calculated with exact `Decimal` values
- Offline UBL 2.1 validation and ZATCA SDK 238-R3.4.8 business rules (257 assertion sites, 245 distinct rule IDs)
- Signatures, invoice hashes and QR codes, with the key in memory or in an HSM or KMS
- CSRs, and the compliance and production credentials (CSIDs) of a device
- Reporting and clearance, with a `Future` for each request

> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

## Installation

```sh
flutter pub add fatoority     # or: dart pub add fatoority
```

You need Flutter 3.38.1 or Dart 3.10, or later. The native libraries are in the package, and your app
only gets the ones for the platforms you build.

| Platform | Architectures |
| --- | --- |
| Android 7.0 (API 24) or later | arm64, x64, armv7 |
| iOS 13 or later | arm64, and simulators on arm64 and x64 |
| macOS | arm64, x64 |
| Windows | x64 |
| Linux with glibc 2.28 or later | x64 |

Flutter Web is not supported. Android and iOS are tested on emulators and simulators, not yet on real
devices; please [report](https://github.com/mqqz/fatoority/issues) how it works on yours.

Windows also needs the
[Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).
The native DLL imports `VCRUNTIME140.dll`, which is not in the package. Install it with your app if
your users may not have it.

Two platforms need a permission before your app can call ZATCA:

- Android: add this to `android/app/src/main/AndroidManifest.xml`. Flutter adds it to debug builds only.

  ```xml
  <uses-permission android:name="android.permission.INTERNET"/>
  ```

- macOS: add the `com.apple.security.network.client` entitlement to a sandboxed app.

## Quick start

This program builds a simplified invoice, signs it and runs the strict check: the schema,
ZATCA's rules, the signature, the QR code, the certificate and the invoice's place in the chain.
Nothing is sent. You need fatoority 0.9 or later.

To try it without a ZATCA account, save
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples)
next to your program. They are public, so use them only for testing.

The example takes a new UUID from the [`uuid`](https://pub.dev/packages/uuid) package, so add that too
(`dart pub add uuid`).

```dart
import 'dart:io';

import 'package:fatoority/fatoority.dart';
import 'package:uuid/uuid.dart';

/// Returns the signed XML. [position] is the place of the invoice in the chain of the device.
String issueInvoice(String certPem, String keyPem, ChainPosition position) {
  final builder = InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
    ..setId('INV-1001')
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
        additionalNumber: '5678',
        district: 'Olaya',
      ),
    )
    ..addPaymentMeans(PaymentMeans('10')) // 10 = cash
    ..addLineItem(
      description: 'Notebook',
      quantity: Decimal.fromInt(2),
      unitCode: 'PCE',
      unitPrice: Decimal.fromInt(50),
      vatRate: Decimal.fromInt(15),
      category: VatCategory.standard,
    );
  final invoice = builder.build();
  print('${invoice.totals.taxAmount} ${invoice.totals.payableAmount}'); // 15 115

  final signer = InvoiceSigner.fromPem(certPem: certPem, keyPem: keyPem);
  final signed = signer.sign(invoice);
  try {
    // The strict check throws IssuanceValidationException on failure. Warnings allow issuance.
    final validated = signed.validateForIssuance(position);
    for (final warning in validated.warnings) {
      print('${warning.code} ${warning.message}');
    }
    validated.dispose();
    print(signed.qrCode); // The text of the QR code on the receipt.
    return signed.xml;
  } finally {
    signed.dispose();
    signer.dispose();
    invoice.dispose();
  }
}

void main() {
  // The device's first invoice. For the next one, use ChainPosition.after(counter, hash).
  final xml = issueInvoice(
    File('certificate.pem').readAsStringSync(),
    File('private-key.pem').readAsStringSync(),
    ChainPosition.first(),
  );
  File('signed.xml').writeAsStringSync(xml);
}
```

## Submit to ZATCA

This reports a simplified invoice. For a standard invoice, call `clearStandardInvoice`, and give the
buyer the XML that ZATCA returns.

```dart
Future<void> report(String signedXml, String token, String secret) async {
  const environment = Environment.nonProduction; // the sandbox; or simulation, production
  final client = ZatcaClient(environment);
  final credentials = ProductionCsid(
    environment: environment,
    binarySecurityToken: token,
    secret: secret,
  );
  final invoice = SignedInvoice.fromXml(signedXml);
  try {
    final response = await client.reportSimplifiedInvoice(invoice, credentials);
    response.ensureAccepted(); // HTTP success alone is not acceptance.
  } finally {
    client.dispose();
    invoice.dispose();
  }
}
```

## Onboard a device

Create the private key and the certificate request (CSR) once per device. Start from the sample
[`csr.properties`](https://github.com/mqqz/fatoority/blob/main/docs/assets/examples/csr.properties):

```dart
final key = SigningKey.generate();
final csr = CsrProperties.parse(propertiesText).build(key, Environment.nonProduction);
final csrPem = csr.toPem();
final keyPem = key.toPem(); // Keep this secret.
key.dispose();
```

Then send ZATCA the CSR and an OTP, the one-time password that you get in the Fatoora portal, with
`requestComplianceCsid`. Send your sample invoices with `checkInvoiceCompliance`, and get the
final credentials with `requestProductionCsid`. [API requests](https://docs.fatoority.com/dart/guides/api/) has the code.

Never put a private key in the app you ship. Create it on the device and keep it in secure storage, or
keep it in an HSM or KMS and use [external signing](https://docs.fatoority.com/dart/guides/external-signing/).

## Guides

| Goal | Guide |
| --- | --- |
| Build a checkout screen with a QR code | [Flutter](https://docs.fatoority.com/dart/guides/flutter/) |
| Follow one invoice from start to sandbox | [Sandbox walkthrough](https://docs.fatoority.com/dart/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts and mixed VAT | [Invoice creation](https://docs.fatoority.com/dart/guides/invoice-creation/), [recipes](https://docs.fatoority.com/dart/guides/invoice-recipes/) |
| Sign with a PEM key, or with an HSM or cloud KMS | [Signing](https://docs.fatoority.com/dart/guides/invoice-signing/), [external signing](https://docs.fatoority.com/dart/guides/external-signing/) |
| Check invoices before you send them | [Validation](https://docs.fatoority.com/dart/guides/validation/), [what it proves](https://docs.fatoority.com/dart/concepts/validation/) |
| Create a CSR, get credentials, report and clear | [CSR](https://docs.fatoority.com/dart/guides/csr/), [API requests](https://docs.fatoority.com/dart/guides/api/) |
| Move to production and renew credentials | [Go live](https://docs.fatoority.com/dart/guides/go-live/) |
| Fix common errors | [Troubleshooting](https://docs.fatoority.com/dart/guides/troubleshooting/) |
| Look something up | [Dart reference](https://docs.fatoority.com/dart/reference/package/), [API docs](https://pub.dev/documentation/fatoority/latest/) |

## Good to know

| Topic | What to know |
| --- | --- |
| Amounts | `Decimal`, which this package exports. Use `Decimal.parse('10.50')`. A `double` cannot hold most amounts exactly. |
| Memory | Keys, signers, builders, invoices and the client hold memory outside Dart. Call `dispose()` on them, usually in `finally`. Reports, responses and exceptions are plain Dart data. Building uses up the builder, and signing uses up the invoice, even when they fail. |
| Isolates | Requests never block, but the checks can take long enough to make a screen stutter. Use `Xml.validateZatcaAsync`, or run the strict check [on another isolate](https://docs.fatoority.com/dart/guides/flutter/#strict-check). Send XML or PEM text to an isolate, never objects. |
| Errors | Each kind has a subclass of `FatooraException`, such as `InvalidInputException` or `NetworkException`, with `code`, `kind`, `message` and `details`. |
| Timeout | A request can take 60 seconds. Use `ZatcaClient(environment, timeout: const Duration(seconds: 30))` for another limit. |
| No clear result | A timeout or server error can leave submission status unknown. The client does not retry automatically. Retry the same operation with the exact signed XML, without rebuilding or signing again. |
| Local checks | The ZATCA validation profile skips signature and QR stages for standard invoices. Local checks cannot establish certificate trust or predict acceptance. |

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): UBL schema and ZATCA business rule checks
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Upgrading

Version 0.9 has breaking changes. Read [Upgrade from 0.8 to 0.9](https://docs.fatoority.com/dart/upgrading/0.9/) first.

## License

The original code is available under `MIT OR Apache-2.0`. The native library also contains validation rules and
messages from ZATCA's SDK, which keep their own terms, including LGPL v3. `NOTICES` has all of them, and the license page of Flutter shows it in your app.
Read [THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md) before you distribute
it: the terms on source code and relinking can apply to you. No ZATCA SDK JAR is included.
