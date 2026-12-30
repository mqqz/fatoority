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
