// A Spring Boot service that issues signed ZATCA simplified invoices.
package com.example.zatca

import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.math.BigInteger
import java.time.Instant
import java.time.temporal.ChronoUnit
import java.util.UUID
import org.springframework.boot.autoconfigure.SpringBootApplication
import org.springframework.boot.runApplication
import org.springframework.context.annotation.Bean
import org.springframework.http.ResponseEntity
import org.springframework.stereotype.Service
import org.springframework.web.bind.annotation.*

@SpringBootApplication
class ZatcaApplication {
    // Load the certificate and key once, not per request. Spring closes the signer.
    @Bean
    fun invoiceSigner(): InvoiceSigner =
        InvoiceSigner.fromPem(File("certificate.pem").readText(), File("private-key.pem").readText())
}

fun main(args: Array<String>) {
    runApplication<ZatcaApplication>(*args)
}

data class SaleLine(val description: String, val quantity: BigDecimal, val unitPrice: BigDecimal)
data class Sale(val invoiceId: String, val lines: List<SaleLine>)
data class IssuedInvoice(val invoiceHash: String, val qrCode: String, val payable: BigDecimal, val xml: String)

@RestController
class InvoiceController(private val issuer: InvoiceIssuer) {
    @PostMapping("/invoices")
    fun issue(@RequestBody sale: Sale): IssuedInvoice = issuer.issue(sale)

    @ExceptionHandler(FatooraException::class)
    fun refused(error: FatooraException): ResponseEntity<Map<String, Any?>> =
        ResponseEntity.unprocessableEntity().body(mapOf("code" to error.code, "message" to error.message))
}

@Service
class InvoiceIssuer(private val signer: InvoiceSigner) {
    // The counter and previous hash form a chain per device. Keep them in your
    // database and update them in the same transaction that stores the invoice.
    private var counter = BigInteger.ZERO
    private var previousHash =
        "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ=="

    @Synchronized
    fun issue(sale: Sale): IssuedInvoice = build(sale).use { invoice ->
        val payable = invoice.totals().use { it.payableAmount }
        signer.sign(invoice).use { signed ->
            Xml.validateZatca(signed.xml, """{"previous_invoice_hash":"$previousHash"}""").use { report ->
                check(report.isValid) { "Local ZATCA validation failed: ${report.toJson()}" }
            }
            counter++
            previousHash = signed.invoiceHash
            IssuedInvoice(signed.invoiceHash, signed.qrCode, payable, signed.xml)
        }
    }

    private fun build(sale: Sale): FinalizedInvoice =
        InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
            builder.setId(sale.invoiceId)
            builder.setUuid(UUID.randomUUID().toString())
            builder.setIssueDatetime(Instant.now().truncatedTo(ChronoUnit.SECONDS).toString())
            builder.setCurrency("SAR")
            builder.setInvoiceCounter(counter + BigInteger.ONE)
            builder.setPreviousInvoiceHash(previousHash)
            builder.setVatCategory(VatCategory.Standard)
            Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                additionalNumber = "5678", district = "Olaya").use { address ->
                builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN")
            }
            PaymentMeans.create("10").use { builder.addPaymentMeans(it) }
            for (line in sale.lines) {
                builder.addLineItem(line.description, line.quantity, "PCE", line.unitPrice,
                    BigDecimal("15"), VatCategory.Standard)
            }
            builder.build()
        }
}
