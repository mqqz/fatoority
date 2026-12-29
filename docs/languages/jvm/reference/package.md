---
title: "{{ language }} Package Reference"
description: How the fatoority package for {{ language }} works. Supported platforms, types, closing objects, timeouts, and prepared requests.
---

# {{ language }} package

The package to import is `com.fatoora`.

## Platforms

| Artifact | Needs | Platforms |
| --- | --- | --- |
| `com.fatoority:fatoority` | Java 8 or later | Linux on x86-64 with glibc 2.28 or later, Windows on x86-64, macOS on Apple silicon |
| `com.fatoority:fatoority-android` | Android 8.0 (API 26) or later | `arm64-v8a`, `x86_64` |

Use one of them, not both. Alpine is not supported. For Android, see
[the Android guide](../guides/android.md).

Windows also needs the
[Microsoft Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)
(v14, x64).

## Values

=== "Kotlin"

    | Value | Type |
    | --- | --- |
    | Amount, quantity or rate | `java.math.BigDecimal` |
    | Invoice counter | `java.math.BigInteger` |
    | Bytes, as input | `ByteArray` |
    | Bytes, as output | `Bytes`. `toByteArray()` gives you a copy. |
    | Optional value | `null` when it is missing. An empty string is not missing. |
    | Invoice flags | `Int`. Combine flags with `or`, such as `InvoiceFlag.Export.bit or InvoiceFlag.Summary.bit`. |

    Trailing zeros are dropped, so `10.50` reads back as `10.5`. Compare amounts with
    `compareTo`, because `==` says that those two are different.

    ```kotlin
    --8<-- "bindings/kotlin/examples/SdkExamples.kt:amounts"
    ```

    Simple values are properties, such as `invoice.xml`. Anything that returns another object is
    a function, such as `invoice.totals()`. [Lists](invoice-model.md#lists) are properties too, such as
    `results.warnings`. Their items are plain objects and have nothing to close.

    A status in a ZATCA response is `null` when it is missing, and `Unknown` when this version
    does not know it. Then the property that ends in `Raw`, such as `reportingStatusRaw`, has
    ZATCA's text.

=== "Java"

    | Value | Type |
    | --- | --- |
    | Amount, quantity or rate | `java.math.BigDecimal` |
    | Invoice counter | `java.math.BigInteger` |
    | Bytes, as input | `byte[]` |
    | Bytes, as output | `Bytes`. `toByteArray()` gives you a copy. |
    | Optional value | `null` when it is missing. An empty string is not missing. |
    | Invoice flags | `int`. Combine flags with `|`, such as `InvoiceFlag.Export.getBit() | InvoiceFlag.Summary.getBit()`. |

    Trailing zeros are dropped, so `10.50` reads back as `10.5`. Compare amounts with
    `compareTo`, because `equals` says that those two are different.

    ```java
    --8<-- "bindings/kotlin/examples/JavaExamples.java:amounts"
    ```

    Simple values have getters, such as `invoice.getXml()`. Anything that returns another object
    is a method without `get`, such as `invoice.totals()`. [Lists](invoice-model.md#lists) have getters too, such
    as `results.getWarnings()`. Their items are plain objects and have nothing to close.

    A status in a ZATCA response is `null` when it is missing, and `Unknown` when this version
    does not know it. Then the getter that ends in `Raw`, such as `getReportingStatusRaw()`, has
    ZATCA's text.

    ### Values that can be null

    The methods have `@Nullable` and `@NotNull` annotations, so your editor can warn you. Check
    these before you use them:

    | Class | Can return `null` |
    | --- | --- |
    | `ValidationResponse` | `getHttpStatus()`, `getReportingStatus()`, `getClearanceStatus()` and their `Raw` versions, `getClearedInvoiceXml()`, `getClearedInvoiceBase64()`, `matchClearedInvoice(...)`, `getQrSellerStatus()`, `getQrBuyerStatus()` |
    | `ValidationResults` | `getStatus()`, `getStatusRaw()` |
    | `ValidationMessageData` | Every getter |
    | `ZatcaFindingData` | `getAssertionSite()`, and those that start with `getLocation` |
    | `ComplianceCsid`, `ProductionCsid` | `getRequestId()` |
    | `Certificate` | `getVatNumber()`, `getInvoiceTypes()` |
    | `InvoiceData` | `buyer()`, `note()`, `originalInvoiceRef()` and the getters of fields that an invoice can leave out |
    | `Party` | `address()`, `vatId()`, `otherId()` |
    | `FatooraException` | `getKind()`, `getHttpStatus()`, `getOutcome()`, `getRetryAfter()` |

    The other data classes return `null` for a field that the invoice does not have.

## Closing objects

Almost every object holds memory outside the JVM. Close them all, also the ones you get from a
method:

=== "Kotlin"

    ```kotlin
    SigningKey.generate().use { key ->
        val privateKeyPem = key.toPem()
    }
    ```

=== "Java"

    ```java
    try (SigningKey key = SigningKey.generate()) {
        String privateKeyPem = key.toPem();
    }
    ```

Closing twice is safe. Using an object after that throws `IllegalStateException`. What you got
from an object stays valid when you close the object itself. Closing a key does not wipe the
copies you made of it, and does not promise to wipe the key itself from memory.

`signer.sign(invoice)`, `signed.intoXml()` and the `build()` of an `InvoiceBuilder` or a
`LineItemBuilder` use up the object, even when they fail. To try again, start with a new one.

You can share an object between threads. Calls on the same object wait for each other, and
`close()` waits for the calls that are running.

## API requests

=== "Kotlin"

    Calls block the thread and time out after 60 seconds. In a coroutine, use the
    [`Async` version](#coroutines) of each call instead. Set another limit like this:

    ```kotlin
    import kotlin.time.Duration.Companion.seconds

    val client = ZatcaClient.create(config, timeout = 30.seconds)
    ```

    ### Coroutines

    Every call to ZATCA has a `suspend` version that ends in `Async` and runs on `Dispatchers.IO`:

    ```kotlin
    client.reportSimplifiedInvoiceAsync(invoice, credentials).use { response ->
        response.ensureAccepted()
    }
    ```

    Keep the invoice and credentials open until it is done. Cancelling the coroutine does not
    stop a request that is already being sent. If you need that, use a prepared request.

    For a proxy, your own test server and more, see [client settings](api-client.md#client-settings).

=== "Java"

    Calls block the thread and time out after 60 seconds. Set another limit like this:

    ```java
    import java.time.Duration;

    ZatcaClient client = ZatcaClient.withTimeout(config, Duration.ofSeconds(30));
    ```

    For a proxy, your own test server and more, see [client settings](api-client.md#client-settings).

    To run a call in the background, use your own executor. Keep the invoice and credentials open
    until it is done. Cancelling the task does not stop a request that is already being sent. If
    you need that, use a prepared request.

    ### The outcome of a renewal

    `renewCsid` returns a `RenewalOutcome`, which is one of two classes:

    | Class | What `getCredentials()` has | What to do |
    | --- | --- | --- |
    | `RenewalOutcome.Renewed` | A `ProductionCsid` | Start to use it. |
    | `RenewalOutcome.ComplianceRequired` | A `ComplianceCsid`, which cannot report or clear invoices | Send sample invoices with it, then exchange it with `requestProductionCsid`. |

    Test which one it is with `instanceof`. The [renewal example](credentials.md#renewal) handles
    both. Keep using your current credentials until you have the new `ProductionCsid`, and close the
    credentials that you get in either case.

### Prepared requests

To send a request with your own HTTP client, use the method that starts with `prepare`, such as
`prepareReportSimplifiedInvoice`. It takes the same arguments and sends nothing.

=== "Kotlin"

    | Member | Value |
    | --- | --- |
    | `method`, `url` | `String` |
    | `headersJson` | A JSON list of name and value pairs. They contain your credentials, so do not log them. |
    | `body()` | `Bytes`. Copy them with `toByteArray()`. |
    | `decodeResponse(response)` | The credentials or the response. It throws for a refused request. |

=== "Java"

    | Method | Returns |
    | --- | --- |
    | `getMethod()`, `getUrl()` | `String` |
    | `getHeadersJson()` | A JSON list of name and value pairs. They contain your credentials, so do not log them. |
    | `body()` | `Bytes`. Copy them with `toByteArray()`. |
    | `decodeResponse(response)` | The credentials or the response. It throws for a refused request. |

Make a `ZatcaHttpResponse` of the response, [with its headers](stored-responses.md#http-failures-and-custom-transport). Pass
every response to `decodeResponse`, failures too, and do not follow redirects. Close the request, its
body and the response.

On Android, the normal calls trust the certificates that come with the library, not the ones a
user installs, and your network security configuration does not change that. Use prepared
requests if you need your own certificates.
