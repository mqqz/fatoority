import com.fatoora.*;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.OffsetDateTime;

public class Main {
    public static void main(String[] args) throws Exception {
        try (InvoiceBuilder builder = InvoiceBuilder.create(
                 InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
             Address address = Address.create(
                 "SA", "Riyadh", "King Fahd Road", "1234", "12222",
                 null, "5678", "Olaya");
             PaymentMeans cash = PaymentMeans.create("10"); // 10 = cash
             // The device's first invoice. For the next one, use
             // ChainPosition.after(counter, hash).
             ChainPosition position = ChainPosition.first()) {
            builder.setId("INV-1001");
            builder.setUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d");
            builder.setIssueDatetime(
                OffsetDateTime.parse("2026-10-26T12:00:00+03:00"));
            builder.setCurrency("SAR");
            builder.setChainPosition(position);
            builder.setSeller("Example Store", address, "399999999900003",
                "7003339333", "CRN");
            builder.addPaymentMeans(cash);
            builder.addLineItem("Notebook", new BigDecimal("2"), "PCE",
                new BigDecimal("50"), new BigDecimal("15"),
                VatCategory.Standard);

            try (FinalizedInvoice invoice = builder.build();
                 InvoiceTotals totals = invoice.totals()) {
                Files.write(Paths.get("invoice.xml"),
                    invoice.getXml().getBytes(StandardCharsets.UTF_8));
                System.out.println("VAT: " + totals.getTaxAmount() + " SAR");
                System.out.println(
                    "Payable: " + totals.getPayableAmount() + " SAR");
                System.out.println("Saved invoice.xml");
            }
        }
    }
}
