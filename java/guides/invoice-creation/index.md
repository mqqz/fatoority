# Create an invoice

Source: https://docs.fatoority.com/java/guides/invoice-creation/

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [a project with the package installed](https://docs.fatoority.com/java/#set-up-a-project).

Save this file, or [download it](https://docs.fatoority.com/assets/examples/java/creation.java):

```java title="src/main/java/Main.java"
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

```

Run it:

```sh
mvn -q compile exec:java
```

You should see:

```text
VAT: 15 SAR
Payable: 115 SAR
Saved invoice.xml
```

## What you provide

- An ID of your own, such as `INV-1001`, and a new random UUID for each invoice.
- The issue time. Between midnight and 03:00 in Riyadh, the date in UTC is the day
  before; see [time of issue](https://docs.fatoority.com/java/reference/invoice-model/#issue-time).
- Its place in the chain: its counter, and the hash of the
  [invoice before it](https://docs.fatoority.com/java/concepts/e-invoicing/#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](https://docs.fatoority.com/java/reference/invoice-model/#chain-position).
- The seller, with a VAT number and address. A standard (B2B) invoice also needs the buyer.
- At least one item, with its price before VAT.

Amounts are `BigDecimal`. Create them from text, so nothing is rounded on the way in.

## Next

- [Add discounts, other VAT rates and credit notes](https://docs.fatoority.com/java/guides/invoice-recipes/)
- [Sign the invoice](https://docs.fatoority.com/java/guides/invoice-signing/)
- [Every field you can set](https://docs.fatoority.com/java/reference/invoice-model/)
