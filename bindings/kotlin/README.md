# fatoority: ZATCA Phase 2 SDK for Kotlin, Java and Android

fatoority is an open-source library for Saudi e-invoicing (Fatoora), for Kotlin and Java on a server
or an Android device. It builds, signs, checks and submits ZATCA invoices without ZATCA's own SDK.

Documentation: [Java](https://docs.fatoority.com/java/) · [Kotlin](https://docs.fatoority.com/kotlin/) · [Spring Boot](https://docs.fatoority.com/java/guides/spring-boot/) ·
[Android](https://docs.fatoority.com/kotlin/guides/android/)

[Free ZATCA tools](https://fatoority.com/tools/) ·
[ZATCA errors explained](https://fatoority.com/errors/) · [Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

- Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL 2.1 XML
- VAT and totals, calculated with `BigDecimal`
- Offline UBL 2.1 validation and ZATCA SDK 238-R3.4.8 business rules (257 assertion sites, 245 distinct rule IDs)
- Signatures, invoice hashes and QR codes, with the key in memory or in an HSM or KMS
- CSRs, and the compliance and production credentials (CSIDs) of a device
- Reporting and clearance, with the built-in client or your own

> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

## Installation

The artifacts are on Maven Central. The package to import is `com.fatoora`.

**Gradle** (`build.gradle.kts`):

```kotlin
repositories { mavenCentral() }
dependencies {
    implementation("com.fatoority:fatoority:0.9.0")
}
```

**Maven** (`pom.xml`):

```xml
<dependency>
  <groupId>com.fatoority</groupId>
  <artifactId>fatoority</artifactId>
  <version>0.9.0</version>
</dependency>
```

**Android** (`build.gradle.kts` of the app, with `mavenCentral()` under
`dependencyResolutionManagement` in `settings.gradle.kts`):

```kotlin
dependencies {
    implementation("com.fatoority:fatoority-android:0.9.0")
}
```

Use one of the two artifacts. Each has the native libraries for its platforms, and brings JNA and
the Kotlin coroutines library with it.

| Artifact | Needs | Platforms |
| --- | --- | --- |
| `fatoority` | Java 8 or later | Linux on x86-64 with glibc 2.28 or later, Windows on x86-64, macOS on Apple silicon |
| `fatoority-android` | Android 8.0 (API 26) or later | `arm64-v8a`, `x86_64` |

Alpine is not supported. Windows also needs the
[Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).
The native DLL imports `VCRUNTIME140.dll`, which is not in the JAR.

## Quick start

This program builds a simplified invoice, signs it and runs the strict check: the schema,
ZATCA's rules, the signature, the QR code, the certificate and the invoice's place in the chain.
Nothing is sent. You need fatoority 0.9 or later.

To try it without a ZATCA account, save
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples)
next to your program. They are public, so use them only for testing.

### Java

```java
import com.fatoora.*;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.OffsetDateTime;
import java.util.UUID;

public class Main {
    static String read(String path) throws java.io.IOException {
        return new String(Files.readAllBytes(Paths.get(path)), StandardCharsets.UTF_8);
    }

    static FinalizedInvoice build(ChainPosition position) {
        try (InvoiceBuilder builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
             Address address = Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                 null, "5678", "Olaya");
             PaymentMeans cash = PaymentMeans.create("10")) { // 10 = cash
            builder.setId("INV-1001");
            builder.setUuid(UUID.randomUUID().toString());
            builder.setIssueDatetime(OffsetDateTime.now());
            builder.setCurrency("SAR");
            builder.setChainPosition(position);
            builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
            builder.addPaymentMeans(cash);
            builder.addLineItem("Notebook", new BigDecimal("2"), "PCE", new BigDecimal("50"),
                new BigDecimal("15"), VatCategory.Standard);
            return builder.build();
        }
    }

    public static void main(String[] args) throws Exception {
        // The device's first invoice. For the next one, use ChainPosition.after(counter, hash).
        try (ChainPosition position = ChainPosition.first();
             FinalizedInvoice invoice = build(position);
             InvoiceTotals totals = invoice.totals();
             // Sign with the certificate and key of your device.
             InvoiceSigner signer = InvoiceSigner.fromPem(read("certificate.pem"), read("private-key.pem"));
             SignedInvoice signed = signer.sign(invoice);
             // The strict check throws IssuanceValidationException on failure. Warnings allow issuance.
             LocallyValidatedInvoice validated = signed.validateForIssuance(position)) {
            System.out.println(totals.getTaxAmount() + " " + totals.getPayableAmount()); // 15 115
            for (ZatcaFindingData warning : validated.getWarnings()) {
                System.out.println(warning.getCode() + " " + warning.getMessage());
            }
            Files.write(Paths.get("signed.xml"), signed.getXml().getBytes(StandardCharsets.UTF_8));
            System.out.println(signed.getQrCode());
        }
    }
}
```

### Kotlin

```kotlin
import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.time.OffsetDateTime
import java.util.UUID

fun build(position: ChainPosition): FinalizedInvoice =
    InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
        builder.setId("INV-1001")
        builder.setUuid(UUID.randomUUID().toString())
        builder.setIssueDatetime(OffsetDateTime.now())
        builder.setCurrency("SAR")
        builder.setChainPosition(position)
        Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222",
            additionalNumber = "5678", district = "Olaya").use { address ->
            builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN")
        }
        PaymentMeans.create("10").use { builder.addPaymentMeans(it) } // 10 = cash
        builder.addLineItem("Notebook", BigDecimal("2"), "PCE", BigDecimal("50"), BigDecimal("15"),
            VatCategory.Standard)
        builder.build()
    }

// The device's first invoice. For the next one, use ChainPosition.after(counter, hash).
fun main() = ChainPosition.first().use { position ->
    build(position).use { invoice ->
        invoice.totals().use { println("${it.taxAmount} ${it.payableAmount}") } // 15 115

        // Sign with the certificate and key of your device.
        InvoiceSigner.fromPem(File("certificate.pem").readText(), File("private-key.pem").readText()).use { signer ->
            signer.sign(invoice).use { signed ->
                // The strict check throws IssuanceValidationException on failure. Warnings allow issuance.
                signed.validateForIssuance(position).use { validated ->
                    for (warning in validated.warnings) println("${warning.code} ${warning.message}")
                }
                File("signed.xml").writeText(signed.xml)
                println(signed.qrCode)
            }
        }
    }
}
```

## Submit to ZATCA

This reports a simplified invoice. For a standard invoice, call `clearStandardInvoice`, and give the
buyer the XML that ZATCA returns.

In Java, `read` is the function from the quick start:

```java
Environment environment = Environment.NonProduction; // the sandbox; or Simulation, Production
String token = System.getenv("ZATCA_TOKEN");
String secret = System.getenv("ZATCA_SECRET");

try (Config config = Config.create(environment);
     ZatcaClient client = ZatcaClient.create(config);
     ProductionCsid credentials = ProductionCsid.create(environment, null, token, secret);
     SignedInvoice invoice = SignedInvoice.fromXml(read("signed.xml"));
     ValidationResponse response = client.reportSimplifiedInvoice(invoice, credentials, "en")) {
    response.ensureAccepted(); // HTTP success alone is not acceptance.
}
```

In Kotlin:

```kotlin
val environment = Environment.NonProduction // the sandbox; or Simulation, Production
val token = System.getenv("ZATCA_TOKEN")
val secret = System.getenv("ZATCA_SECRET")

Config.create(environment).use { config ->
    ZatcaClient.create(config).use { client ->
        ProductionCsid.create(environment, null, token, secret).use { credentials ->
            SignedInvoice.fromXml(File("signed.xml").readText()).use { invoice ->
                client.reportSimplifiedInvoice(invoice, credentials, "en").use { response ->
                    response.ensureAccepted() // HTTP success alone is not acceptance.
                }
            }
        }
    }
}
```

These calls block the thread. In Kotlin, each has a `suspend` version that ends in `Async`, such as
`reportSimplifiedInvoiceAsync`. In Java, run them on your own executor. On Android, never call them on
the main thread.

## Onboard a device

Create the private key and the certificate request (CSR) once per device. Start from the sample
[`csr.properties`](https://github.com/mqqz/fatoority/blob/main/docs/assets/examples/csr.properties).

In Java:

```java
try (CsrProperties properties = CsrProperties.fromStr(read("csr.properties"));
     SigningKey key = SigningKey.generate();
     Csr csr = properties.build(key, Environment.NonProduction)) {
    Files.write(Paths.get("csr.pem"), csr.toPem().getBytes(StandardCharsets.UTF_8));
    Files.write(Paths.get("key.pem"), key.toPem().getBytes(StandardCharsets.UTF_8)); // Keep this file secret.
}
```

In Kotlin:

```kotlin
CsrProperties.fromStr(File("csr.properties").readText()).use { properties ->
    SigningKey.generate().use { key ->
        properties.build(key, Environment.NonProduction).use { csr ->
            File("csr.pem").writeText(csr.toPem())
            File("key.pem").writeText(key.toPem()) // Keep this file secret.
        }
    }
}
```

Then send ZATCA the CSR and an OTP, the one-time password that you get in the Fatoora portal, with
`requestComplianceCsid`. Send your sample invoices with `checkInvoiceCompliance`, and get the final
credentials with `requestProductionCsid`. The API guide has the code for [Java](https://docs.fatoority.com/java/guides/api/)
and [Kotlin](https://docs.fatoority.com/kotlin/guides/api/).

## Guides

| Goal | Kotlin | Java |
| --- | --- | --- |
| Use it in a web application | [Spring Boot](https://docs.fatoority.com/kotlin/guides/spring-boot/) | [Spring Boot](https://docs.fatoority.com/java/guides/spring-boot/) |
| Use it in an Android app | [Android](https://docs.fatoority.com/kotlin/guides/android/) | [Android](https://docs.fatoority.com/java/guides/android/) |
| Follow one invoice from start to sandbox | [Sandbox walkthrough](https://docs.fatoority.com/kotlin/guides/sandbox-walkthrough/) | [Sandbox walkthrough](https://docs.fatoority.com/java/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts and mixed VAT | [Invoice creation](https://docs.fatoority.com/kotlin/guides/invoice-creation/), [recipes](https://docs.fatoority.com/kotlin/guides/invoice-recipes/) | [Invoice creation](https://docs.fatoority.com/java/guides/invoice-creation/), [recipes](https://docs.fatoority.com/java/guides/invoice-recipes/) |
| Sign with a PEM key, or with an HSM or cloud KMS | [Signing](https://docs.fatoority.com/kotlin/guides/invoice-signing/), [external signing](https://docs.fatoority.com/kotlin/guides/external-signing/) | [Signing](https://docs.fatoority.com/java/guides/invoice-signing/), [external signing](https://docs.fatoority.com/java/guides/external-signing/) |
| Check invoices before you send them | [Validation](https://docs.fatoority.com/kotlin/guides/validation/), [what it proves](https://docs.fatoority.com/kotlin/concepts/validation/) | [Validation](https://docs.fatoority.com/java/guides/validation/), [what it proves](https://docs.fatoority.com/java/concepts/validation/) |
| Create a CSR, get credentials, report and clear | [CSR](https://docs.fatoority.com/kotlin/guides/csr/), [API requests](https://docs.fatoority.com/kotlin/guides/api/) | [CSR](https://docs.fatoority.com/java/guides/csr/), [API requests](https://docs.fatoority.com/java/guides/api/) |
| Move to production and renew credentials | [Go live](https://docs.fatoority.com/kotlin/guides/go-live/) | [Go live](https://docs.fatoority.com/java/guides/go-live/) |
| Fix common errors | [Troubleshooting](https://docs.fatoority.com/kotlin/guides/troubleshooting/) | [Troubleshooting](https://docs.fatoority.com/java/guides/troubleshooting/) |
| Look something up | [Reference](https://docs.fatoority.com/kotlin/reference/package/) | [Reference](https://docs.fatoority.com/java/reference/package/) |

## Good to know

| Topic | What to know |
| --- | --- |
| Amounts | `BigDecimal`. Trailing zeros are dropped, so compare amounts with `compareTo`. Invoice counters are `BigInteger`. |
| Members | Simple values are properties in Kotlin (`invoice.xml`) and getters in Java (`invoice.getXml()`). Anything that returns another object is a function in both, such as `invoice.totals()`. |
| Missing values | `null`, and an empty string is not missing. In Java, the methods that can return `null` are marked `@Nullable`, which your IDE shows. |
| Objects | They hold memory outside the JVM, so close them all, also the ones that a method returns: `use` in Kotlin, try-with-resources in Java. The items of a list are plain objects and need nothing. Building uses up the builder, and signing uses up the invoice, even when they fail. |
| Threads | You can share an object between threads. Calls on the same object wait for each other. |
| Errors | Each kind has a subclass of `FatooraException`, such as `InvalidInputException` or `NetworkException`, with `code`, `kind`, `message` and `detailsJson`. |
| Timeout | A request can take 60 seconds. Another limit: `ZatcaClient.create(config, timeout = 30.seconds)` in Kotlin, `ZatcaClient.withTimeout(config, Duration.ofSeconds(30))` in Java. |
| Renewal | `renewCsid` returns a `RenewalOutcome`. `Renewed` has the new production credentials. `ComplianceRequired` has temporary ones: send your sample invoices again with them, then call `requestProductionCsid`. Keep the current credentials until you have the new ones. |
| Android | Requests trust the certificates inside the library, not the ones of the user or your network security configuration. Use prepared requests with your own HTTP client if you need those. |
| No clear result | A timeout or server error can leave submission status unknown. The client does not retry automatically. Retry the same operation with the exact signed XML, without rebuilding or signing again. |
| Local checks | The ZATCA validation profile skips signature and QR stages for standard invoices. Local checks cannot establish certificate trust or predict acceptance. |

In the project's [benchmarks](https://docs.fatoority.com/benchmarks/) of version 0.9, a warm validation took 1.2 to 1.3 ms
and was 88 to 95 times faster than ZATCA's Java SDK. Signing was 3 to 4 times faster. The numbers are
for two invoices on one Linux computer.

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): UBL schema and ZATCA business rule checks
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Upgrading

Version 0.9 has breaking changes. Read the guide for [Java](https://docs.fatoority.com/java/upgrading/0.9/) or
[Kotlin](https://docs.fatoority.com/kotlin/upgrading/0.9/) first. Older guides for Java: [0.8](https://docs.fatoority.com/java/upgrading/0.8/),
[0.7](https://docs.fatoority.com/java/upgrading/0.7/), [0.6](https://docs.fatoority.com/java/upgrading/0.6/). For Kotlin: [0.8](https://docs.fatoority.com/kotlin/upgrading/0.8/),
[0.7](https://docs.fatoority.com/kotlin/upgrading/0.7/), [0.6](https://docs.fatoority.com/kotlin/upgrading/0.6/).

## License

The original code is available under `MIT OR Apache-2.0`. The native library also contains validation rules and
messages from ZATCA's SDK, which keep their own terms, including LGPL v3. Their full text is in the package under `licenses/zatca`.
Read [THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md) before you distribute
it: the terms on source code and relinking can apply to you. No ZATCA SDK JAR is included.

To build from source, see
[DEVELOPMENT.md](https://github.com/mqqz/fatoority/blob/main/bindings/kotlin/DEVELOPMENT.md).
