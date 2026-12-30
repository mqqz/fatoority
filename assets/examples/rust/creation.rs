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
