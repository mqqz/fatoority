# Sign an invoice

Source: https://docs.fatoority.com/python/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [a project with the package installed](https://docs.fatoority.com/python/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/python/signing.py):

```python title="signing.py"
from pathlib import Path
from fatoora import InvoiceSigner

xml = Path("invoice.xml").read_text(encoding="utf-8")
certificate = Path("certificate.pem").read_text(encoding="utf-8")
key = Path("private-key.pem").read_text(encoding="utf-8")
with InvoiceSigner.from_pem(certificate, key) as signer:
    signed_xml = signer.sign_xml(xml)
Path("signed.xml").write_text(signed_xml, encoding="utf-8")
print("Saved signed.xml")

```

Run it:

```sh
python signing.py
```

You should see:

```text
Saved signed.xml
```

An invoice that you just built needs no XML first: sign it with `invoice.sign(signer)`. That uses it up, so
read what you need from it before.

**Keep the signed XML as it is**

Store and send exactly this text. Reformatting it breaks the signature.

## Use your own certificate

The certificate comes from ZATCA, issued for the private key you made with your
[CSR](https://docs.fatoority.com/python/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/python/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/python/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/python/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/python/guides/qr/)
- [Signing reference](https://docs.fatoority.com/python/reference/invoice-signing/)
