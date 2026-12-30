# Sign an invoice

Source: https://docs.fatoority.com/dart/guides/invoice-signing/

Signing adds the signature, the invoice hash and the QR code to the XML.

You need [a project with the package installed](https://docs.fatoority.com/dart/#set-up-a-project) and
three files. These are public samples, for practice only:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

Save this file, or [download it](https://github.com/mqqz/fatoority/blob/main/bindings/dart/example/signing.dart):

```dart title="bin/main.dart"
// Signs invoice XML with a key in memory, or with one held by an HSM or KMS.
import 'dart:io';
import 'dart:typed_data';

import 'package:fatoority/fatoority.dart';

String signInvoice(String xml, String certificatePem, String keyPem) {
  final signer = InvoiceSigner.fromPem(certPem: certificatePem, keyPem: keyPem);
  try {
    return signer.signXml(xml);
  } finally {
    signer.dispose();
  }
}

// kmsSign signs the 32-byte prehash as it is (no hashing) and returns a DER
// signature, for example AWS KMS Sign with MessageType DIGEST and an
// ECC_SECG_P256K1 key.
Future<String> signWithExternalKey(
  String xml,
  String certificatePem,
  Future<Uint8List> Function(Uint8List prehash) kmsSign,
) async {
  final certificate = Certificate.fromPem(certificatePem);
  final pending = Xml.beginSigning(xml, certificate);
  try {
    return pending.finishDer(await kmsSign(pending.prehash));
  } finally {
    pending.dispose();
    certificate.dispose();
  }
}

void main() {
  final signed = signInvoice(
    File('invoice.xml').readAsStringSync(),
    File('certificate.pem').readAsStringSync(),
    File('private-key.pem').readAsStringSync(),
  );
  File('signed.xml').writeAsStringSync(signed);
  print('Saved signed.xml');
}

```

Run it:

```sh
dart run bin/main.dart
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
[CSR](https://docs.fatoority.com/dart/guides/csr/). It is part of your credentials, so you can
[create the signer from them](https://docs.fatoority.com/dart/guides/api/#use-the-certificate). If the key must stay in an HSM or a
cloud KMS, [sign with an external key](https://docs.fatoority.com/dart/guides/external-signing/).

## Next

- [Validate the signed invoice](https://docs.fatoority.com/dart/guides/validation/)
- [Read the QR code](https://docs.fatoority.com/dart/guides/qr/)
- [Signing reference](https://docs.fatoority.com/dart/reference/invoice-signing/)
