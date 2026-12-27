import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.math.BigInteger
import java.time.OffsetDateTime

fun main() {
    InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
        builder.setId("INV-1001")
        builder.setUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d")
        builder.setIssueDatetime(OffsetDateTime.parse("2026-10-26T12:00:00+03:00"))
        builder.setCurrency("SAR")
        // Demonstration predecessor; use your own invoice history in production.
        builder.setPreviousInvoiceHash("NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==")
        builder.setInvoiceCounter(BigInteger.ONE)
        builder.setVatCategory(VatCategory.Standard)
        Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222",
            additionalNumber = "5678", district = "Olaya").use { address ->
            builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN")
        }
        PaymentMeans.create("10").use { builder.addPaymentMeans(it) } // 10 = cash
        builder.addLineItem("Notebook", BigDecimal("2"), "PCE", BigDecimal("50"), BigDecimal("15"),
            VatCategory.Standard)

        builder.build().use { invoice ->
            File("invoice.xml").writeText(invoice.xml)
            invoice.totals().use { totals ->
                println("VAT: ${totals.taxAmount} SAR")
                println("Payable: ${totals.payableAmount} SAR")
            }
            println("Saved invoice.xml")
        }
    }
}
