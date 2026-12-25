---
title: ZATCA Flutter SDK - Saudi E-Invoicing
description: ZATCA Phase 2 e-invoicing SDK for Flutter and Dart. Build, sign and validate Saudi invoices and show the QR code on Android, iOS and desktop.
---

# ZATCA Flutter SDK: Saudi e-invoicing in Dart

`fatoority` is an open-source ZATCA Phase 2 (Fatoora) SDK for Flutter and Dart. A
point-of-sale or invoicing app can build the invoice XML, sign it, show the QR
code and validate it against ZATCA's rules on the device, with no connection and
no backend, then report it when the network is available. One package covers
Android, iOS, macOS, Windows and Linux.

## What you need

- Flutter 3.38.1 or later, or Dart 3.10 or later without Flutter
- A supported target:

    | Platform | Architectures |
    | --- | --- |
    | Android 7.0+ (API 24) | arm64, x64, armv7 |
    | iOS 13+ | arm64; arm64 and x64 simulators |
    | macOS | arm64, x64 |
    | Windows | x64 |
    | Linux (glibc 2.28+) | x64 |

- No ZATCA account for the first example: it runs offline with a demonstration certificate

Flutter Web is not supported.

## Install

```sh
flutter pub add fatoority
```

```dart
import 'package:fatoority/fatoority.dart';
```

The package ships its native library for each platform and builds only the ones
your app targets. You do not need Rust, the NDK or CocoaPods changes.

## Complete example: a checkout screen

This screen issues a signed invoice when you tap the button and shows its QR
code ([download](../assets/examples/sdk/flutter/checkout_page.dart)).

```sh
flutter create zatca_demo && cd zatca_demo
flutter pub add fatoority qr_flutter
mkdir assets
curl -o assets/certificate.pem https://docs.fatoority.com/assets/examples/certificate.pem
curl -o assets/private-key.pem https://docs.fatoority.com/assets/examples/private-key.pem
```

The certificate and key are public test files, not credentials for a real
business. Declare them in `pubspec.yaml`:

```yaml
flutter:
  assets:
    - assets/certificate.pem
    - assets/private-key.pem
```

Save this as `lib/checkout_page.dart`:

```dart
--8<-- "docs/assets/examples/sdk/flutter/checkout_page.dart"
```

Use it as the home page in `lib/main.dart`:

```dart
import 'package:flutter/material.dart';
import 'checkout_page.dart';

void main() => runApp(const MaterialApp(home: CheckoutPage()));
```

```sh
flutter run
```

### Expected result

Tap **Issue invoice**. The screen shows a QR code with:

```text
Total with VAT: 115 SAR
Invoice 1 signed and validated
```

Each tap issues the next invoice in the chain. Scan the code with a ZATCA QR
reader to see the seller name, VAT number, timestamp, total and VAT amount.

## Complete example: plain Dart

To see the same steps without a UI, for a server, a CLI or a test, save this as
`bin/quickstart.dart` in a Dart project
([download](../assets/examples/sdk/flutter/quickstart.dart)):

```dart
--8<-- "docs/assets/examples/sdk/flutter/quickstart.dart"
```

```sh
dart create zatca_quickstart && cd zatca_quickstart
dart pub add fatoority
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
dart run bin/quickstart.dart
```

### Expected output

```text
Net: 100 SAR, VAT: 15 SAR, total with VAT: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

Your invoice hash differs because the issue time changes.

## What the code does

| Step | Call | Result |
| --- | --- | --- |
| Build | `InvoiceBuilder(...)..set...`, `builder.build()` | UBL XML with totals and VAT calculated from exact `Decimal` values |
| Sign | `signer.sign(invoice)` | ECDSA signature, invoice hash and QR code added to the XML |
| Validate | `Xml.validateZatcaAsync(xml, previousInvoiceHash: ...)` | UBL schema, all 257 ZATCA business rules, signature, QR and hash-chain checks, on a background isolate |

Building and signing take a few milliseconds and run on the calling isolate.
Validation loads the rules on first use, so call the `Async` variant from UI code.
Objects that hold native memory (`InvoiceSigner`, invoices, the client) have a
`dispose()` method; values such as totals and reports are plain Dart data.

## Report the invoice to ZATCA

Simplified (B2C) invoices are reported within 24 hours of issue. Store the signed
XML and report it when the device is online, using the credentials from
onboarding:

```dart
--8<-- "bindings/dart/example/api.dart:report"
```

Create the client once with
`ZatcaClient(Environment.nonProduction, timeout: const Duration(seconds: 30))`.
`error.isTransient` tells you when it is safe to send the same XML again. Never
sign an invoice a second time: ZATCA recognizes a repeat by its hash. Standard
(B2B) invoices use `clearStandardInvoice` and must be cleared before you give them
to the buyer.

An Android release build needs the internet permission in
`android/app/src/main/AndroidManifest.xml`; Flutter adds it to debug builds only:

```xml
<uses-permission android:name="android.permission.INTERNET"/>
```

A sandboxed macOS app needs the `com.apple.security.network.client` entitlement.

## Go live

1. **Onboard each device.** Generate the key and CSR on the device and exchange
   them for credentials:

    ```dart
    --8<-- "bindings/dart/example/api.dart:onboard"
    ```

    See the [CSR guide](../guides/csr.md) for the properties and the
    [API guide](../guides/api.md#obtain-credentials) for the OTP and compliance checks.

2. **Keep the chain.** Store the invoice counter and previous invoice hash with
   each invoice, in one database transaction.
3. **Protect the key.** Do not ship a private key in the app bundle. Generate it
   with `SigningKey.generate()` and keep it in the platform's secure storage, or
   in an HSM or KMS behind your server with
   [external signing](../guides/external-signing.md).
4. **Switch environment.** Use `Environment.simulation` for end-to-end tests and
   `Environment.production` to go live. Credentials belong to one environment.

## Common errors

| Error | Cause | Fix |
| --- | --- | --- |
| `version solving failed` on `pub add` | Dart older than 3.10 or Flutter older than 3.38.1 | `flutter upgrade` |
| The app fails to compile or load for Chrome | Flutter Web is not supported | Run on Android, iOS or desktop |
| `Unable to load asset: "assets/certificate.pem"` | The files are not declared under `flutter: assets:` in `pubspec.yaml` | Declare them and restart the app |
| `StateError` when using an invoice or builder | `build()` uses up the builder and `sign()` uses up the finalized invoice; `dispose()` ends any object | Read totals before signing, and read from the signed invoice afterwards |
| `ValidationException: invoice validation failed; Seller: Missing` | A required field was not set before `build()` | Read `error.details['issues']` for each field and set it |
| `InvalidInputException: invalid signing input: private key does not match signing certificate` | The key is not the one the certificate was issued for, often from a later CSR attempt | Use the key generated with the CSR that produced this certificate |
| `report.isValid` is `false` with no error findings | No `previousInvoiceHash` was passed, so the hash-chain stage could not run | Pass the previous invoice's hash |
| Finding `PIH_MISMATCH` | The hash in the invoice is not the one you passed to validation, often after a lost database write | Store the counter and hash in the same transaction as the invoice |
| `NetworkException` in an Android release build that worked in debug | The internet permission is missing from the main manifest | Add `android.permission.INTERNET` |
| `NetworkException` in a macOS app | The sandbox blocks outgoing connections | Add the `com.apple.security.network.client` entitlement |
| The app does not start on Windows: `VCRUNTIME140.dll` was not found | The Microsoft Visual C++ runtime is not installed | Ship the [Visual C++ v14 x64 redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) with your installer |
| Dropped frames while validating | The synchronous `Xml.validateZatca` on the UI isolate | Use `Xml.validateZatcaAsync` |
| `UnauthorizedException` | Token, secret and environment do not belong together | Use credentials issued for the client's environment |

Every SDK error is a `FatooraException` subclass with a stable `code`, a `kind`,
a `details` map and `isTransient`. See [errors](../reference/errors.md).

## FAQ

**Does it work offline?** Yes. Building, signing, QR generation and validation
run on the device. Only onboarding and reporting need the network, so a POS keeps
selling during an outage and reports later.

**Do I need a backend or the official ZATCA SDK?** No. The package contains a
native library written in Rust with the schemas and rules embedded.

**Has it been tested on real devices?** Android and iOS are tested on emulators
and simulators so far. Please [report](https://github.com/mqqz/fatoority/issues)
how it works on your hardware.

**Is local validation the same as ZATCA's?** It implements the schema and all 257
business-rule assertions of ZATCA SDK 238-R3.4.8 and is tested against recorded
results from the official SDK ([compatibility](../development/sdk-parity.md)). It
does not establish certificate issuer trust, and the gateway has the final word.

**Is it free?** Yes. The code is MIT or Apache-2.0 licensed
([source](https://github.com/mqqz/fatoority)). fatoority is not affiliated with ZATCA.

## Next steps

- [Dart and Flutter reference](../reference/bindings/dart.md): memory, isolates, values and errors
- [Package on pub.dev](https://pub.dev/packages/fatoority)
- [Invoice recipes](../guides/invoice-recipes.md): discounts, mixed VAT, credit notes, prepayments
- Other platforms: [Android (Kotlin and Java)](android.md), [Python](python.md), [Node.js](nodejs.md), [C#](csharp.md)
