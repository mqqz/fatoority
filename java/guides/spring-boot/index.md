# Spring Boot

Source: https://docs.fatoority.com/java/guides/spring-boot/

Issue a signed invoice from a web request. Spring holds one signer, so the
certificate and key load once.

## Create the project

You need JDK 17 or later.

```sh
mkdir -p zatca-web/src/main/java/com/example/zatca && cd zatca-web
curl -O https://docs.fatoority.com/assets/examples/sdk/java/spring-boot/pom.xml
```

To add it to a Spring Boot project you already have:

```xml
<dependency>
  <groupId>com.fatoority</groupId>
  <artifactId>fatoority</artifactId>
  <version>0.9.0</version>
</dependency>
```

Then download a practice certificate and key. They are public, so use them only for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Add the service

Save this as `src/main/java/com/example/zatca/ZatcaApplication.java`
([download](https://docs.fatoority.com/assets/examples/sdk/java/spring-boot/ZatcaApplication.java)):

```java
// A Spring Boot service that issues signed ZATCA simplified invoices.
package com.example.zatca;

import com.fatoora.*;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.OffsetDateTime;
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

    // Load the certificate and key once, not per request.
    // Spring closes the signer.
    @Bean
    InvoiceSigner invoiceSigner() throws Exception {
        return InvoiceSigner.fromPem(
            Files.readString(Path.of("certificate.pem")),
            Files.readString(Path.of("private-key.pem")));
    }
}

record SaleLine(
    String description, BigDecimal quantity, BigDecimal unitPrice) {}
record Sale(String invoiceId, List<SaleLine> lines) {}
record IssuedInvoice(
    String invoiceHash, String qrCode, BigDecimal payable, String xml) {}

@RestController
class InvoiceController {
    private final InvoiceIssuer issuer;

    InvoiceController(InvoiceIssuer issuer) { this.issuer = issuer; }

    @PostMapping("/invoices")
    IssuedInvoice issue(@RequestBody Sale sale) { return issuer.issue(sale); }

    @ExceptionHandler(FatooraException.class)
    ResponseEntity<Map<String, Object>> refused(FatooraException error) {
        return ResponseEntity.unprocessableEntity()
            .body(Map.of(
                "code", error.getCode(), "message", error.getMessage()));
    }
}

@Service
class InvoiceIssuer {
    private final InvoiceSigner signer;

    // The counter and hash of the last invoice of this device. Keep
    // them in your database and update them in the same transaction
    // that stores the invoice.
    private BigInteger lastCounter;
    private String lastHash;

    InvoiceIssuer(InvoiceSigner signer) { this.signer = signer; }

    synchronized IssuedInvoice issue(Sale sale) {
        try (ChainPosition position = lastHash == null
                 ? ChainPosition.first()
                 : ChainPosition.after(lastCounter, lastHash);
             FinalizedInvoice invoice = build(sale, position);
             InvoiceTotals totals = invoice.totals();
             SignedInvoice signed = signer.sign(invoice)) {
            // An invoice that fails here was not issued, so the next
            // one can take its place.
            signed.validateForIssuance(position).close();
            lastCounter = position.getInvoiceCounter();
            lastHash = signed.getInvoiceHash();
            return new IssuedInvoice(lastHash, signed.getQrCode(),
                totals.getPayableAmount(), signed.getXml());
        }
    }

    private FinalizedInvoice build(Sale sale, ChainPosition position) {
        try (InvoiceBuilder builder = InvoiceBuilder.create(
                 InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
             Address address = Address.create(
                 "SA", "Riyadh", "King Fahd Road", "1234", "12222",
                 null, "5678", "Olaya");
             PaymentMeans cash = PaymentMeans.create("10")) {
            builder.setId(sale.invoiceId());
            builder.setUuid(UUID.randomUUID().toString());
            builder.setIssueDatetime(OffsetDateTime.now());
            builder.setCurrency("SAR");
            builder.setChainPosition(position);
            builder.setSeller("Example Store", address, "399999999900003",
                "7003339333", "CRN");
            builder.addPaymentMeans(cash);
            for (SaleLine line : sale.lines()) {
                builder.addLineItem(
                    line.description(), line.quantity(), "PCE",
                    line.unitPrice(), new BigDecimal("15"),
                    VatCategory.Standard);
            }
            return builder.build();
        }
    }
}

```

Run it and create an invoice:

```sh
mvn spring-boot:run
```

```sh
curl -X POST localhost:8080/invoices -H 'content-type: application/json' \
  -d '{"invoiceId": "INV-1", "lines": [{"description": "Notebook", "quantity": 2, "unitPrice": 50}]}'
```

The response has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

## Before production

- Keep the counter and the last hash in your database, and lock the device's row
  while you issue an invoice, for example with `@Lock(PESSIMISTIC_WRITE)` in a
  `@Transactional` method. The example keeps them in memory, which works for one server only.
- Load the certificate and key from a secret store, not from the working folder.
- Send invoices to ZATCA from a scheduled job or a queue, so a slow network does not slow
  down the sale.
- Close every object you create. Only the signer lives as long as the application.

## Next

- [Report the invoice](https://docs.fatoority.com/java/guides/api/)
- [Show the QR code](https://docs.fatoority.com/java/guides/qr/)
- [Go live](https://docs.fatoority.com/java/guides/go-live/)
