# Sign an invoice

Source: https://docs.fatoority.com/csharp/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [a project with the package installed](https://docs.fatoority.com/csharp/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/csharp/signing.cs):

```csharp title="Program.cs"
using Fatoora;

using var signer = InvoiceSigner.FromPem(
    File.ReadAllText("certificate.pem"),
    File.ReadAllText("private-key.pem"));
string signed = signer.SignXml(File.ReadAllText("invoice.xml"));
File.WriteAllText("signed.xml", signed);
Console.WriteLine("Saved signed.xml");

```

Run it:

```sh
dotnet run
```

You should see:

```text
Saved signed.xml
```

An invoice that you just built needs no XML first: sign it with `signer.Sign(invoice)`. That uses it up, so
read what you need from it before.

**Keep the signed XML as it is**

Store and send exactly this text. Reformatting it breaks the signature.

## Use your own certificate

The certificate comes from ZATCA, issued for the private key you made with your
[CSR](https://docs.fatoority.com/csharp/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/csharp/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/csharp/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/csharp/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/csharp/guides/qr/)
- [Signing reference](https://docs.fatoority.com/csharp/reference/invoice-signing/)
