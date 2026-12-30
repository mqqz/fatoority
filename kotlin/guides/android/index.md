# Android

Source: https://docs.fatoority.com/kotlin/guides/android/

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

Add this class ([download](https://docs.fatoority.com/assets/examples/sdk/kotlin/InvoiceIssuer.kt)). It
returns plain values for your database and receipt printer.

```kotlin
// Issues signed ZATCA simplified invoices on an Android device or the JVM.
import com.fatoora.*
import java.math.BigDecimal
import java.math.BigInteger
import java.time.OffsetDateTime
import java.util.UUID

data class SaleLine(
    val description: String,
    val quantity: BigDecimal,
    val unitPrice: BigDecimal,
)

/** Plain values, safe to keep after the native objects are closed. */
data class IssuedInvoice(
    val uuid: String,
    val counter: Long,
    val invoiceHash: String,
    val qrCode: String, // Text to draw as the receipt's QR code.
    val payable: BigDecimal,
    val xml: String, // Report this to ZATCA within 24 hours.
)

class InvoiceIssuer(
    certificatePem: String,
    privateKeyPem: String,
) : AutoCloseable {
    // Load the certificate and key once per device, not per sale.
    private val signer = InvoiceSigner.fromPem(certificatePem, privateKeyPem)

    /**
     * [last] is the device's last invoice, or null for its first one. Save
     * the returned counter and invoiceHash (for example in Room) before the
     * next sale.
     * Blocking; call it off the main thread.
     */
    fun issue(
        invoiceId: String,
        lines: List<SaleLine>,
        last: IssuedInvoice?,
    ): IssuedInvoice {
        val position = last?.let {
            val counter = BigInteger.valueOf(it.counter)
            ChainPosition.after(counter, it.invoiceHash)
        } ?: ChainPosition.first()
        return position.use { issue(invoiceId, lines, position) }
    }

    private fun issue(
        invoiceId: String,
        lines: List<SaleLine>,
        position: ChainPosition,
    ): IssuedInvoice {
        val uuid = UUID.randomUUID().toString()
        val invoice = InvoiceBuilder.create(
            InvoiceTypeKind.Tax, InvoiceSubType.Simplified,
        ).use { builder ->
            builder.setId(invoiceId)
            builder.setUuid(uuid)
            builder.setIssueDatetime(OffsetDateTime.now())
            builder.setCurrency("SAR")
            builder.setChainPosition(position)
            Address.create(
                "SA", "Riyadh", "King Fahd Road", "1234", "12222",
                additionalNumber = "5678", district = "Olaya",
            ).use { address ->
                builder.setSeller(
                    "Example Store", address,
                    "399999999900003", "7003339333", "CRN",
                )
            }
            // 10 = cash
            PaymentMeans.create("10").use { builder.addPaymentMeans(it) }
            for (line in lines) {
                builder.addLineItem(
                    line.description, line.quantity, "PCE",
                    line.unitPrice, BigDecimal("15"), VatCategory.Standard,
                )
            }
            builder.build()
        }
        return invoice.use {
            signer.sign(invoice).use { signed ->
                // An invoice that fails here was not issued, so the next
                // one can take its place.
                signed.validateForIssuance(position).close()
                val payable = signed.totals().use { it.payableAmount }
                IssuedInvoice(
                    uuid = uuid,
                    counter = position.invoiceCounter.toLong(),
                    invoiceHash = signed.invoiceHash,
                    qrCode = signed.qrCode,
                    payable = payable,
                    xml = signed.xml,
                )
            }
        }
    }

    override fun close() = signer.close()
}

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

To try it, put the [practice certificate](https://docs.fatoority.com/assets/examples/certificate.pem) and
[key](https://docs.fatoority.com/assets/examples/private-key.pem) in `app/src/main/assets`:

```kotlin
fun Context.asset(name: String) = assets.open(name).bufferedReader().use { it.readText() }

val issuer = InvoiceIssuer(asset("certificate.pem"), asset("private-key.pem"))
```

`IssuedInvoice.qrCode` is the text for the receipt's [QR code](https://docs.fatoority.com/kotlin/guides/qr/).

## Report when online

Save the signed XML in a queue and send exactly that text later. See
[report an invoice](https://docs.fatoority.com/kotlin/guides/api/#report-an-invoice).

In a coroutine, use `reportSimplifiedInvoiceAsync`. Every call to ZATCA has such a version, which
[does not block the thread](https://docs.fatoority.com/kotlin/reference/package/#coroutines).

The client trusts public certificate authorities only. It ignores certificates
installed on the device, so a debugging proxy or a company proxy blocks it. There, send
[prepared requests](https://docs.fatoority.com/kotlin/reference/package/#prepared-requests) with your own OkHttp client.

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

- [Get credentials](https://docs.fatoority.com/kotlin/guides/api/#get-credentials)
- [Fix common errors](https://docs.fatoority.com/kotlin/guides/troubleshooting/)
- [Go live](https://docs.fatoority.com/kotlin/guides/go-live/)
