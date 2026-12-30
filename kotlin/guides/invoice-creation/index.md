# Create an invoice

Source: https://docs.fatoority.com/kotlin/guides/invoice-creation/

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [a project with the package installed](https://docs.fatoority.com/kotlin/#set-up-a-project).

Save this file, or [download it](https://docs.fatoority.com/assets/examples/kotlin/creation.kt):

```kotlin title="src/main/kotlin/Main.kt"
import com.fatoora.*
import java.io.File
import java.math.BigDecimal
import java.time.OffsetDateTime

fun main() {
    InvoiceBuilder.create(
        InvoiceTypeKind.Tax, InvoiceSubType.Simplified,
    ).use { builder ->
        builder.setId("INV-1001")
        builder.setUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d")
        builder.setIssueDatetime(
            OffsetDateTime.parse("2026-10-26T12:00:00+03:00"),
        )
        builder.setCurrency("SAR")
        // The device's first invoice. For the next one, use
        // ChainPosition.after(counter, hash).
        ChainPosition.first().use { builder.setChainPosition(it) }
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

```

Run it:

```sh
gradle -q run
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
  before; see [time of issue](https://docs.fatoority.com/kotlin/reference/invoice-model/#issue-time).
- Its place in the chain: its counter, and the hash of the
  [invoice before it](https://docs.fatoority.com/kotlin/concepts/e-invoicing/#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](https://docs.fatoority.com/kotlin/reference/invoice-model/#chain-position).
- The seller, with a VAT number and address. A standard (B2B) invoice also needs the buyer.
- At least one item, with its price before VAT.

Amounts are `BigDecimal`. Create them from text, so nothing is rounded on the way in.

## Next

- [Add discounts, other VAT rates and credit notes](https://docs.fatoority.com/kotlin/guides/invoice-recipes/)
- [Sign the invoice](https://docs.fatoority.com/kotlin/guides/invoice-signing/)
- [Every field you can set](https://docs.fatoority.com/kotlin/reference/invoice-model/)
