// Issues signed ZATCA simplified invoices on an Android device or the JVM.
import com.fatoora.*
import java.math.BigDecimal
import java.math.BigInteger
import java.time.Instant
import java.time.temporal.ChronoUnit
import java.util.UUID

data class SaleLine(val description: String, val quantity: BigDecimal, val unitPrice: BigDecimal)

/** Plain values, safe to keep after the native objects are closed. */
data class IssuedInvoice(
    val uuid: String,
    val invoiceHash: String,
    val qrCode: String,          // Base64 text to render as the receipt's QR code.
    val payable: BigDecimal,
    val xml: String,             // Report this to ZATCA within 24 hours.
)

class InvoiceIssuer(certificatePem: String, privateKeyPem: String) : AutoCloseable {
    // Load the certificate and key once per device, not per sale.
    private val signer = InvoiceSigner.fromPem(certificatePem, privateKeyPem)

    /**
     * [counter] and [previousHash] form a chain per device: persist the returned
     * invoiceHash and the counter (for example in Room) before the next sale.
     * Blocking; call it off the main thread.
     */
    fun issue(invoiceId: String, lines: List<SaleLine>, counter: Long, previousHash: String): IssuedInvoice {
        val uuid = UUID.randomUUID().toString()
        val invoice = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
            builder.setId(invoiceId)
            builder.setUuid(uuid)
            builder.setIssueDatetime(Instant.now().truncatedTo(ChronoUnit.SECONDS).toString())
            builder.setCurrency("SAR")
            builder.setInvoiceCounter(BigInteger.valueOf(counter))
            builder.setPreviousInvoiceHash(previousHash)
            builder.setVatCategory(VatCategory.Standard)
            Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222",
                additionalNumber = "5678", district = "Olaya").use { address ->
                builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN")
            }
            PaymentMeans.create("10").use { builder.addPaymentMeans(it) } // 10 = cash
            for (line in lines) {
                builder.addLineItem(line.description, line.quantity, "PCE", line.unitPrice,
                    BigDecimal("15"), VatCategory.Standard)
            }
            builder.build()
        }
        return invoice.use {
            signer.sign(invoice).use { signed ->
                val xml = signed.xml
                Xml.validateZatca(xml, """{"previous_invoice_hash":"$previousHash"}""").use { report ->
                    check(report.isValid) { "Local ZATCA validation failed: ${report.toJson()}" }
                }
                val payable = signed.totals().use { it.payableAmount }
                IssuedInvoice(uuid, signed.invoiceHash, signed.qrCode, payable, xml)
            }
        }
    }

    override fun close() = signer.close()
}
