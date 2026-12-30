---
title: Dart and Flutter Package Reference
description: How the fatoority Dart package works. Supported platforms, app permissions, Dart types, memory, isolates, and your own HTTP client.
---

# Dart package

```dart
import 'package:fatoority/fatoority.dart';
```

## Platforms

You need Dart 3.10 or Flutter 3.38.1, or later. Your app only gets the native libraries for the
platforms you build.

| Platform | Architectures |
| --- | --- |
| Android 7.0 (API 24) or later | arm64, x64, armv7 |
| iOS 13 or later | arm64, and simulators on arm64 and x64 |
| macOS | arm64, x64 |
| Windows | x64 |
| Linux with glibc 2.28 or later | x64 |

Flutter Web, Alpine, and Linux and Windows on ARM are not supported. Android and iOS are tested
on emulators and simulators, not on real devices yet. On other platforms the build stops with
`fatoority has no native library for ...`.

Windows also needs the
[Microsoft Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)
(v14, x64). Install it with your app if your users may not have it.

### App permissions

Only API requests need a permission.

- **Android:** add this to `android/app/src/main/AndroidManifest.xml`. Flutter adds it to debug
  builds only.

    ```xml
    <uses-permission android:name="android.permission.INTERNET"/>
    ```

- **macOS:** add the `com.apple.security.network.client` entitlement for debug and for release.

## Values

| Value | Dart type |
| --- | --- |
| Amount, quantity or rate | `Decimal`, which the package exports. Use `Decimal.parse('10.50')`. A `double` cannot hold most amounts exactly. |
| Date and time | `DateTime`. You get UTC back. |
| Date | `String`, as `YYYY-MM-DD` |
| Bytes | `List<int>` as input, `Uint8List` as output |
| Invoice counter | `int` |
| Invoice flags | `Set<InvoiceFlag>` |

A status in a ZATCA response is `null` when it is missing, and `unknown` when this version does
not know it. Then the property that ends in `Raw`, such as `reportingStatusRaw`, has ZATCA's
text.

`Address`, `InvoiceLineItem`, `InvoiceData` and similar values are equal when their contents are
equal. Printing one shows names and VAT numbers, so take care with logs. Keys and credentials
never print their contents.

## Memory

| Objects | What to do |
| --- | --- |
| `SigningKey`, `InvoiceSigner`, `Certificate`, `InvoiceBuilder`, `LineItemBuilder`, `FinalizedInvoice`, `SignedInvoice`, `ClearedInvoice`, `LocallyValidatedInvoice`, `PreparedRequest`, `ZatcaClient` and pending signatures | Call `dispose()`, usually in `finally` |
| `Csr`, `CsrProperties`, `PublicKey`, `ComplianceCsid`, `ProductionCsid` | Nothing. They are small. |
| Values, reports, responses and exceptions | Nothing. They are plain Dart data. |

If you forget `dispose()`, Dart frees the memory later. That can take long in a loop, because
Dart does not see how large these objects are. Disposing twice is safe. Using an object after
that throws `StateError`.

Building uses up the builder, and signing uses up the finalized invoice, even when they fail.
To try again, start with a new one.

## Isolates

Validation can take long enough to make the screen stutter, most of all the first time.
`Xml.validateAsync` and `Xml.validateZatcaAsync` run on another isolate. For
`SignedInvoice.validateForIssuance`, [do that yourself](../guides/flutter.md#strict-check). API requests never
block. Building and signing run where you call them.

Plain Dart data can go to another isolate, but the objects in the first two rows above cannot.
Send XML or PEM text, or read the values you need first:

```dart
final data = await Isolate.run(() => SignedInvoice.fromXml(xml).data);
```

## API requests

`ZatcaClient(environment, timeout: const Duration(seconds: 30))` limits each request to 30
seconds. The default is 60. For your own test server and more, see
[client settings](api-client.md#client-settings). `client.dispose()` stops the requests that are
still running. ZATCA may already have received them.

### Your own HTTP client

The client uses `dart:io`, and the certificates that Dart trusts on the device. Android's network
security configuration does not change that. For a [proxy](api-client.md#proxies) or your own certificates, pass any
[`package:http`](https://pub.dev/packages/http) client as `httpClient`. You close it yourself.
It should not send requests again by itself, or log the headers: they contain your credentials.

### Prepared requests

To send a request with something else, use the method that starts with `prepare`:

```dart
final request = client.prepareReportSimplifiedInvoice(invoice, credentials);
try {
  // `send` is your own function. It must not follow redirects.
  final (status, headers, body) = await send(request.method, request.url, request.headers, request.body);
  final response = ZatcaHttpResponse(status: status, headers: headers, body: body);
  request.decodeResponse(response).ensureAccepted();
} finally {
  request.dispose();
}
```

Pass every response to `decodeResponse`, failures too. It returns what the normal method returns, or
throws the same exception.

## Keep private keys safe

Never put a private key in the app you ship. Create it on the device with
`SigningKey.generate()` and keep it in secure storage. Or keep it on a server, and sign with
[an HSM or a cloud key service](../guides/external-signing.md).
