// Pricing, VAT, credit note and prepayment recipes. Each section adds to creation.kt.
import com.fatoora.*
import java.math.BigDecimal
import java.math.BigInteger
import java.time.OffsetDateTime

fun pricePerPack(builder: InvoiceBuilder) {
    // --8<-- [start:price-per-pack]
    LineItemBuilder.create().use { line ->
        line.setItemName("Notebook")
        line.setInvoicedQuantity(BigDecimal("25"))
        line.setInvoicedQuantityUnitCode("PCE")
        line.setItemNetPrice(BigDecimal("100")) // SAR 100 for ...
        line.setItemPriceBaseQuantity(BigDecimal("10")) // ... every 10 units
        line.setVatCategory(VatCategory.Standard)
        line.setVatRate(BigDecimal("15"))
        Adjustment.amount(BigDecimal("10")).use { amount ->
            amount.withReason("Volume discount").use { line.addAllowance(it) }
        }
        line.build().use { item -> builder.addItem(item) }
    }
    // --8<-- [end:price-per-pack]
}

fun documentDiscount(builder: InvoiceBuilder) {
    addNotebooks(builder)
    // --8<-- [start:document-discount]
    Adjustment.amount(BigDecimal("10")).use { amount ->
        amount.withReason("Loyalty discount").use { discount ->
            TaxExemption.create().use { none -> // The discount is standard-rated.
                builder.addAllowance(discount, VatCategory.Standard, BigDecimal("15"), none)
            }
        }
    }
    // --8<-- [end:document-discount]
}

fun mixedVat(builder: InvoiceBuilder) {
    builder.addLineItem("Notebook", BigDecimal("2"), "PCE", BigDecimal("50"), BigDecimal("15"),
        VatCategory.Standard)
    // --8<-- [start:mixed-vat]
    builder.addLineItem("Medicine", BigDecimal("1"), "PCE", BigDecimal("50"), BigDecimal("0"),
        VatCategory.Zero)
    TaxExemption.create("VATEX-SA-35", "Medicines and medical equipment").use { exemption ->
        builder.addTaxExemption(VatCategory.Zero, BigDecimal("0"), exemption)
    }
    // --8<-- [end:mixed-vat]
}

fun newCreditNote(): InvoiceBuilder {
    // --8<-- [start:credit-note]
    val builder = OriginalInvoiceRef.create("INV-1001").use { original ->
        InvoiceBuilder.newWithReference(InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified,
            original, "Return of goods")
    }
    // --8<-- [end:credit-note]
    return builder
}

fun prepayment(builder: InvoiceBuilder) {
    addNotebooks(builder)
    // --8<-- [start:prepayment]
    LineItemBuilder.create().use { line ->
        line.setItemName("Advance payment")
        line.setInvoicedQuantity(BigDecimal("0"))
        line.setInvoicedQuantityUnitCode("PCE")
        line.setItemNetPrice(BigDecimal("0"))
        line.setVatCategory(VatCategory.Standard)
        line.setVatRate(BigDecimal("15"))
        OriginalInvoiceRef.create("PRE-1001", "b2a43c49-3aab-4e3b-9d67-0da45a5e33cc",
            "2026-10-25", "09:00:00Z", "386").use { line.addDocumentReference(it) }
        TaxExemption.create().use { none ->
            VatBreakdown.create(VatCategory.Standard, BigDecimal("15"), BigDecimal("20"),
                BigDecimal("3"), none).use { line.addTaxSubtotal(it) }
        }
        line.build().use { advance -> builder.addItem(advance) }
    }
    builder.setPrepaidAmount(BigDecimal("23"))
    // --8<-- [end:prepayment]
}

fun addNotebooks(builder: InvoiceBuilder) =
    builder.addLineItem("Notebook", BigDecimal("2"), "PCE", BigDecimal("50"), BigDecimal("15"),
        VatCategory.Standard)

fun newInvoice() = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified)

fun setHeader(builder: InvoiceBuilder) {
    builder.setId("INV-1002")
    builder.setUuid("0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11")
    builder.setIssueDatetime(OffsetDateTime.parse("2026-10-26T12:30:00+03:00"))
    builder.setCurrency("SAR")
    builder.setInvoiceCounter(BigInteger.TWO)
    builder.setPreviousInvoiceHash("NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==")
    builder.setVatCategory(VatCategory.Standard)
    Address.create("SA", "Riyadh", "King Fahd Road", "1234", "12222",
        additionalNumber = "5678", district = "Olaya").use {
        builder.setSeller("Example Store", it, "399999999900003")
    }
    PaymentMeans.create("10").use { builder.addPaymentMeans(it) }
}

fun check(name: String, vat: String, payable: String, builder: InvoiceBuilder, recipe: (InvoiceBuilder) -> Unit) =
    builder.use {
        setHeader(it)
        recipe(it)
        it.build().use { invoice ->
            invoice.totals().use { totals ->
                check(totals.taxAmount.compareTo(BigDecimal(vat)) == 0)
                check(totals.payableAmount.compareTo(BigDecimal(payable)) == 0)
                println("$name: VAT ${totals.taxAmount}, payable ${totals.payableAmount}")
            }
        }
    }

fun main() {
    check("price-per-pack", "36", "276", newInvoice(), ::pricePerPack)
    check("document-discount", "13.50", "103.50", newInvoice(), ::documentDiscount)
    check("mixed-vat", "15", "165", newInvoice(), ::mixedVat)
    check("credit-note", "15", "115", newCreditNote(), ::addNotebooks)
    check("prepayment", "15", "92", newInvoice(), ::prepayment)
}
