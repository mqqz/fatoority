// A Spring Boot service that issues signed ZATCA simplified invoices.
package com.example.zatca;

import com.fatoora.*;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;
import org.springframework.context.annotation.Bean;
import org.springframework.http.ResponseEntity;
import org.springframework.stereotype.Service;
import org.springframework.web.bind.annotation.*;

@SpringBootApplication
public class ZatcaApplication {
    public static void main(String[] args) {
        SpringApplication.run(ZatcaApplication.class, args);
    }

    // Load the certificate and key once, not per request. Spring closes the signer.
    @Bean
    InvoiceSigner invoiceSigner() throws Exception {
        return InvoiceSigner.fromPem(
            Files.readString(Path.of("certificate.pem")), Files.readString(Path.of("private-key.pem")));
    }
}

record SaleLine(String description, BigDecimal quantity, BigDecimal unitPrice) {}
record Sale(String invoiceId, List<SaleLine> lines) {}
record IssuedInvoice(String invoiceHash, String qrCode, BigDecimal payable, String xml) {}

@RestController
class InvoiceController {
    private final InvoiceIssuer issuer;

    InvoiceController(InvoiceIssuer issuer) { this.issuer = issuer; }

    @PostMapping("/invoices")
    IssuedInvoice issue(@RequestBody Sale sale) { return issuer.issue(sale); }

    @ExceptionHandler(FatooraException.class)
    ResponseEntity<Map<String, Object>> refused(FatooraException error) {
        return ResponseEntity.unprocessableEntity()
            .body(Map.of("code", error.getCode(), "message", error.getMessage()));
    }
}

@Service
class InvoiceIssuer {
    private final InvoiceSigner signer;

    // The counter and previous hash form a chain per device. Keep them in your
    // database and update them in the same transaction that stores the invoice.
    private BigInteger counter = BigInteger.ZERO;
    private String previousHash =
        "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

    InvoiceIssuer(InvoiceSigner signer) { this.signer = signer; }

    synchronized IssuedInvoice issue(Sale sale) {
        try (FinalizedInvoice invoice = build(sale);
             InvoiceTotals totals = invoice.totals();
             SignedInvoice signed = signer.sign(invoice)) {
            String xml = signed.getXml();
            String options = "{\"previous_invoice_hash\":\"" + previousHash + "\"}";
            try (ZatcaValidationReport report = Xml.validateZatca(xml, options)) {
                if (!report.isValid()) {
                    throw new IllegalStateException("Local ZATCA validation failed: " + report.toJson());
                }
            }
            counter = counter.add(BigInteger.ONE);
            previousHash = signed.getInvoiceHash();
            return new IssuedInvoice(previousHash, signed.getQrCode(), totals.getPayableAmount(), xml);
        }
    }

    private FinalizedInvoice build(Sale sale) {
        try (InvoiceBuilder builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
             Address address = Address.create(
                 "SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
             PaymentMeans cash = PaymentMeans.create("10")) {
            builder.setId(sale.invoiceId());
            builder.setUuid(UUID.randomUUID().toString());
            builder.setIssueDatetime(Instant.now().truncatedTo(ChronoUnit.SECONDS).toString());
            builder.setCurrency("SAR");
            builder.setInvoiceCounter(counter.add(BigInteger.ONE));
            builder.setPreviousInvoiceHash(previousHash);
            builder.setVatCategory(VatCategory.Standard);
            builder.setSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
            builder.addPaymentMeans(cash);
            for (SaleLine line : sale.lines()) {
                builder.addLineItem(line.description(), line.quantity(), "PCE", line.unitPrice(),
                    new BigDecimal("15"), VatCategory.Standard);
            }
            return builder.build();
        }
    }
}
