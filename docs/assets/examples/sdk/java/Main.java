// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
import com.fatoora.*;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.UUID;

public class Main {
    // Hash of the previous invoice from this device. A device's first invoice uses
    // this fixed value; afterwards, store each invoice hash and pass it to the next.
    static final String PREVIOUS_HASH =
        "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

    static String read(String path) throws java.io.IOException {
        return new String(Files.readAllBytes(Paths.get(path)), StandardCharsets.UTF_8);
    }

    // 1. Build the invoice. Totals and VAT are calculated for you.
    static FinalizedInvoice buildInvoice() {
        try (InvoiceBuilder builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
             Address address = Address.create(
                 "SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
             PaymentMeans cash = PaymentMeans.create("10")) { // 10 = cash
            builder.setId("INV-1001");
            builder.setUuid(UUID.randomUUID().toString());
            builder.setIssueDatetime(Instant.now().truncatedTo(ChronoUnit.SECONDS).toString());
            builder.setCurrency("SAR");
            builder.setInvoiceCounter(BigInteger.ONE);
            builder.setPreviousInvoiceHash(PREVIOUS_HASH);
            builder.setVatCategory(VatCategory.Standard);
            builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
            builder.addPaymentMeans(cash);
            builder.addLineItem("Notebook", new BigDecimal("2"), "PCE", new BigDecimal("50"),
                new BigDecimal("15"), VatCategory.Standard);
            return builder.build();
        }
    }

    // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR and hash chain.
    static boolean isValid(String signedXml) {
        String options = "{\"previous_invoice_hash\":\"" + PREVIOUS_HASH + "\"}";
        try (ZatcaValidationReport report = Xml.validateZatca(signedXml, options)) {
            for (int s = 0; s < report.getStagesLen().intValue(); s++) {
                try (ZatcaStageReport stage = report.stage(BigInteger.valueOf(s))) {
                    for (int f = 0; f < stage.getFindingsLen().intValue(); f++) {
                        try (ZatcaFinding finding = stage.finding(BigInteger.valueOf(f))) {
                            System.out.println(finding.getSeverity() + ": " + finding.getCode()
                                + " " + finding.getMessage());
                        }
                    }
                }
            }
            return report.isValid();
        }
    }

    public static void main(String[] args) throws Exception {
        try (FinalizedInvoice invoice = buildInvoice();
             InvoiceTotals totals = invoice.totals();
             InvoiceSigner signer = InvoiceSigner.fromPem(read("certificate.pem"), read("private-key.pem"))) {
            System.out.println("Net: " + totals.getLineExtension() + " SAR, VAT: " + totals.getTaxAmount()
                + " SAR, payable: " + totals.getPayableAmount() + " SAR");

            // 2. Sign it. This adds the cryptographic stamp, the invoice hash and the QR code.
            try (SignedInvoice signed = signer.sign(invoice)) {
                System.out.println("Invoice hash: " + signed.getInvoiceHash());
                System.out.println("QR payload: " + signed.getQrCode().substring(0, 32) + "...");
                if (!isValid(signed.getXml())) {
                    System.err.println("Local ZATCA validation failed; nothing was saved");
                    System.exit(1);
                }
                System.out.println("Local ZATCA validation: passed");
                Files.write(Paths.get("signed.xml"), signed.getXml().getBytes(StandardCharsets.UTF_8));
                System.out.println("Saved signed.xml");
            }
        } catch (FatooraException error) {
            System.err.println(error.getClass().getSimpleName() + " (code " + error.getCode() + "): "
                + error.getMessage());
            System.exit(1);
        }
    }
}
