# Fatoority: ZATCA Phase 2 SDK for Kotlin, Java and Android

Open-source JVM library for Saudi Arabian e-invoicing (Fatoora). Generate, sign,
validate and submit ZATCA invoices from Kotlin or Java, on a server or an Android
device, without the official SDK.

- Standard and simplified tax invoices, credit notes, debit notes and prepayments
- UBL 2.1 XML generation with exact `BigDecimal` VAT and totals
- Offline XSD and business-rule validation (all 257 rules of ZATCA SDK 238-R3.4.8)
- ECDSA signing, invoice hashes and QR code generation, with the key in memory or in an HSM or KMS
- CSR generation and device onboarding (compliance and production CSIDs)
- Clearance and reporting APIs, or prepared requests for your own HTTP client

Runs on Java 8+ and Android API 26+. The native core is written in Rust and ships
inside the artifact. In the project's
[recorded benchmarks](https://docs.fatoority.com/benchmarks/) it ran validation at
75–85× and signing at 3.3–4.3× the speed of the official Java SDK on the tested fixtures.
[Documentation](https://docs.fatoority.com/kotlin/) ·
[Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

> Fatoority is not affiliated with or endorsed by ZATCA (Zakat, Tax and Customs Authority).

## Installation

The artifacts are on Maven Central under the group `com.fatoority`. Imports are
`com.fatoora`.

**Gradle** (`build.gradle.kts`):

```kotlin
repositories { mavenCentral() }
dependencies {
    implementation("com.fatoority:fatoority:0.8.0")
}
```

**Maven** (`pom.xml`):

```xml
<dependency>
  <groupId>com.fatoority</groupId>
  <artifactId>fatoority</artifactId>
  <version>0.8.0</version>
</dependency>
```

**Android** (app `build.gradle.kts`, with `mavenCentral()` in the repositories
under `dependencyResolutionManagement` in `settings.gradle.kts`):

```kotlin
dependencies {
    implementation("com.fatoority:fatoority-android:0.8.0")
}
```

Choose the desktop JAR or the Android AAR, not both. Each bundles the native
libraries for its platforms and brings in JNA and coroutines transitively; you do
not need Rust or a separate native build.

| Artifact | Platforms |
| --- | --- |
| `fatoority` | Linux x86-64 (glibc 2.28+), Windows x86-64, macOS arm64 |
| `fatoority-android` | Android API 26+ on `arm64-v8a` and `x86_64` |

Windows also needs the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).

## Quick start

Build a simplified invoice, sign it and check it against ZATCA's rules, all
offline. To try it without onboarding, use the demonstration
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples).

```kotlin
import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.math.BigInteger
import java.time.Instant
import java.time.temporal.ChronoUnit
import java.util.UUID

fun main() {
    // Hash of the previous invoice; this is the fixed value for a device's first one.
    val previousHash = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ=="

    val invoice = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
        builder.setId("INV-1001")
        builder.setUuid(UUID.randomUUID().toString())
        builder.setIssueDatetime(Instant.now().truncatedTo(ChronoUnit.SECONDS).toString())
        builder.setCurrency("SAR")
        builder.setInvoiceCounter(BigInteger.ONE)
        builder.setPreviousInvoiceHash(previousHash)
        builder.setVatCategory(VatCategory.Standard)
        Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222",
            additionalNumber = "5678", district = "Olaya").use { address ->
            builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN")
        }
        PaymentMeans.create("10").use { builder.addPaymentMeans(it) }
        builder.addLineItem("Notebook", BigDecimal("2"), "PCE", BigDecimal("50"), BigDecimal("15"),
            VatCategory.Standard)
        builder.build()
    }

    invoice.use {
        invoice.totals().use { println("${it.taxAmount} ${it.payableAmount}") } // 15 115

        // Sign with the certificate and key issued during onboarding.
        InvoiceSigner.fromPem(File("certificate.pem").readText(), File("private-key.pem").readText()).use { signer ->
            signer.sign(invoice).use { signed ->
                File("signed.xml").writeText(signed.xml)
                println(signed.qrCode)

                // Run ZATCA's XSD and business rules locally before submitting.
                Xml.validateZatca(signed.xml, """{"previous_invoice_hash":"$previousHash"}""").use { report ->
                    println("valid: ${report.isValid}")
                }
            }
        }
    }
}
```

Java uses the same classes, static factories and overloads, with
try-with-resources and `getX()` getters:

```java
import com.fatoora.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;

public class Sign {
    static String read(String path) throws java.io.IOException {
        return new String(Files.readAllBytes(Paths.get(path)), StandardCharsets.UTF_8);
    }

    public static void main(String[] args) throws Exception {
        try (InvoiceSigner signer = InvoiceSigner.fromPem(read("certificate.pem"), read("private-key.pem"));
             FinalizedInvoice invoice = FinalizedInvoice.fromXml(read("invoice.xml"));
             SignedInvoice signed = signer.sign(invoice)) {
            Files.write(Paths.get("signed.xml"), signed.getXml().getBytes(StandardCharsets.UTF_8));
            System.out.println(signed.getQrCode());
        }
    }
}
```

## Submit to ZATCA

Report a simplified invoice (or clear a standard one with `clearStandardInvoice`)
using the credentials from onboarding:

```kotlin
val environment = Environment.NonProduction // or Simulation, Production
Config.create(environment).use { config ->
    ZatcaClient.create(config).use { client ->
        ProductionCsid.create(environment, null, token, secret).use { credentials ->
            SignedInvoice.fromXml(File("signed.xml").readText()).use { invoice ->
                client.reportSimplifiedInvoice(invoice, credentials, ClearanceMode.Disabled, "en").use { response ->
                    response.ensureAccepted() // A successful HTTP status alone is not acceptance.
                }
            }
        }
    }
}
```

These calls block; on Android, run them off the main thread. See the
[reference](https://docs.fatoority.com/kotlin/reference/package/) for coroutines
and prepared requests.

## Onboard a device

Generate the signing key and the certificate signing request that ZATCA exchanges
for a compliance CSID:

```kotlin
CsrProperties.fromStr(File("csr.properties").readText()).use { properties ->
    SigningKey.generate().use { key ->
        properties.build(key, Environment.NonProduction).use { csr ->
            File("csr.pem").writeText(csr.toPem())
            File("key.pem").writeText(key.toPem())
        }
    }
}
```

## Guides

| Task | Guide |
| --- | --- |
| Step-by-step Android integration, common errors | [Integration guide](https://docs.fatoority.com/kotlin/guides/android/) |
| Build invoices, credit notes, discounts, mixed VAT | [Invoice creation](https://docs.fatoority.com/kotlin/guides/invoice-creation/), [recipes](https://docs.fatoority.com/kotlin/guides/invoice-recipes/) |
| Sign with a PEM key, or an HSM or cloud KMS | [Signing](https://docs.fatoority.com/kotlin/guides/invoice-signing/), [external signing](https://docs.fatoority.com/kotlin/guides/external-signing/) |
| Read validation reports | [Validation](https://docs.fatoority.com/kotlin/guides/validation/) |
| CSR, CSIDs, reporting and clearance | [CSR](https://docs.fatoority.com/kotlin/guides/csr/), [API requests](https://docs.fatoority.com/kotlin/guides/api/) |
| Full API, ownership and coroutines | [Kotlin / Java reference](https://docs.fatoority.com/kotlin/reference/package/) |

## Good to know

- **Closing.** Every native object is `AutoCloseable`. Close returned objects as
  well as the ones you construct. Close is idempotent and waits for active calls;
  later calls throw `IllegalStateException`. A phantom-reference queue is only a
  fallback, so close keys and large objects promptly. Native release does not
  erase managed strings or byte arrays.
- **Types.** Amounts, rates and quantities are exact `java.math.BigDecimal`
  values; unsigned counters are `BigInteger`; byte data is `ByteArray` / `byte[]`.
  Getters that return copied values are Kotlin properties (`getX()`, `isX()` or
  `hasX()` from Java); getters that return native objects stay methods so
  ownership is explicit. Codes are enums such as `Environment.NonProduction` and
  `VatCategory.Standard`. Response statuses are a nullable enum, with the exact
  text in the matching `*Raw` property. `null` and empty strings stay distinct.
- **Errors.** Failures throw a `FatooraException` subclass per kind, such as
  `InvalidInputException`, `ValidationException`, `XmlException` or
  `NetworkException`, each with `code`, `kind`, `message` and `detailsJson`.
- **Validation.** Passing locally does not establish certificate issuer trust or
  acceptance by the ZATCA gateway.
- **Android.** TLS uses bundled Mozilla/WebPKI roots, not user-installed CAs or
  the app's network-security configuration; use prepared requests with your own
  HTTP client when you need that trust policy. Native libraries support 16 KiB
  pages, and the AAR ships consumer shrinker rules.
- **Internals.** `com.fatoora.raw` is an implementation detail that bypasses
  ownership, text validation and concurrency guards. Import `com.fatoora`.

## License

Original SDK code is `MIT OR Apache-2.0`. The native libraries also contain
ZATCA-derived rule predicates and messages under their own terms. Packages ship
`THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, `LICENSE-APACHE` and `licenses/zatca/`.
See [third-party notices](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md).

Building from source is covered in
[DEVELOPMENT.md](https://github.com/mqqz/fatoority/blob/main/bindings/kotlin/DEVELOPMENT.md).
