// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.math.BigInteger
import java.time.Instant
import java.time.temporal.ChronoUnit
import java.util.UUID
import kotlin.system.exitProcess

// Hash of the previous invoice from this device. A device's first invoice uses
// this fixed value; afterwards, store each invoice hash and pass it to the next.
const val PREVIOUS_HASH =
    "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ=="

// 1. Build the invoice. Totals and VAT are calculated for you.
fun buildInvoice(): FinalizedInvoice =
    InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
        builder.setId("INV-1001")
        builder.setUuid(UUID.randomUUID().toString())
        builder.setIssueDatetime(Instant.now().truncatedTo(ChronoUnit.SECONDS).toString())
        builder.setCurrency("SAR")
        builder.setInvoiceCounter(BigInteger.ONE)
        builder.setPreviousInvoiceHash(PREVIOUS_HASH)
        builder.setVatCategory(VatCategory.Standard)
        Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222",
            additionalNumber = "5678", district = "Olaya").use { address ->
            builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN")
        }
        PaymentMeans.create("10").use { builder.addPaymentMeans(it) } // 10 = cash
        builder.addLineItem("Notebook", BigDecimal("2"), "PCE", BigDecimal("50"), BigDecimal("15"),
            VatCategory.Standard)
        builder.build()
    }

// 3. Validate locally: UBL schema, ZATCA business rules, signature, QR and hash chain.
fun isValid(signedXml: String): Boolean =
    Xml.validateZatca(signedXml, """{"previous_invoice_hash":"$PREVIOUS_HASH"}""").use { report ->
        var stageIndex = BigInteger.ZERO
        while (stageIndex < report.stagesLen) {
            report.stage(stageIndex).use { stage ->
                var index = BigInteger.ZERO
                while (index < stage.findingsLen) {
                    stage.finding(index).use { println("${it.severity}: ${it.code} ${it.message}") }
                    index++
                }
            }
            stageIndex++
        }
        report.isValid
    }

fun main() {
    try {
        buildInvoice().use { invoice ->
            invoice.totals().use {
                println("Net: ${it.lineExtension} SAR, VAT: ${it.taxAmount} SAR, payable: ${it.payableAmount} SAR")
            }
            // 2. Sign it. This adds the cryptographic stamp, the invoice hash and the QR code.
            InvoiceSigner.fromPem(File("certificate.pem").readText(), File("private-key.pem").readText()).use { signer ->
                signer.sign(invoice).use { signed ->
                    println("Invoice hash: ${signed.invoiceHash}")
                    println("QR payload: ${signed.qrCode.take(32)}...")
                    if (!isValid(signed.xml)) {
                        System.err.println("Local ZATCA validation failed; nothing was saved")
                        exitProcess(1)
                    }
                    println("Local ZATCA validation: passed")
                    File("signed.xml").writeText(signed.xml)
                    println("Saved signed.xml")
                }
            }
        }
    } catch (error: FatooraException) {
        System.err.println("${error.javaClass.simpleName} (code ${error.code}): ${error.message}")
        exitProcess(1)
    }
}
