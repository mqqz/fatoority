// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
use fatoora_core::Timestamp;
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::Validator;
use fatoora_core::invoice::{
    Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceType,
    LineItem, OtherId, PaymentMeans, Seller, VatCategory,
};
use uuid::Uuid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The place of this invoice in the chain of the device. After the first
    // one, store the counter and hash of each invoice, and use
    // ChainPosition::after(counter, hash).
    let position = ChainPosition::first();

    // 1. Build the invoice. Totals and VAT are calculated for you.
    let address = Address::new(
        "SA".parse()?,
        "Riyadh",
        "King Fahd Road",
        "1234",
        "12222",
    )
    .with_additional_number("5678")
    .with_district("Olaya");
    let seller = Seller::new(
        "Example Store",
        address,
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
            .uuid(Uuid::new_v4().into())
            .issue_datetime(Timestamp::now().into())
            .currency("SAR".parse()?)
            .chain_position(position.clone())
            .seller(seller)
            .payment_means(PaymentMeans::new("10")) // 10 = cash
            .line_item(item)
            .build()?;
    let totals = invoice.totals();
    println!(
        "Net: {} SAR, VAT: {} SAR, payable: {} SAR",
        totals.line_extension(),
        totals.tax_amount(),
        totals.payable_amount()
    );

    // 2. Sign it. This adds the cryptographic stamp, the
    // invoice hash and the QR code.
    let signer = InvoiceSigner::from_pem(
        &std::fs::read_to_string("certificate.pem")?,
        &std::fs::read_to_string("private-key.pem")?,
    )?;
    let signed = invoice.sign(&signer)?;
    println!("Invoice hash: {}", signed.invoice_hash());
    println!("QR payload: {}...", &signed.qr_code()[..32]);

    // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
    // hash chain and certificate.
    let now = Timestamp::now();
    let validated = match Validator::new()
        .validate_for_issuance(&signed, &position, now)
    {
        Ok(validated) => validated,
        Err(error) => {
            for finding in error.findings() {
                eprintln!("{} {}", finding.code(), finding.message());
            }
            return Err(
                "Local ZATCA validation failed; nothing was saved".into()
            );
        }
    };
    for warning in validated.warnings() {
        println!("Warning: {} {}", warning.code(), warning.message());
    }
    println!("Local ZATCA validation: passed");

    std::fs::write("signed.xml", validated.invoice().xml())?;
    println!("Saved signed.xml");
    Ok(())
}
