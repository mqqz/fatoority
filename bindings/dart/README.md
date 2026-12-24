# fatoority

ZATCA (Fatoora) e-invoicing for Dart and Flutter. Build, sign and validate
invoices on the device without a network connection, then report or clear them
through the ZATCA API.

- Standard and simplified invoices, credit and debit notes, exact decimal amounts
- XML signing, QR codes and invoice hashes, with a key in memory or in an HSM or KMS
- ZATCA's validation rules, run locally with structured findings
- CSR generation, onboarding, reporting and clearance

fatoority is not affiliated with or endorsed by ZATCA.

## Install

```sh
dart pub add fatoority     # or: flutter pub add fatoority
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

## Use

```dart
final signer = InvoiceSigner.fromPem(certPem: certificatePem, keyPem: keyPem);
final signedXml = signer.signXml(invoiceXml);

final report = await Xml.validateZatcaAsync(
  signedXml,
  previousInvoiceHash: previousInvoiceHash,
);
print(report.isValid);
signer.dispose();
```

See the [examples](https://github.com/mqqz/fatoority/tree/main/bindings/dart/example)
and the [Dart reference](https://docs.fatoority.com/reference/bindings/dart/) for
building invoices, API requests, errors and memory use.

## License

fatoority is available under `MIT OR Apache-2.0`. The native libraries contain
rules derived from ZATCA's SDK under their own terms; see
`THIRD_PARTY_NOTICES.md` and `licenses/zatca`. `LICENSE` holds all of them, so
Flutter's license page shows them in your app.
