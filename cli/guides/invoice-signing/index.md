# Sign an invoice

Source: https://docs.fatoority.com/cli/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [the command line installed](https://docs.fatoority.com/cli/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

```sh
fatoora sign --invoice invoice.xml --cert certificate.pem --key private-key.pem \
  --signed-invoice signed.xml
```

**Keep the signed XML as it is**

Store and send exactly this text. Reformatting it breaks the signature.

## Use your own certificate

The certificate comes from ZATCA, issued for the private key you made with your
[CSR](https://docs.fatoority.com/cli/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/cli/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/cli/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/cli/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/cli/guides/qr/)
