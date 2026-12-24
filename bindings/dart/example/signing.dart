// Signs invoice XML with a key in memory, or with one held by an HSM or KMS.
import 'dart:io';
import 'dart:typed_data';

import 'package:fatoority/fatoority.dart';

// --8<-- [start:signing]
String signInvoice(String xml, String certificatePem, String keyPem) {
  final signer = InvoiceSigner.fromPem(certPem: certificatePem, keyPem: keyPem);
  try {
    return signer.signXml(xml);
  } finally {
    signer.dispose();
  }
}
// --8<-- [end:signing]

// --8<-- [start:external-signing]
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
// --8<-- [end:external-signing]

// --8<-- [start:qr]
String readQr(String signedXml) {
  final invoice = SignedInvoice.fromXml(signedXml);
  try {
    return invoice.qrCode;
  } finally {
    invoice.dispose();
  }
}
// --8<-- [end:qr]

void main() {
  final signed = signInvoice(
    File('invoice.xml').readAsStringSync(),
    File('certificate.pem').readAsStringSync(),
    File('private-key.pem').readAsStringSync(),
  );
  File('signed-invoice.xml').writeAsStringSync(signed);
  print(readQr(signed));
}
