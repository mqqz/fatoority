// Creates a signing key and a certificate request for a device.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

// --8<-- [start:csr]
({String csrPem, String keyPem}) createCsr(
  String properties,
  Environment environment,
) {
  final key = SigningKey.generate();
  try {
    final csr = CsrProperties.parse(properties).build(key, environment);
    return (csrPem: csr.toPem(), keyPem: key.toPem());
  } finally {
    key.dispose();
  }
}
// --8<-- [end:csr]

void main() {
  final (:csrPem, :keyPem) = createCsr(
    File('csr.properties').readAsStringSync(),
    Environment.nonProduction,
  );
  File('csr.pem').writeAsStringSync(csrPem);
  // In production, keep the key in secure storage instead of a plain file.
  File('key.pem').writeAsStringSync(keyPem);
  print('Saved csr.pem and key.pem');
}
