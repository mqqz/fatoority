//! Pricing, VAT, credit note and prepayment recipes. Each section adds to creation.rs.
use fatoora_core::invoice::{
    Address, Adjustment, CountryCode, DocumentAdjustment, InvoiceBuilder, InvoiceSubType,
    InvoiceTime, InvoiceType, LineItem, OriginalInvoiceRef, Party, PaymentMeans, SellerRole,
    TaxExemption, VatBreakdown, VatCategory, VatId,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn new_invoice(kind: InvoiceType) -> Result<InvoiceBuilder> {
    let address = Address::new(
        CountryCode::parse("SA")?,
        "Riyadh",
        "King Fahd Road",
        "1234",
        "12222",
    )
    .with_additional_number("5678")
    .with_district("Olaya");
    let vat_id = VatId::parse("399999999900003")?;
    Ok(InvoiceBuilder::new(kind)
        .id("INV-1002")
        .uuid("0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11".parse()?)
        .issue_datetime("2026-10-26T09:30:00Z".parse()?)
        .currency("SAR".parse()?)
        .previous_invoice_hash("NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==".parse()?)
        .invoice_counter(2)
        .seller(Party::<SellerRole>::new("Example Store", address, vat_id, None))
        .payment_means(PaymentMeans::new("10"))
        .vat_category(VatCategory::Standard))
}

fn tax_invoice() -> Result<InvoiceBuilder> {
    new_invoice(InvoiceType::Tax(InvoiceSubType::Simplified))
}

fn notebooks() -> Result<LineItem> {
    Ok(LineItem::new(
        "Notebook",
        "2".parse()?,
        "PCE",
        "50".parse()?,
        "15".parse()?,
        VatCategory::Standard,
    )?)
}

fn price_per_pack() -> Result<InvoiceBuilder> {
    // --8<-- [start:price-per-pack]
    let item = LineItem::builder()
        .item_name("Notebook")
        .invoiced_quantity("25".parse()?)
        .invoiced_quantity_unit_code("PCE")
        .item_net_price("100".parse()?) // SAR 100 for ...
        .item_price_base_quantity("10".parse()?) // ... every 10 units
        .vat_category(VatCategory::Standard)
        .vat_rate("15".parse()?)
        .allowance(Adjustment::amount("10".parse()?).with_reason("Volume discount"))
        .build()?;
    // --8<-- [end:price-per-pack]
    Ok(tax_invoice()?.line_item(item))
}

fn document_discount() -> Result<InvoiceBuilder> {
    let builder = tax_invoice()?.line_item(notebooks()?);
    // --8<-- [start:document-discount]
    let builder = builder.allowance(DocumentAdjustment::new(
        Adjustment::amount("10".parse()?).with_reason("Loyalty discount"),
        VatCategory::Standard,
        "15".parse()?,
    ));
    // --8<-- [end:document-discount]
    Ok(builder)
}

fn mixed_vat() -> Result<InvoiceBuilder> {
    let builder = tax_invoice()?.line_item(notebooks()?);
    // --8<-- [start:mixed-vat]
    let medicine = LineItem::new(
        "Medicine",
        "1".parse()?,
        "PCE",
        "50".parse()?,
        "0".parse()?,
        VatCategory::Zero,
    )?;
    let builder = builder.line_item(medicine).tax_exemption(
        VatCategory::Zero,
        "0".parse()?,
        TaxExemption::default()
            .with_reason_code("VATEX-SA-35")
            .with_reason("Medicines and medical equipment"),
    );
    // --8<-- [end:mixed-vat]
    Ok(builder)
}

fn credit_note() -> Result<InvoiceBuilder> {
    // --8<-- [start:credit-note]
    let kind = InvoiceType::CreditNote(InvoiceSubType::Simplified);
    let builder = new_invoice(kind)? // A new ID, UUID, time, counter and previous hash.
        .billing_reference(OriginalInvoiceRef::new("INV-1001"))
        .payment_instruction("Return of goods");
    // --8<-- [end:credit-note]
    Ok(builder.line_item(notebooks()?))
}

fn prepayment() -> Result<InvoiceBuilder> {
    let builder = tax_invoice()?.line_item(notebooks()?);
    // --8<-- [start:prepayment]
    let advance = LineItem::builder()
        .item_name("Advance payment")
        .invoiced_quantity("0".parse()?)
        .invoiced_quantity_unit_code("PCE")
        .item_net_price("0".parse()?)
        .vat_category(VatCategory::Standard)
        .vat_rate("15".parse()?)
        .document_reference(
            OriginalInvoiceRef::new("PRE-1001")
                .with_uuid("b2a43c49-3aab-4e3b-9d67-0da45a5e33cc".parse()?)
                .with_issue_date("2026-10-25".parse()?)
                .with_issue_time(InvoiceTime::parse("09:00:00Z")?)
                .with_document_type_code("386"),
        )
        .tax_subtotal(VatBreakdown::new(
            VatCategory::Standard,
            "15".parse()?,
            "20".parse()?,
            "3".parse()?,
        )?)
        .build()?;
    let builder = builder.line_item(advance).prepaid_amount("23".parse()?);
    // --8<-- [end:prepayment]
    Ok(builder)
}

fn main() -> Result<()> {
    for (name, builder, vat, payable) in [
        ("price-per-pack", price_per_pack()?, "36", "276"),
        ("document-discount", document_discount()?, "13.50", "103.50"),
        ("mixed-vat", mixed_vat()?, "15", "165"),
        ("credit-note", credit_note()?, "15", "115"),
        ("prepayment", prepayment()?, "15", "92"),
    ] {
        let invoice = builder.build()?;
        let totals = invoice.totals();
        assert_eq!(totals.tax_amount(), vat.parse()?);
        assert_eq!(totals.payable_amount(), payable.parse()?);
        println!(
            "{name}: VAT {}, payable {}",
            totals.tax_amount(),
            totals.payable_amount()
        );
    }
    Ok(())
}
