import 'dart:io';

import 'package:test/test.dart';

import '../android_proof/lib/proof.dart';

void main() {
  test('the Android proof passes on this host', () {
    final fixtures = Directory('../../fatoora-core/tests/fixtures').path;
    final parity = '$fixtures/sdk-parity';
    printOnFailure(
      runProof(
        invoiceXml: File(
          '$parity/cases/simplified-invoice/input.xml',
        ).readAsStringSync(),
        csrProperties: File(
          '$fixtures/csr-configs/csr-config-example-EN.properties',
        ).readAsStringSync(),
        certificateDer: File(
          '$parity/credentials/certificate.der',
        ).readAsBytesSync(),
        privateKeyDer: File(
          '$parity/credentials/private-key.der',
        ).readAsBytesSync(),
      ),
    );
  });
}
