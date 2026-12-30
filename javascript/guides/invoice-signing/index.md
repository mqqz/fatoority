# Sign an invoice

Source: https://docs.fatoority.com/javascript/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [a project with the package installed](https://docs.fatoority.com/javascript/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Save this file, or [download it](https://docs.fatoority.com/assets/examples/javascript/signing.mjs):

```js title="signing.mjs"
import { readFileSync, writeFileSync } from 'node:fs';
import { InvoiceSigner } from 'fatoority';

const signer = InvoiceSigner.fromPem(
  readFileSync('certificate.pem', 'utf8'),
  readFileSync('private-key.pem', 'utf8'),
);
const signed = signer.signXml(readFileSync('invoice.xml', 'utf8'));
writeFileSync('signed.xml', signed);
console.log('Saved signed.xml');

```

Run it:

```sh
node signing.mjs
```

You should see:

```text
Saved signed.xml
```

An invoice that you just built needs no XML first: sign it with `signer.sign(invoice)`. That uses it up, so
read what you need from it before.

**Keep the signed XML as it is**

Store and send exactly this text. Reformatting it breaks the signature.

## Use your own certificate

The certificate comes from ZATCA, issued for the private key you made with your
[CSR](https://docs.fatoority.com/javascript/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/javascript/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/javascript/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/javascript/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/javascript/guides/qr/)
- [Signing reference](https://docs.fatoority.com/javascript/reference/invoice-signing/)
