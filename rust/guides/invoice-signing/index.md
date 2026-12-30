# Sign an invoice

Source: https://docs.fatoority.com/rust/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [a project with the package installed](https://docs.fatoority.com/rust/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/rust/signing.rs):

```rust title="src/main.rs"
use fatoora_core::invoice::sign::InvoiceSigner;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = std::fs::read_to_string("invoice.xml")?;
    let certificate = std::fs::read_to_string("certificate.pem")?;
    let key = std::fs::read_to_string("private-key.pem")?;
    let signer = InvoiceSigner::from_pem(&certificate, &key)?;
    std::fs::write("signed.xml", signer.sign_xml(&xml)?)?;
    println!("Saved signed.xml");
    Ok(())
}

```

Run it:

```sh
cargo run
```

You should see:

```text
Saved signed.xml
```

An invoice that you just built needs no XML first: sign it with `invoice.sign(&signer)`. That uses it up, so
read what you need from it before.

**Keep the signed XML as it is**

Store and send exactly this text. Reformatting it breaks the signature.

## Use your own certificate

The certificate comes from ZATCA, issued for the private key you made with your
[CSR](https://docs.fatoority.com/rust/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/rust/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/rust/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/rust/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/rust/guides/qr/)
- [Signing reference](https://docs.fatoority.com/rust/reference/invoice-signing/)
