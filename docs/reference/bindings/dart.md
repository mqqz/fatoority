---
title: Dart and Flutter ZATCA E-Invoicing Library
description: Install fatoority from pub.dev for Dart or Flutter. Find supported platforms, app permissions, memory rules and ZATCA integration examples.
---

# Dart and Flutter package reference

New to the SDK? Start with the [Flutter and Dart integration guide](../../zatca-sdk/flutter.md):
install, a complete example, expected output and common errors.

Use `package:fatoority` to build, sign and validate invoices and send ZATCA API requests
from Dart or Flutter. Amounts are exact `Decimal` values, timestamps are `DateTime`,
API requests return futures, and failures throw a `FatooraException` subclass for each
error kind.

## Install from pub.dev

```sh
dart pub add fatoority     # or: flutter pub add fatoority
```

```dart
import 'package:fatoority/fatoority.dart';
```

The package needs Dart 3.10 or Flutter 3.38.1, or later. It includes the native library
for each platform below, and your app only gets the libraries for the platforms you
build. You do not need Rust.

| Platform | Architectures |
| --- | --- |
| Android 7.0+ (API 24) | arm64, x64, armv7 |
| iOS 13+ | arm64; arm64 and x64 simulators |
| macOS | arm64, x64 |
| Windows | x64 |
| Linux (glibc 2.28+) | x64 |

Flutter Web, musl/Alpine, Linux ARM64 and Windows ARM64 are not included. Android and
iOS are tested on emulators and simulators, not on physical devices. Building for a
platform that is not listed fails with `fatoority has no native library for ...`.

Windows also needs the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).
The native DLL imports `VCRUNTIME140.dll`, which is not in the package. Install it with your
app if your users may not have it.

### App permissions

An Android app that calls the ZATCA API needs the internet permission in
`android/app/src/main/AndroidManifest.xml`. Flutter only adds it to debug builds:

```xml
<uses-permission android:name="android.permission.INTERNET"/>
```

A sandboxed macOS app needs the `com.apple.security.network.client` entitlement in both
its debug and release entitlements. Signing and validation need no permission.

## Create an invoice

```dart
--8<-- "bindings/dart/example/example.dart"
```

## Memory

Some objects hold native memory. It is released when Dart collects the object, but the
garbage collector does not see how large it is, so release it yourself in loops and
long-running apps:

| Objects | What to do |
| --- | --- |
| `SigningKey`, `InvoiceSigner`, `Certificate`, `InvoiceBuilder`, `LineItemBuilder`, `FinalizedInvoice`, `SignedInvoice`, pending signatures, `PreparedRequest`, `ZatcaClient` | Call `dispose()` when finished, usually in `finally` |
| Values, results and exceptions, such as `Address`, `InvoiceLineItem`, `InvoiceData`, `ZatcaValidationReport` | Nothing; these are plain Dart data |
| `Csr`, `CsrProperties`, `PublicKey`, `ComplianceCsid`, `ProductionCsid` | Nothing; they are small |

Calling `dispose()` twice is safe. Using an object afterwards throws `StateError`.
Building an invoice uses its builder up, and signing uses up the finalized invoice, even
when they fail. Using either again also throws `StateError`.

A loop that never awaits also stops Dart from collecting objects you did not dispose.
Disposing, or an occasional `await`, keeps memory level. Releasing native memory does
not guarantee that a private key is erased from it.

## Isolates and Flutter

Validation can take long enough to drop frames, above all the first time, when the rules
load. `Xml.validateAsync` and `Xml.validateZatcaAsync` run on a background isolate, and
API requests never block. Signing and building run on the calling isolate.

Plain Dart data can be sent between isolates, so you can parse an invoice on a background
isolate and return its contents:

```dart
final data = await Isolate.run(() => SignedInvoice.fromXml(xml).data);
```

Objects that hold native memory, the other two groups in the table above, cannot be sent.
Send the XML or PEM text and recreate them there.

## Values

| Value | Dart type |
| --- | --- |
| Quantity, price, rate or amount | `Decimal`, exported by the package and converted exactly |
| Timestamp | `DateTime`; read back in UTC |
| Date without a time | `String`, `YYYY-MM-DD` |
| Optional value | Nullable type or optional named argument |
| Binary input / output | `List<int>` / `Uint8List` |
| Invoice flags | `Set<InvoiceFlag>` |
| Invoice counter | `int`, up to 2^63 - 1 |
| Response status | Nullable enum; `null` when absent, `unknown` when not recognized. The `*Raw` property holds the exact text |

Values such as `Address`, `InvoiceLineItem` and `InvoiceData` are equal when their contents
are, and print their contents. That includes names and VAT numbers, so mind your logs.
Credentials and keys never print theirs.

Create amounts from text or integers, such as `Decimal.parse('10.50')`. A `double` cannot
hold most decimal amounts exactly. See [decimal numbers](../numbers.md).

## Errors

| Code | `ErrorKind` | Exception |
| --- | --- | --- |
| 1 | `invalidInput` | `InvalidInputException` |
| 2 | `validation` | `ValidationException` |
| 3 | `parse` | `ParseException` |
| 4 | `xml` | `XmlException` |
| 5 | `crypto` | `CryptoException` |
| 6 | `io` | `IoException` |
| 7 | `network` | `NetworkException` |
| 8 | `unauthorized` | `UnauthorizedException` |
| 9 | `internal` | `InternalException` |
| 10 | `api` | `ApiException` |

A code this version does not know throws plain `FatooraException` with a `null` `kind`.
Every exception has `code`, `message`, a `details` map and `isTransient`. See
[structured error details](../errors.md).

```dart
--8<-- "bindings/dart/example/validation.dart:errors"
```

## Local validation

| Method | Returns |
| --- | --- |
| `Xml.validate(xml)` | Nothing on schema success; throws `ValidationException` for a schema violation and `XmlException` for malformed XML |
| `Xml.validateZatca(xml, {previousInvoiceHash, evaluatedAt})` | `ZatcaValidationReport`, including for a rejected or incomplete invoice |
| `Xml.validateAsync`, `Xml.validateZatcaAsync` | Futures of the same results, computed on a background isolate |
| `Xml.hash(xml)` | Base64 invoice hash |

```dart
--8<-- "bindings/dart/example/validation.dart:validation"
```

`isValid` is true only when validation is complete and found no errors. Without
`previousInvoiceHash`, the stage that needs it reports `contextRequired` and the report is
incomplete. `evaluatedAt` is the time for time-dependent rules, and defaults to now.

Schemas and rules are included, so validation needs no external SDK or network. It does not
establish gateway acceptance or certificate issuer trust. See the
[validation reference](../invoice-validation.md).

## API requests

```dart
--8<-- "bindings/dart/example/api.dart:client"
```

`timeout` limits each whole request, from connecting until the response is read. It is
rounded up to whole milliseconds, and a request that exceeds it throws `NetworkException`.
Without it there is no limit. A zero, negative or longer-than-4294967.295-second timeout
throws `ArgumentError`.

| Method | Inputs | Returns a future of |
| --- | --- | --- |
| `requestComplianceCsid` | `Csr`, OTP | `ComplianceCsid` |
| `requestProductionCsid` | `ComplianceCsid` | `ProductionCsid` |
| `renewCsid` | `ProductionCsid`, `Csr`, OTP | `ProductionCsid` |
| `checkInvoiceCompliance` | `SignedInvoice`, `ComplianceCsid` | `ValidationResponse` |
| `reportSimplifiedInvoice` | `SignedInvoice`, `ProductionCsid` | `ValidationResponse` |
| `clearStandardInvoice` | `SignedInvoice`, `ProductionCsid` | `ValidationResponse` |

Renewal, reporting and clearance also take an optional `acceptLanguage`, the language of
ZATCA's messages. Reporting and clearance set the right clearance header themselves; the
optional `clearanceMode` overrides it.

A returned response is not necessarily accepted. Check `outcome` or call
`ensureAccepted()`. Calling `client.dispose()` stops running requests, which then throw
`NetworkException`; ZATCA may still have received them.

Requests are never retried, and redirects are not followed. `isTransient` is true when a
failure may clear on its own. ZATCA may already have accepted the invoice, so resend the
same signed XML and never a newly signed copy: ZATCA recognizes its hash and answers with
`InvoiceOutcome.duplicate`.

```dart
--8<-- "bindings/dart/example/api.dart:report"
```

Clearance returns the invoice to give the buyer:

```dart
--8<-- "bindings/dart/example/api.dart:clear"
```

See the [API reference](../api-client.md) for response fields and credentials.

### Your own HTTP client

By default the client uses `dart:io` and the certificates that Dart trusts on the device.
`dart:io` has its own network stack, so Android's network security configuration does not
apply to it. Pass any [`package:http`](https://pub.dev/packages/http) client as `httpClient`
to control proxies or certificates. `ZatcaClient` does not close one you pass in. It should
not retry requests or log their headers, which contain credentials.

### Prepared requests

To send a request with something other than `package:http`, use the `prepare` form of any
method above. It sends nothing:

```dart
final request = client.prepareReportSimplifiedInvoice(invoice, credentials);
try {
  final (status, body) = await send(
    request.method,
    request.url,
    request.headers,
    request.body,
  );
  request.decode(status, body).ensureAccepted();
} finally {
  request.dispose();
}
```

`send` is your own function. It must send exactly those values and not follow redirects.
Pass every response to `decode`, including non-2xx ones: it returns the same type as the
method, or throws the matching exception. Prepared requests hold copies of what they need,
so you can dispose the client and invoice first. Headers contain credentials: do not log them.

## Keep private keys safe

Do not ship a private key inside an app. Generate it on the device with
`SigningKey.generate()` and store it in the platform's secure storage, or keep it in an
[HSM or KMS](../../guides/external-signing.md) and sign through your server.

## License

The Dart code is `MIT OR Apache-2.0`. The native libraries contain ZATCA-derived rule
predicates and messages under their own terms. The package's `LICENSE` file holds every
notice, so Flutter's license page (`showLicensePage`) shows them in your app. See the
[third-party notices](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md).
