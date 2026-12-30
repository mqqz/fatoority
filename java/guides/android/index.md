# Android

Source: https://docs.fatoority.com/java/guides/android/

Issue signed invoices on the device. It works without a connection and without a
server.

You need Android 8.0 (API 26) or later on `arm64-v8a` or `x86_64`.
Devices with 16 KB memory pages are supported.

## Add the package

Android has its own artifact. In the app's `build.gradle.kts`:

```kotlin
android {
    defaultConfig { minSdk = 26 }
}
dependencies {
    implementation("com.fatoority:fatoority-android:0.9.0")
}
```

It brings its own native libraries, R8 rules and `INTERNET` permission. Local unit
tests run on your computer, so they need `com.fatoority:fatoority` instead. Never
put both in one module.

## Issue an invoice

The classes are the same as on a server, so the
[quickstart code](https://docs.fatoority.com/java/#your-first-invoice) works in an app, with two changes:

- Read the certificate and key from app storage instead of the working folder.
  To try it, put the [practice certificate](https://docs.fatoority.com/assets/examples/certificate.pem) and
  [key](https://docs.fatoority.com/assets/examples/private-key.pem) in `app/src/main/assets` and open them
  with `getAssets().open(...)`.
- Run it off the main thread, on a **single-thread** executor. One thread also
  keeps a double tap from issuing two invoices with the same number:

```java
private static final ExecutorService INVOICES = Executors.newSingleThreadExecutor();

INVOICES.execute(() -> {
    // Your code: build, sign, and save in one transaction.
    IssuedInvoice issued = issueAndSave(sale);
    runOnUiThread(() -> showReceipt(issued));
});
```

The signed invoice's `getQrCode()` is the text for the receipt's [QR code](https://docs.fatoority.com/java/guides/qr/).

## Report when online

Save the signed XML in a queue and send exactly that text later. See
[report an invoice](https://docs.fatoority.com/java/guides/api/#report-an-invoice).

The call blocks, so run it from a `Worker` or another background thread.

The client trusts public certificate authorities only. It ignores certificates
installed on the device, so a debugging proxy or a company proxy blocks it. There, send
[prepared requests](https://docs.fatoority.com/java/reference/package/#prepared-requests) with your own OkHttp client.

## Before production

- Register every terminal as its own device, with its own key.
- Create the key on the device, encrypt it with the Android Keystore, and never ship it in the APK.
- Save the counter and the last hash with each invoice, in one database transaction.

## Questions

**Can I sell while the device is offline?** Yes. Creating, signing and validating need no
connection. Report the invoices within 24 hours.

**Do I need a server, or ZATCA's own SDK?** No. The library in the app has the schemas and all
257 business rules inside.

**Does it support 16 KB memory pages?** Yes. The native libraries are aligned for them.

**Does it run on 32-bit devices?** No, only on `arm64-v8a` and `x86_64`.

## Next

- [Get credentials](https://docs.fatoority.com/java/guides/api/#get-credentials)
- [Fix common errors](https://docs.fatoority.com/java/guides/troubleshooting/)
- [Go live](https://docs.fatoority.com/java/guides/go-live/)
