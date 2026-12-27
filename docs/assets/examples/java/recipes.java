// Pricing, VAT, credit note and prepayment recipes. Each section adds to creation.java.
import com.fatoora.*;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.time.OffsetDateTime;

public class Main {
    static void pricePerPack(InvoiceBuilder builder) {
        // --8<-- [start:price-per-pack]
        try (LineItemBuilder line = LineItemBuilder.create();
             Adjustment amount = Adjustment.amount(new BigDecimal("10"));
             Adjustment discount = amount.withReason("Volume discount", null)) {
            line.setItemName("Notebook");
            line.setInvoicedQuantity(new BigDecimal("25"));
            line.setInvoicedQuantityUnitCode("PCE");
            line.setItemNetPrice(new BigDecimal("100")); // SAR 100 for ...
            line.setItemPriceBaseQuantity(new BigDecimal("10")); // ... every 10 units
            line.setVatCategory(VatCategory.Standard);
            line.setVatRate(new BigDecimal("15"));
            line.addAllowance(discount);
            try (InvoiceLineItem item = line.build()) {
                builder.addItem(item);
            }
        }
        // --8<-- [end:price-per-pack]
    }

    static void documentDiscount(InvoiceBuilder builder) {
        addNotebooks(builder);
        // --8<-- [start:document-discount]
        try (Adjustment amount = Adjustment.amount(new BigDecimal("10"));
             Adjustment discount = amount.withReason("Loyalty discount", null);
             TaxExemption none = TaxExemption.create()) { // The discount is standard-rated.
            builder.addAllowance(discount, VatCategory.Standard, new BigDecimal("15"), none);
        }
        // --8<-- [end:document-discount]
    }

    static void mixedVat(InvoiceBuilder builder) {
        builder.addLineItem("Notebook", new BigDecimal("2"), "PCE", new BigDecimal("50"),
            new BigDecimal("15"), VatCategory.Standard);
        // --8<-- [start:mixed-vat]
        builder.addLineItem("Medicine", new BigDecimal("1"), "PCE", new BigDecimal("50"),
            new BigDecimal("0"), VatCategory.Zero);
        try (TaxExemption exemption =
                 TaxExemption.create("VATEX-SA-35", "Medicines and medical equipment")) {
            builder.addTaxExemption(VatCategory.Zero, new BigDecimal("0"), exemption);
        }
        // --8<-- [end:mixed-vat]
    }

    static void creditNote() {
        // --8<-- [start:credit-note]
        try (OriginalInvoiceRef original = OriginalInvoiceRef.create("INV-1001");
             InvoiceBuilder builder = InvoiceBuilder.newWithReference(
                 InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified,
                 original, "Return of goods")) {
            // Set the header, seller and lines as before, then build.
            // --8<-- [end:credit-note]
            setHeader(builder);
            addNotebooks(builder);
            check("credit-note", builder, "15", "115");
        }
    }

    static void prepayment(InvoiceBuilder builder) {
        addNotebooks(builder);
        // --8<-- [start:prepayment]
        try (LineItemBuilder line = LineItemBuilder.create();
             OriginalInvoiceRef original = OriginalInvoiceRef.create("PRE-1001",
                 "b2a43c49-3aab-4e3b-9d67-0da45a5e33cc", "2026-10-25", "09:00:00Z", "386");
             TaxExemption none = TaxExemption.create();
             VatBreakdown paid = VatBreakdown.create(VatCategory.Standard, new BigDecimal("15"),
                 new BigDecimal("20"), new BigDecimal("3"), none)) {
            line.setItemName("Advance payment");
            line.setInvoicedQuantity(new BigDecimal("0"));
            line.setInvoicedQuantityUnitCode("PCE");
            line.setItemNetPrice(new BigDecimal("0"));
            line.setVatCategory(VatCategory.Standard);
            line.setVatRate(new BigDecimal("15"));
            line.addDocumentReference(original);
            line.addTaxSubtotal(paid);
            try (InvoiceLineItem advance = line.build()) {
                builder.addItem(advance);
            }
        }
        builder.setPrepaidAmount(new BigDecimal("23"));
        // --8<-- [end:prepayment]
    }

    static void addNotebooks(InvoiceBuilder builder) {
        builder.addLineItem("Notebook", new BigDecimal("2"), "PCE", new BigDecimal("50"),
            new BigDecimal("15"), VatCategory.Standard);
    }

    static void setHeader(InvoiceBuilder builder) {
        builder.setId("INV-1002");
        builder.setUuid("0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11");
        builder.setIssueDatetime(OffsetDateTime.parse("2026-10-26T12:30:00+03:00"));
        builder.setCurrency("SAR");
        builder.setInvoiceCounter(BigInteger.valueOf(2));
        builder.setPreviousInvoiceHash("NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==");
        builder.setVatCategory(VatCategory.Standard);
        try (Address address = Address.create(
                 "SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
             PaymentMeans cash = PaymentMeans.create("10")) {
            builder.setSeller("Example Store", address, "399999999900003");
            builder.addPaymentMeans(cash);
        }
    }

    interface Recipe { void apply(InvoiceBuilder builder); }

    static void run(String name, Recipe recipe, String vat, String payable) {
        try (InvoiceBuilder builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified)) {
            setHeader(builder);
            recipe.apply(builder);
            check(name, builder, vat, payable);
        }
    }

    static void check(String name, InvoiceBuilder builder, String vat, String payable) {
        try (FinalizedInvoice invoice = builder.build(); InvoiceTotals totals = invoice.totals()) {
            if (totals.getTaxAmount().compareTo(new BigDecimal(vat)) != 0
                || totals.getPayableAmount().compareTo(new BigDecimal(payable)) != 0) {
                throw new IllegalStateException(name + ": unexpected totals");
            }
            System.out.println(name + ": VAT " + totals.getTaxAmount() + ", payable " + totals.getPayableAmount());
        }
    }

    public static void main(String[] args) {
        run("price-per-pack", Main::pricePerPack, "36", "276");
        run("document-discount", Main::documentDiscount, "13.50", "103.50");
        run("mixed-vat", Main::mixedVat, "15", "165");
        creditNote();
        run("prepayment", Main::prepayment, "15", "92");
    }
}
