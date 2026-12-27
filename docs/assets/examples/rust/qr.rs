use fatoora_core::invoice::SignedInvoice;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = std::fs::read_to_string("signed.xml")?;
    let invoice = SignedInvoice::from_xml(&xml)?;
    std::fs::write("qr.txt", invoice.qr_code())?;
    println!("{}", invoice.qr_code());
    Ok(())
}
