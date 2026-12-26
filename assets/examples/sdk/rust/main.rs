// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
use chrono::Utc;
use fatoora_core::invoice::sign::InvoiceSigner;
use fatoora_core::invoice::validation::{Validator, ZatcaValidationOptions};
use fatoora_core::invoice::{
    Address, CountryCode, InvoiceBuilder, InvoiceSubType, InvoiceType, LineItem, OtherId, Party,
    PaymentMeans, SellerRole, VatCategory, VatId,
};
use uuid::Uuid;

// Hash of the previous invoice from this device. A device's first invoice uses
// this fixed value; afterwards, store each invoice hash and pass it to the next.
const PREVIOUS_HASH: &str =
    "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Build the invoice. Totals and VAT are calculated for you.
    let address = Address::new(
        CountryCode::parse("SA")?,
        "Riyadh",
        "King Fahd Road",
        "1234",
        "12222",
    )
    .with_additional_number("5678")
    .with_district("Olaya");
    let seller = Party::<SellerRole>::new(
        "Example Store",
        address,
        VatId::parse("399999999900003")?,
        Some(OtherId::with_scheme("7003339333", "CRN")),
    );
    let item = LineItem::new(
        "Notebook",
        "2".parse()?,
        "PCE",
        "50".parse()?,
        "15".parse()?,
        VatCategory::Standard,
    )?;
    let invoice = InvoiceBuilder::new(InvoiceType::Tax(InvoiceSubType::Simplified))
        .id("INV-1001")
        .uuid(Uuid::new_v4().into())
        .issue_datetime(Utc::now().into())
        .currency("SAR".parse()?)
        .previous_invoice_hash(PREVIOUS_HASH.parse()?)
        .invoice_counter(1)
        .seller(seller)
        .payment_means(PaymentMeans::new("10")) // 10 = cash
        .vat_category(VatCategory::Standard)
        .line_item(item)
        .build()?;
    let totals = invoice.totals();
    println!(
        "Net: {} SAR, VAT: {} SAR, payable: {} SAR",
        totals.line_extension(),
        totals.tax_amount(),
        totals.payable_amount()
    );

    // 2. Sign it. This adds the cryptographic stamp, the invoice hash and the QR code.
    let signer = InvoiceSigner::from_pem(
        &std::fs::read_to_string("certificate.pem")?,
        &std::fs::read_to_string("private-key.pem")?,
    )?;
    let signed = invoice.sign(&signer)?;
    println!("Invoice hash: {}", signed.invoice_hash());
    println!("QR payload: {}...", &signed.qr_code()[..32]);

    // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR and hash chain.
    let options = ZatcaValidationOptions {
        previous_invoice_hash: Some(PREVIOUS_HASH.parse()?),
        ..Default::default()
    };
    let report = Validator::new().validate_zatca(signed.xml(), &options)?;
    for finding in report.stages.iter().flat_map(|stage| &stage.findings) {
        let finding = &finding.finding;
        println!(
            "{:?}: {} {}",
            finding.severity, finding.code, finding.message
        );
    }
    if !report.is_valid() {
        return Err("Local ZATCA validation failed; nothing was saved".into());
    }
    println!("Local ZATCA validation: passed");

    std::fs::write("signed.xml", signed.xml())?;
    println!("Saved signed.xml");
    Ok(())
}
