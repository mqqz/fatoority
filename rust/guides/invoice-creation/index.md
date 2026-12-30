# Create an invoice

Source: https://docs.fatoority.com/rust/guides/invoice-creation/

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [a project with the package installed](https://docs.fatoority.com/rust/#set-up-a-project).

Save this file, or [download it](https://docs.fatoority.com/assets/examples/rust/creation.rs):

```rust title="src/main.rs"
use fatoora_core::invoice::{
    Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceType,
    LineItem, OtherId, PaymentMeans, Seller, VatCategory,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let seller = Seller::new(
        "Example Store",
        Address::new(
            "SA".parse()?,
            "Riyadh",
            "King Fahd Road",
            "1234",
            "12222",
        )
        .with_additional_number("5678")
        .with_district("Olaya"),
        "399999999900003".parse()?, // VAT number
        Some(OtherId::with_scheme("7003339333", "CRN")),
    );
    let item = LineItem::new(
        "Notebook",
        2.into(),
        "PCE",
        50.into(),
        15.into(),
        VatCategory::Standard,
    )?;
    let invoice =
        InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
            .id("INV-1001")
            .uuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d".parse()?)
            .issue_datetime("2026-10-26T12:00:00".parse()?)
            .currency("SAR".parse()?)
            // The device's first invoice. For the next one, use
            // ChainPosition::after(counter, hash).
            .chain_position(ChainPosition::first())
            .seller(seller)
            .payment_means(PaymentMeans::new("10"))
            .line_item(item)
            .build()?;

    std::fs::write("invoice.xml", invoice.to_xml()?)?;
    println!("VAT: {} SAR", invoice.totals().tax_amount());
    println!("Payable: {} SAR", invoice.totals().payable_amount());
    println!("Saved invoice.xml");
    Ok(())
}

```

Run it:

```sh
cargo run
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
  before; see [time of issue](https://docs.fatoority.com/rust/reference/invoice-model/#issue-time).
- Its place in the chain: its counter, and the hash of the
  [invoice before it](https://docs.fatoority.com/rust/concepts/e-invoicing/#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](https://docs.fatoority.com/rust/reference/invoice-model/#chain-position).
- The seller, with a VAT number and address. A standard (B2B) invoice also needs the buyer.
- At least one item, with its price before VAT.

Amounts are `Decimal`, so nothing is rounded on the way in. Write a whole number as `50.into()`, and
parse any other from text: `"10.50".parse()?`.

## Next

- [Add discounts, other VAT rates and credit notes](https://docs.fatoority.com/rust/guides/invoice-recipes/)
- [Sign the invoice](https://docs.fatoority.com/rust/guides/invoice-signing/)
- [Every field you can set](https://docs.fatoority.com/rust/reference/invoice-model/)
