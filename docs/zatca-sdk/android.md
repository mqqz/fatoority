---
title: ZATCA Android SDK - Kotlin and Java
description: ZATCA Phase 2 e-invoicing SDK for Android POS apps in Kotlin or Java. Build, sign and validate Saudi invoices on the device, even offline.
---

# ZATCA Android SDK: Kotlin and Java

`fatoority-android` is an open-source ZATCA Phase 2 (Fatoora) SDK for Android, for
Kotlin and Java. A point-of-sale app can build the invoice XML, sign it, generate
the receipt's QR code and validate it against ZATCA's rules on the device, without
a connection. It reports the invoice when the network is available.

The same API is published for the JVM, so the code also runs in a Kotlin or Java
backend and in your unit tests.

## What you need

- Android API 26 (Android 8.0) or later, on `arm64-v8a` or `x86_64`
- Kotlin or Java; the library itself runs on Java 8 and later
- No ZATCA account for the first example: it runs offline with a demonstration certificate

## Install the Android SDK

In `settings.gradle.kts`, make sure Maven Central is a repository:

```kotlin
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}
```

In the app's `build.gradle.kts`:

```kotlin
android {
    defaultConfig { minSdk = 26 }
}
dependencies {
    implementation("com.fatoority:fatoority-android:0.8.0")
}
```

The AAR includes the native libraries, R8 rules, the `INTERNET` permission and its
JNA and coroutines dependencies. Imports are `com.fatoora`.

For a JVM server, desktop app or local unit tests, use the desktop artifact
instead. Never add both to one module:

```kotlin
dependencies {
    implementation("com.fatoority:fatoority:0.8.0")
}
```

## Complete example: sign a ZATCA invoice on Android

Add this class to your app
([download](../assets/examples/sdk/kotlin/InvoiceIssuer.kt)). It builds a
simplified tax invoice from the sale lines, signs it, validates it locally and
returns plain values for your database and receipt printer.

```kotlin
--8<-- "docs/assets/examples/sdk/kotlin/InvoiceIssuer.kt"
```

Call it from a `ViewModel`, off the main thread. Each invoice needs the previous
one's counter and hash, so hold one lock from reading them until the new invoice is
saved. Otherwise a double tap can issue two invoices with the same counter:

```kotlin
// One lock per device, shared by every screen that issues invoices.
object InvoiceChain { val lock = Mutex() }   // kotlinx.coroutines.sync.Mutex

class CheckoutViewModel(private val issuer: InvoiceIssuer, private val store: InvoiceStore) : ViewModel() {
    val receipt = MutableStateFlow<IssuedInvoice?>(null)

    fun checkout(lines: List<SaleLine>) = viewModelScope.launch {
        receipt.value = withContext(Dispatchers.Default) {
            InvoiceChain.lock.withLock {
                val device = store.chainState()      // Counter and previous hash, from Room.
                val issued = issuer.issue(
                    invoiceId = "INV-${device.counter + 1}",
                    lines = lines,
                    counter = device.counter + 1,
                    previousHash = device.previousHash,
                )
                store.save(issued, counter = device.counter + 1)   // One transaction.
                issued
            }
        }
    }
}
```

For a first run, download the demonstration
[certificate.pem](../assets/examples/certificate.pem) and
[private-key.pem](../assets/examples/private-key.pem) into `app/src/main/assets`
and create the issuer with them. They are public test files, not credentials for a
real business:

```kotlin
fun Context.asset(name: String) = assets.open(name).bufferedReader().use { it.readText() }

val issuer = InvoiceIssuer(asset("certificate.pem"), asset("private-key.pem"))
```

`IssuedInvoice.qrCode` is the base64 text ZATCA requires in the receipt's QR
code. Encode it with any QR library, such as ZXing, and print or display it.

## Try it on your computer first

The same API runs on the JVM, which is the fastest way to see a result. Create a
folder with an empty `settings.gradle.kts` and this `build.gradle.kts`
([download](../assets/examples/sdk/kotlin/build.gradle.kts)):

```kotlin
--8<-- "docs/assets/examples/sdk/kotlin/build.gradle.kts"
```

Save this as `src/main/kotlin/Main.kt`
([download](../assets/examples/sdk/kotlin/Main.kt)):

```kotlin
--8<-- "docs/assets/examples/sdk/kotlin/Main.kt"
```

Download the demonstration files and run it:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
gradle run
```

### Expected output

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: SwdDSsEeUOC778vMLVNZk6mx9yHKCpiuR3dK/v0+ORY=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

Your invoice hash differs on every run because the UUID and issue time change.

## Use it from Java

Java sees the same classes with `getX()` getters and try-with-resources:

```java
--8<-- "docs/assets/examples/java/signing.java"
```

## Report the invoice to ZATCA

Simplified (B2C) invoices, which is what a POS issues, are reported within 24
hours of issue. Queue the signed XML and report it when the device is online,
using the credentials from onboarding:

```kotlin
suspend fun report(signedXml: String, token: String, secret: String) {
    val environment = Environment.NonProduction   // or Simulation, Production
    Config.create(environment).use { config ->
        ZatcaClient.create(config).use { client ->
            ProductionCsid.create(environment, null, token, secret).use { credentials ->
                SignedInvoice.fromXml(signedXml).use { invoice ->
                    client.reportSimplifiedInvoiceAsync(invoice, credentials, ClearanceMode.Disabled).use { response ->
                        response.ensureAccepted()   // A 2xx status alone is not acceptance.
                    }
                }
            }
        }
    }
}
```

The `...Async` extensions run the blocking call on `Dispatchers.IO`. Send exactly
the XML you stored: signing it again changes the hash and breaks the chain.
Standard (B2B) invoices use `clearStandardInvoiceAsync` and must be cleared before
you give them to the buyer. See the [API guide](../guides/api.md).

## Go live

1. **Onboard each device.** Every POS terminal is its own ZATCA device with its
   own key and certificate. Generate the key and CSR on the device with
   `CsrProperties` and `SigningKey` ([CSR guide](../guides/csr.md)), get an OTP
   from the Fatoora portal, then exchange the CSR for a compliance CSID, pass the
   compliance checks and request a production CSID
   ([API guide](../guides/api.md#obtain-credentials)).
2. **Keep the chain.** Store the invoice counter and previous invoice hash with
   each invoice, in one database transaction.
3. **Protect the key.** Encrypt it at rest with a key held in the Android
   Keystore, and do not ship it in the APK.
4. **Switch environment.** Use `Environment.Simulation` for end-to-end tests and
   `Environment.Production` to go live. Credentials belong to one environment.

## Common errors and fixes

| Error | Cause | Fix |
| --- | --- | --- |
| `Manifest merger failed : uses-sdk:minSdkVersion ... cannot be smaller than version 26` | The app's `minSdk` is below 26 | Set `minSdk = 26` |
| `Duplicate class com.fatoora...` at build time | Both `fatoority` and `fatoority-android` are dependencies | Keep `fatoority-android` in Android modules and `fatoority` in JVM modules |
| `UnsatisfiedLinkError` at first use | A 32-bit device or emulator (`armeabi-v7a`, `x86`) | Use an `arm64-v8a` device or an `x86_64` emulator image |
| The UI freezes or the system reports "Application Not Responding" | A blocking SDK call on the main thread | Use `withContext(Dispatchers.Default)` for building, signing and validation, and the `...Async` extensions for requests |
| `NetworkException` only behind a debugging proxy or corporate TLS inspection | TLS uses bundled public roots, not user-installed CAs or your network-security configuration | Use a [prepared request](../reference/bindings/kotlin.md#prepared-requests) with your own OkHttp client |
| `IllegalStateException` on a later call | An object was used after `close()` or outside its `use { }` block | Copy the values you need (as `IssuedInvoice` does) before closing |
| `InvalidInputException: invoice has been consumed` | The unsigned invoice was used after `signer.sign(invoice)`, or a builder after `build()` | Read from the signed invoice, or read what you need before signing |
| `ValidationException: invoice validation failed; Id: Empty; LineItems: Missing` | Required fields were not set before `build()` | Read `error.detailsJson` for each field and set it |
| `InvalidInputException: invalid signing input: private key does not match signing certificate` | The key is not the one the certificate was issued for, often from a later CSR attempt | Use the key generated with the CSR that produced this certificate |
| `report.isValid` is `false` and `report.hasErrors` is `false` | No `previous_invoice_hash` in the options, so the hash-chain stage could not run | Pass the previous invoice's hash |
| Finding `PIH_MISMATCH` | The hash in the invoice is not the one you passed to validation, often after a lost database write | Store the counter and hash in the same transaction as the invoice |
| `UnsatisfiedLinkError` or `VCRUNTIME140.dll` missing on a Windows JVM | The Microsoft Visual C++ runtime is not installed | Install the [Visual C++ v14 x64 redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) |

Every SDK error is a `FatooraException` subclass with a stable `code`, a `kind`
and `detailsJson`. See [errors](../reference/errors.md).

## FAQ

**Does signing work without internet?** Yes. Only onboarding and reporting need
the network, so a POS keeps selling during an outage and reports later.

**Do I need the official ZATCA Java SDK?** No. The AAR contains a native library
written in Rust with the schemas and rules embedded.

**Does it support 16 KB page sizes?** Yes. The native libraries are aligned for
16 KiB pages.

**Does passing local validation mean ZATCA will accept the invoice?** Not always.
The local checks cover the schema and all 257 business rules of ZATCA SDK
238-R3.4.8 and are [tested against the official SDK](../development/sdk-parity.md),
but the gateway also checks your certificate's issuer and has the final word.

## Next steps

- [Kotlin and Java reference](../reference/bindings/kotlin.md): ownership, types, errors and coroutines
- [Invoice recipes](../guides/invoice-recipes.md): discounts, mixed VAT, credit notes, prepayments
- [Validation guide](../guides/validation.md): reading reports and incomplete results
- Other platforms: [Flutter](flutter.md), [Python](python.md), [Node.js](nodejs.md), [C#](csharp.md)

fatoority is MIT or Apache-2.0 licensed and is not affiliated with ZATCA.
