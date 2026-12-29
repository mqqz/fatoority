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
