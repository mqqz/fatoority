# ZATCA Phase 2 Kotlin SDK

Source: https://docs.fatoority.com/kotlin/

Create, sign and validate a Saudi e-invoice (ZATCA Phase 2, Fatoora) in a few
minutes. This runs on your computer. You need no ZATCA account and no internet
connection after the install.

## Set up a project

You need JDK 17 or later and Gradle 8. For an Android app, follow
[the Android guide](https://docs.fatoority.com/kotlin/guides/android/) instead.

```sh
mkdir -p zatca-demo/src/main/kotlin && cd zatca-demo
curl -O https://docs.fatoority.com/assets/examples/kotlin/build.gradle.kts
curl -O https://docs.fatoority.com/assets/examples/kotlin/settings.gradle.kts
```

To add it to a project you already have:

```kotlin
implementation("com.fatoority:fatoority:0.9.0")
```

You import it as `com.fatoora`.

Then download a practice certificate and key. They are public, so use them only
for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Your first invoice

This sells two notebooks at SAR 50 each, plus 15% VAT.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/sdk/kotlin/Main.kt):

```kotlin title="src/main/kotlin/Main.kt"
// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.time.OffsetDateTime
import java.util.UUID
import kotlin.system.exitProcess

// 1. Build the invoice. Totals and VAT are calculated for you.
fun buildInvoice(position: ChainPosition): FinalizedInvoice =
    InvoiceBuilder.create(
        InvoiceTypeKind.Tax, InvoiceSubType.Simplified,
    ).use { builder ->
        builder.setId("INV-1001")
        builder.setUuid(UUID.randomUUID().toString())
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
        builder.addLineItem(
            "Notebook", BigDecimal("2"), "PCE",
            BigDecimal("50"), BigDecimal("15"), VatCategory.Standard,
        )
        builder.build()
    }

// 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
// hash chain and certificate. It throws if a check fails, and returns the
// XML to store and send.
fun validate(signed: SignedInvoice, position: ChainPosition): String =
    signed.validateForIssuance(position).use { validated ->
        for (warning in validated.warnings) {
            println("Warning: ${warning.code} ${warning.message}")
        }
        validated.invoice().use { it.xml }
    }

fun main() {
    // The place of this invoice in the chain of the device. After the first
    // one, store the counter and hash of each invoice, and use
    // ChainPosition.after(counter, hash).
    val position = ChainPosition.first()
    try {
        buildInvoice(position).use { invoice ->
            invoice.totals().use {
                println(
                    "Net: ${it.lineExtension} SAR, " +
                        "VAT: ${it.taxAmount} SAR, " +
                        "payable: ${it.payableAmount} SAR"
                )
            }
            // 2. Sign it. This adds the cryptographic stamp, the
            // invoice hash and the QR code.
            InvoiceSigner.fromPem(
                File("certificate.pem").readText(),
                File("private-key.pem").readText(),
            ).use { signer ->
                signer.sign(invoice).use { signed ->
                    println("Invoice hash: ${signed.invoiceHash}")
                    println("QR payload: ${signed.qrCode.take(32)}...")
                    val signedXml = validate(signed, position)
                    println("Local ZATCA validation: passed")
                    File("signed.xml").writeText(signedXml)
                    println("Saved signed.xml")
                }
            }
        }
    } catch (error: IssuanceValidationException) {
        for (finding in error.findings) {
            System.err.println(
                "${finding.severity}: ${finding.code} ${finding.message}"
            )
        }
        System.err.println("Local ZATCA validation failed; nothing was saved")
        exitProcess(1)
    } catch (error: FatooraException) {
        val name = error.javaClass.simpleName
        System.err.println("$name (code ${error.code}): ${error.message}")
        exitProcess(1)
    }
}

```

Run it:

```sh
gradle -q run
```

You should see:

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

`signed.xml` is a complete Phase 2 invoice, with its signature, hash and QR code.
Your hash will be different, because every invoice has its own ID and time.

## What happened

1. You gave the seller and the items, and fatoority calculated the VAT and wrote the XML.
2. Signing added the signature, the hash and the QR code.
3. The strict check ran all of ZATCA's business rules on your computer. It also compared the
   invoice with the certificate and with its place in the chain.

Nothing was sent to ZATCA. [How e-invoicing works](https://docs.fatoority.com/kotlin/concepts/e-invoicing/) explains the
signature, the chain and the two kinds of invoice in five minutes.

## Add it to your application

There are complete examples for [Spring Boot](https://docs.fatoority.com/kotlin/guides/spring-boot/) and
[Android](https://docs.fatoority.com/kotlin/guides/android/). Android has its own package.

Wherever it runs, four things matter:

- Load the certificate and key once, when the application starts, and reuse the signer.
- Keep the counter and the last hash in your database, because every invoice contains the hash
  of the one before it. Lock the device while you issue an invoice, and save everything in one
  transaction.
- Store the signed XML exactly as you got it. Even formatting it breaks the signature.
- ZATCA must clear a standard (B2B) invoice before you give it to the buyer. You can hand over a
  simplified (B2C) invoice right away, and report it within 24 hours.

## Common errors

| You see | Do this |
| --- | --- |
| `minSdkVersion ... cannot be smaller than version 26` | Set `minSdk = 26`. |
| `Duplicate class com.fatoora...` | Use `fatoority-android` in Android modules and `fatoority` elsewhere, never both. |
| `UnsatisfiedLinkError` on Android | Use an `arm64-v8a` device or an `x86_64` emulator. 32-bit devices are not supported. |
| `UnsatisfiedLinkError` or `VCRUNTIME140.dll` on Windows | Install the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist). |

[Fix common errors](https://docs.fatoority.com/kotlin/guides/troubleshooting/) has the errors from building, validating and
sending. For a ZATCA code such as `BR-KSA-98`, see
[ZATCA errors explained](https://fatoority.com/errors/).

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually. The library checks the schema and all 257
business rules of ZATCA's SDK, but ZATCA has the final word. See
[what local validation proves](https://docs.fatoority.com/kotlin/concepts/validation/).

**Which invoices can it create?** Standard (B2B) and simplified (B2C) tax invoices, credit notes,
debit notes and prepayments.

**Which Java versions work?** Java 8 and later on servers and desktops, and Android 8.0
(API 26) and later.

**Does it run in Docker?** Yes, on an x86-64 image with glibc, such as Debian or Ubuntu. Alpine
is not supported.

**How fast is it?** In [our benchmarks](https://docs.fatoority.com/benchmarks/), validation was over 85 times as fast
as ZATCA's own Java SDK, and signing 3 to 4 times.

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](https://docs.fatoority.com/kotlin/reference/xml-and-schemas/#licenses).

## Next

- [Send your first sandbox invoice](https://docs.fatoority.com/kotlin/guides/sandbox-walkthrough/)  
  One complete program that you run offline, then against ZATCA's test system.
- [Discounts, VAT and credit notes](https://docs.fatoority.com/kotlin/guides/invoice-recipes/)  
  Short recipes, with prepayments and other VAT rates.
- [Validate an invoice](https://docs.fatoority.com/kotlin/guides/validation/)  
  Check your own invoices, or those of another system.
- [Read the QR code](https://docs.fatoority.com/kotlin/guides/qr/)  
  Get its text and draw it on a receipt.
- [Create a CSR and private key](https://docs.fatoority.com/kotlin/guides/csr/)  
  The first step to register a device with ZATCA.
- [Report and clear invoices](https://docs.fatoority.com/kotlin/guides/api/)  
  Get credentials, send invoices and read the result.
- [Sign with an HSM or KMS](https://docs.fatoority.com/kotlin/guides/external-signing/)  
  Keep the private key out of your application.
- [Go live](https://docs.fatoority.com/kotlin/guides/go-live/)  
  Move from the sandbox to production.
