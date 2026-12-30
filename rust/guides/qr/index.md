# Read the QR code

Source: https://docs.fatoority.com/rust/guides/qr/

Every signed invoice already contains its QR code, as text. Read the text and
give it to any QR library to draw the image.

You need [a project with the package installed](https://docs.fatoority.com/rust/#set-up-a-project) and
a signed invoice. Use [your own](https://docs.fatoority.com/rust/guides/invoice-signing/) or this sample:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/rust/qr.rs):

```rust title="src/main.rs"
use fatoora_core::invoice::SignedInvoice;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = std::fs::read_to_string("signed.xml")?;
    let invoice = SignedInvoice::from_xml(&xml)?;
    std::fs::write("qr.txt", invoice.qr_code())?;
    println!("{}", invoice.qr_code());
    Ok(())
}

```

Run it:

```sh
cargo run
```

The program prints the text, which starts with `AQ` and looks like random letters, and saves it in
`qr.txt`.

## Draw the image

Pass the text to your QR library **as it is**. It is already encoded, so do not
decode it or encode it again.

```sh
cargo add fast_qr --features svg
```

```rust
use fast_qr::QRBuilder;
use fast_qr::convert::svg::SvgBuilder;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string("qr.txt")?;
    let code = QRBuilder::new(text.trim()).build()?;
    std::fs::write("qr.svg", SvgBuilder::default().to_str(&code))?;
    Ok(())
}
```

To see what is inside a code, paste the text into the
[QR code decoder](https://fatoority.com/tools/qr-decoder/). It runs in your browser and uploads nothing.

## Next

- [What the QR code contains](https://docs.fatoority.com/rust/reference/qr/)
- [Check the QR code and signature](https://docs.fatoority.com/rust/guides/validation/)
