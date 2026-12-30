# Spring Boot

Source: https://docs.fatoority.com/kotlin/guides/spring-boot/

Issue a signed invoice from a web request. Spring holds one signer, so the
certificate and key load once.

## Create the project

You need JDK 17 or later.

```sh
mkdir -p zatca-web/src/main/kotlin && cd zatca-web
curl -O https://docs.fatoority.com/assets/examples/sdk/kotlin/spring-boot/build.gradle.kts
curl -O https://docs.fatoority.com/assets/examples/sdk/kotlin/spring-boot/settings.gradle.kts
```

To add it to a Spring Boot project you already have:

```kotlin
implementation("com.fatoority:fatoority:0.9.0")
```

Then download a practice certificate and key. They are public, so use them only for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Add the service

Save this as `src/main/kotlin/ZatcaApplication.kt`
([download](https://docs.fatoority.com/assets/examples/sdk/kotlin/spring-boot/ZatcaApplication.kt)):

```kotlin
// A Spring Boot service that issues signed ZATCA simplified invoices.
package com.example.zatca

import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.math.BigInteger
import java.time.OffsetDateTime
import java.util.UUID
import org.springframework.boot.autoconfigure.SpringBootApplication
import org.springframework.boot.runApplication
import org.springframework.context.annotation.Bean
import org.springframework.http.ResponseEntity
import org.springframework.stereotype.Service
import org.springframework.web.bind.annotation.*

@SpringBootApplication
class ZatcaApplication {
    // Load the certificate and key once, not per request.
    // Spring closes the signer.
    @Bean
    fun invoiceSigner(): InvoiceSigner =
        InvoiceSigner.fromPem(
            File("certificate.pem").readText(),
            File("private-key.pem").readText(),
        )
}

fun main(args: Array<String>) {
    runApplication<ZatcaApplication>(*args)
}

data class SaleLine(
    val description: String,
    val quantity: BigDecimal,
    val unitPrice: BigDecimal,
)
data class Sale(val invoiceId: String, val lines: List<SaleLine>)
data class IssuedInvoice(
    val invoiceHash: String,
    val qrCode: String,
    val payable: BigDecimal,
    val xml: String,
)

@RestController
class InvoiceController(private val issuer: InvoiceIssuer) {
    @PostMapping("/invoices")
    fun issue(@RequestBody sale: Sale): IssuedInvoice = issuer.issue(sale)

    @ExceptionHandler(FatooraException::class)
    fun refused(error: FatooraException): ResponseEntity<Map<String, Any?>> =
        ResponseEntity.unprocessableEntity()
            .body(mapOf("code" to error.code, "message" to error.message))
}

@Service
class InvoiceIssuer(private val signer: InvoiceSigner) {
    // The counter and hash of the last invoice of this device. Keep
    // them in your database and update them in the same transaction
    // that stores the invoice.
    private var last: Pair<BigInteger, String>? = null

    @Synchronized
    fun issue(sale: Sale): IssuedInvoice {
        val position = last
            ?.let { (counter, hash) -> ChainPosition.after(counter, hash) }
            ?: ChainPosition.first()
        return position.use {
            build(sale, position).use { invoice -> sign(invoice, position) }
        }
    }

    private fun sign(
        invoice: FinalizedInvoice,
        position: ChainPosition,
    ): IssuedInvoice {
        val payable = invoice.totals().use { it.payableAmount }
        return signer.sign(invoice).use { signed ->
            // An invoice that fails here was not issued, so the next
            // one can take its place.
            signed.validateForIssuance(position).close()
            last = position.invoiceCounter to signed.invoiceHash
            IssuedInvoice(
                signed.invoiceHash, signed.qrCode, payable, signed.xml,
            )
        }
    }

    private fun build(sale: Sale, position: ChainPosition): FinalizedInvoice =
        InvoiceBuilder.create(
            InvoiceTypeKind.Tax, InvoiceSubType.Simplified,
        ).use { builder ->
            builder.setId(sale.invoiceId)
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
            PaymentMeans.create("10").use { builder.addPaymentMeans(it) }
            for (line in sale.lines) {
                builder.addLineItem(
                    line.description, line.quantity, "PCE",
                    line.unitPrice, BigDecimal("15"), VatCategory.Standard,
                )
            }
            builder.build()
        }
}

```

Run it and create an invoice:

```sh
gradle bootRun
```

```sh
curl -X POST localhost:8080/invoices -H 'content-type: application/json' \
  -d '{"invoiceId": "INV-1", "lines": [{"description": "Notebook", "quantity": 2, "unitPrice": 50}]}'
```

The response has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

## Before production

- Keep the counter and the last hash in your database, and lock the device's row
  while you issue an invoice, for example with `@Lock(PESSIMISTIC_WRITE)` in a
  `@Transactional` method. The example keeps them in memory, which works for one server only.
- Load the certificate and key from a secret store, not from the working folder.
- Send invoices to ZATCA from a scheduled job or a queue, so a slow network does not slow
  down the sale.
- Close every object you create. Only the signer lives as long as the application.

## Next

- [Report the invoice](https://docs.fatoority.com/kotlin/guides/api/)
- [Show the QR code](https://docs.fatoority.com/kotlin/guides/qr/)
- [Go live](https://docs.fatoority.com/kotlin/guides/go-live/)
