// Reads the QR code from a signed invoice.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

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
  final payload = readQr(File('signed.xml').readAsStringSync());
  File('qr.txt').writeAsStringSync(payload);
  print(payload);
}
