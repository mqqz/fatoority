---
title: ZATCA E-Invoicing in an Android App
description: Sign ZATCA Phase 2 invoices on an Android device in {{ language }}, even offline, and report them when the device is online.
---

# Android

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
    implementation("com.fatoority:fatoority-android:{{ version }}")
}
```

It brings its own native libraries, R8 rules and `INTERNET` permission. Local unit
tests run on your computer, so they need `com.fatoority:fatoority` instead. Never
put both in one module.

## Issue an invoice

=== "Kotlin"

    Add this class ([download](/assets/examples/sdk/kotlin/InvoiceIssuer.kt)). It
    returns plain values for your database and receipt printer.

    ```kotlin
    --8<-- "docs/assets/examples/sdk/kotlin/InvoiceIssuer.kt"
    ```

    Call it off the main thread. Hold one lock from reading the counter until the
    invoice is saved, or a double tap can issue two invoices with the same number:

    ```kotlin
    // One lock per device, shared by every screen that issues invoices.
    // Mutex is in kotlinx.coroutines.sync.
    object InvoiceChain { val lock = Mutex() }

    class CheckoutViewModel(
        private val issuer: InvoiceIssuer,
        private val store: InvoiceStore,
    ) : ViewModel() {
        val receipt = MutableStateFlow<IssuedInvoice?>(null)

        fun checkout(lines: List<SaleLine>) = viewModelScope.launch {
            receipt.value = withContext(Dispatchers.Default) {
                InvoiceChain.lock.withLock {
                    // From Room. Null for the first invoice.
                    val last = store.lastInvoice()
                    val number = (last?.counter ?: 0) + 1
                    val issued = issuer.issue("INV-$number", lines, last)
                    store.save(issued)
                    issued
                }
            }
        }
    }
    ```

    To try it, put the [practice certificate](/assets/examples/certificate.pem) and
    [key](/assets/examples/private-key.pem) in `app/src/main/assets`:

    ```kotlin
    fun Context.asset(name: String) = assets.open(name).bufferedReader().use { it.readText() }

    val issuer = InvoiceIssuer(asset("certificate.pem"), asset("private-key.pem"))
    ```

    `IssuedInvoice.qrCode` is the text for the receipt's [QR code](qr.md).

=== "Java"

    The classes are the same as on a server, so the
    [quickstart code](../index.md#your-first-invoice) works in an app, with two changes:

    - Read the certificate and key from app storage instead of the working folder.
      To try it, put the [practice certificate](/assets/examples/certificate.pem) and
      [key](/assets/examples/private-key.pem) in `app/src/main/assets` and open them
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

    The signed invoice's `getQrCode()` is the text for the receipt's [QR code](qr.md).

## Report when online

Save the signed XML in a queue and send exactly that text later. See
[report an invoice](api.md#report-an-invoice).

=== "Kotlin"

    In a coroutine, use `reportSimplifiedInvoiceAsync`. Every call to ZATCA has such a version, which
    [does not block the thread](../reference/package.md#coroutines).

=== "Java"

    The call blocks, so run it from a `Worker` or another background thread.

The client trusts public certificate authorities only. It ignores certificates
installed on the device, so a debugging proxy or a company proxy blocks it. There, send
[prepared requests](../reference/package.md#prepared-requests) with your own OkHttp client.

## Before production

- Register every terminal as its own device, with its own key.
- Create the key on the device, encrypt it with the Android Keystore, and never ship it in the APK.
- Save the counter and the last hash with each invoice, in one database transaction.

## Questions

**Can I sell while the device is offline?** The app can create, sign and validate simplified invoices
with a local key. Queue the signed XML for reporting within 24 hours.

**Do I need a server, or ZATCA's own SDK?** Local validation needs neither. The package includes
the UBL schemas and ZATCA business rules (257 assertion sites, 245 distinct rule IDs).

**Does it support 16 KB memory pages?** Yes. The native libraries are aligned for them.

**Does it run on 32-bit devices?** No, only on `arm64-v8a` and `x86_64`.

## Next

- [Get credentials](api.md#get-credentials)
- [Fix common errors](troubleshooting.md)
- [Go live](go-live.md)
