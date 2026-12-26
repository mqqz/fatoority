# Fatoority: ZATCA Phase 2 SDK for Dart and Flutter

Open-source Dart package for Saudi Arabian e-invoicing (Fatoora). Generate, sign
and validate ZATCA invoices on the device, with no network connection and no
server-side SDK, then report or clear them through the ZATCA API.

- Standard and simplified tax invoices, credit notes, debit notes and prepayments
- UBL 2.1 XML generation with exact `Decimal` VAT and totals
- Offline XSD and business-rule validation (all 257 rules of ZATCA SDK 238-R3.4.8)
- ECDSA signing, invoice hashes and QR code generation, with the key in memory or in an HSM or KMS
- CSR generation and device onboarding (compliance and production CSIDs)
- Clearance and reporting APIs

Works in Flutter apps on Android, iOS, macOS, Windows and Linux, and in plain
Dart. The native core is written in Rust and ships with the package.
[Documentation](https://docs.fatoority.com/dart/) ·
[Source](https://github.com/mqqz/fatoority) ·
[Examples](https://github.com/mqqz/fatoority/tree/main/bindings/dart/example)

> Fatoority is not affiliated with or endorsed by ZATCA (Zakat, Tax and Customs Authority).

## Installation

```sh
flutter pub add fatoority     # or: dart pub add fatoority
```

```dart
import 'package:fatoority/fatoority.dart';
```

The package needs Dart 3.10 or Flutter 3.38.1, and includes the native library
for each platform below. You do not need Rust. Your app only gets the libraries
for the platforms you build.

| Platform | Architectures |
| --- | --- |
| Android 7.0+ (API 24) | arm64, x64, armv7 |
| iOS 13+ | arm64; arm64 and x64 simulators |
| macOS | arm64, x64 |
| Windows | x64 |
| Linux (glibc 2.28+) | x64 |

Windows also needs the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).
The native DLL imports `VCRUNTIME140.dll`, which is not in the package. Install it with your
app if your users may not have it.

Flutter Web is not supported. Android and iOS are tested on emulators and
simulators, not yet on physical devices; please
[report](https://github.com/mqqz/fatoority/issues) how it works on yours.

An Android app that calls the ZATCA API needs the internet permission in
`android/app/src/main/AndroidManifest.xml`. Flutter only adds it to debug builds:

```xml
<uses-permission android:name="android.permission.INTERNET"/>
```

A sandboxed macOS app needs the `com.apple.security.network.client` entitlement.

## Quick start

Build a simplified invoice, sign it and check it against ZATCA's rules, all
offline:

```dart
import 'package:fatoority/fatoority.dart';

/// Returns the signed XML. [certPem] and [keyPem] come from onboarding;
/// [previousHash] is the hash of the device's previous invoice.
Future<String> issueInvoice(String certPem, String keyPem, String previousHash) async {
  final builder = InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
    ..setId('INV-1001')
    ..setUuid('8e6000cf-1a98-4174-b3e7-b5d5954bc10d')
    ..setIssueDateTime(DateTime.now())
    ..setInvoiceCounter(1)
    ..setPreviousInvoiceHash(previousHash)
    ..setCurrency('SAR')
    ..setVatCategory(VatCategory.standard)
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
  print('Total with VAT: ${invoice.totals.taxInclusive}'); // 115

  final signer = InvoiceSigner.fromPem(certPem: certPem, keyPem: keyPem);
  final signed = signer.sign(invoice);
  try {
    // Run ZATCA's XSD and business rules locally before submitting.
    final report = await Xml.validateZatcaAsync(
      signed.xml,
      previousInvoiceHash: previousHash,
    );
    for (final finding in report.stages.expand((stage) => stage.findings)) {
      print('${finding.severity.name} ${finding.code}: ${finding.message}');
    }
    if (!report.isValid) throw StateError('The invoice breaks ZATCA rules');
    print(signed.qrCode); // Base64 payload for the QR code on the receipt.
    return signed.xml;
  } finally {
    signed.dispose();
    signer.dispose();
    invoice.dispose();
  }
}
```

## Submit to ZATCA

Report a simplified invoice, or clear a standard one with `clearStandardInvoice`:

```dart
final client = ZatcaClient(Environment.nonProduction, timeout: const Duration(seconds: 30));
final credentials = ProductionCsid(
  environment: Environment.nonProduction,
  binarySecurityToken: token,
  secret: secret,
);
final invoice = SignedInvoice.fromXml(signedXml);
try {
  final response = await client.reportSimplifiedInvoice(invoice, credentials);
  response.ensureAccepted(); // A successful HTTP status alone is not acceptance.
} finally {
  client.dispose();
  invoice.dispose();
}
```

## Onboard a device

Generate the signing key and the certificate signing request, then exchange it
for credentials:

```dart
final key = SigningKey.generate();
final csr = CsrProperties.parse(propertiesText).build(key, Environment.nonProduction);
final compliance = await client.requestComplianceCsid(csr, otp);
// ...check your sample invoices with client.checkInvoiceCompliance, then:
final production = await client.requestProductionCsid(compliance);
```

In production, keep the key in secure storage, or in an HSM or KMS with
[external signing](https://docs.fatoority.com/dart/guides/external-signing/).

## Guides

| Task | Guide |
| --- | --- |
| Step-by-step Flutter integration with a QR checkout screen, common errors | [Integration guide](https://docs.fatoority.com/dart/guides/flutter/) |
| Build invoices, credit notes, discounts, mixed VAT | [Invoice creation](https://docs.fatoority.com/dart/guides/invoice-creation/), [recipes](https://docs.fatoority.com/dart/guides/invoice-recipes/) |
| Sign with a PEM key, or an HSM or cloud KMS | [Signing](https://docs.fatoority.com/dart/guides/invoice-signing/), [external signing](https://docs.fatoority.com/dart/guides/external-signing/) |
| Read validation reports | [Validation](https://docs.fatoority.com/dart/guides/validation/) |
| CSR, CSIDs, reporting and clearance | [CSR](https://docs.fatoority.com/dart/guides/csr/), [API requests](https://docs.fatoority.com/dart/guides/api/) |
| Full API, errors and memory use | [Dart reference](https://docs.fatoority.com/dart/reference/package/) |

Native objects hold memory outside the Dart heap; call `dispose()` on keys,
signers and invoices when you are done. Passing local validation does not
establish certificate issuer trust or acceptance by the ZATCA gateway.

## License

fatoority is available under `MIT OR Apache-2.0`. The native libraries contain
rules derived from ZATCA's SDK under their own terms; see
`THIRD_PARTY_NOTICES.md` and `licenses/zatca`. `LICENSE` holds all of them, so
Flutter's license page shows them in your app.
