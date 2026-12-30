// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
import com.fatoora.*;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.OffsetDateTime;
import java.util.UUID;

public class Main {
    static String read(String path) throws java.io.IOException {
        byte[] bytes = Files.readAllBytes(Paths.get(path));
        return new String(bytes, StandardCharsets.UTF_8);
    }

    // 1. Build the invoice. Totals and VAT are calculated for you.
    static FinalizedInvoice buildInvoice(ChainPosition position) {
        try (InvoiceBuilder builder = InvoiceBuilder.create(
                 InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
             Address address = Address.create(
                 "SA", "Riyadh", "King Fahd Road", "1234", "12222",
                 null, "5678", "Olaya");
             PaymentMeans cash = PaymentMeans.create("10")) { // 10 = cash
            builder.setId("INV-1001");
            builder.setUuid(UUID.randomUUID().toString());
            builder.setIssueDatetime(OffsetDateTime.now());
            builder.setCurrency("SAR");
            builder.setChainPosition(position);
            builder.setSeller("Example Store", address, "399999999900003",
                "7003339333", "CRN");
            builder.addPaymentMeans(cash);
            builder.addLineItem("Notebook", new BigDecimal("2"), "PCE",
                new BigDecimal("50"), new BigDecimal("15"),
                VatCategory.Standard);
            return builder.build();
        }
    }

    // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
    // hash chain and certificate. It throws if a check fails, and returns the
    // XML to store and send.
    static String validate(SignedInvoice signed, ChainPosition position) {
        try (LocallyValidatedInvoice validated =
                 signed.validateForIssuance(position);
             SignedInvoice invoice = validated.invoice()) {
            for (ZatcaFindingData warning : validated.getWarnings()) {
                System.out.println("Warning: " + warning.getCode() + " "
                    + warning.getMessage());
            }
            return invoice.getXml();
        }
    }

    public static void main(String[] args) throws Exception {
        // The place of this invoice in the chain of the device. After the
        // first one, store the counter and hash of each invoice, and use
        // ChainPosition.after(counter, hash).
        try (ChainPosition position = ChainPosition.first();
             FinalizedInvoice invoice = buildInvoice(position);
             InvoiceTotals totals = invoice.totals();
             InvoiceSigner signer = InvoiceSigner.fromPem(
                 read("certificate.pem"), read("private-key.pem"))) {
            System.out.println("Net: " + totals.getLineExtension()
                + " SAR, VAT: " + totals.getTaxAmount()
                + " SAR, payable: " + totals.getPayableAmount() + " SAR");

            // 2. Sign it. This adds the cryptographic stamp, the
            // invoice hash and the QR code.
            try (SignedInvoice signed = signer.sign(invoice)) {
                String qrCode = signed.getQrCode();
                System.out.println(
                    "Invoice hash: " + signed.getInvoiceHash());
                System.out.println(
                    "QR payload: " + qrCode.substring(0, 32) + "...");
                String signedXml = validate(signed, position);
                System.out.println("Local ZATCA validation: passed");
                Files.write(Paths.get("signed.xml"),
                    signedXml.getBytes(StandardCharsets.UTF_8));
                System.out.println("Saved signed.xml");
            }
        } catch (IssuanceValidationException error) {
            for (ZatcaFindingData finding : error.getFindings()) {
                System.err.println(finding.getSeverity() + ": "
                    + finding.getCode() + " " + finding.getMessage());
            }
            System.err.println(
                "Local ZATCA validation failed; nothing was saved");
            System.exit(1);
        } catch (FatooraException error) {
            System.err.println(error.getClass().getSimpleName()
                + " (code " + error.getCode() + "): " + error.getMessage());
            System.exit(1);
        }
    }
}
