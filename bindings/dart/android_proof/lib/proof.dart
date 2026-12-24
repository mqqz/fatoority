import 'dart:convert';

import 'package:fatoority/fatoority.dart';

/// The initial previous-invoice hash, as in the validation examples.
const _previousHash =
    'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==';

void _check(bool condition, String what) {
  if (!condition) throw StateError('failed: $what');
}

/// Hashes, creates a CSR, signs both ways and validates. Throws on any mismatch
/// and returns how long each step took.
String runProof({
  required String invoiceXml,
  required String csrProperties,
  required List<int> certificateDer,
  required List<int> privateKeyDer,
}) {
  final timings = <String>[];
  T timed<T>(String name, T Function() action) {
    final watch = Stopwatch()..start();
    final result = action();
    timings.add('$name=${watch.elapsedMicroseconds}us');
    return result;
  }

  try {
    _check(
      timed('hash', () => Xml.hash(invoiceXml)) ==
          'aqY8frWKpauDQqXCsdne5hYwMQCo1DUUNKLfSAtT2mg=',
      'invoice hash matches the official SDK',
    );

    final csr = timed(
      'csr',
      () =>
          CsrProperties.fromStr(csrProperties)
              .build(SigningKey.generate(), Environment.nonProduction)
              .toPem(),
    );
    _check(csr.contains('CERTIFICATE REQUEST'), 'CSR');

    final signer = InvoiceSigner.fromDer(certificateDer, privateKeyDer);
    final signed = timed(
      'sign',
      () => signer.sign(FinalizedInvoice.fromXml(invoiceXml)),
    );
    _check(signed.qrCode().isNotEmpty, 'QR code');

    final pending = FinalizedInvoice.fromXml(invoiceXml)
        .beginSigning(Certificate.fromDer(certificateDer));
    _check(pending.prehash().length == 32, 'prehash length');
    final external = pending.finishDer(base64.decode(signed.signature()));
    _check(external.xml() == signed.xml(), 'external signing matches software');

    for (final step in ['validate_first', 'validate_again']) {
      final report = timed(
        step,
        () => Xml.validateZatca(
          signed.xml(),
          jsonEncode({'previous_invoice_hash': _previousHash}),
        ),
      );
      _check(report.isComplete() && report.isValid(), 'ZATCA validation');
    }
    final invalid = Xml.validateZatca('<wrong/>');
    _check(invalid.stage(0).finding(0).code() == 'XSD_INVALID', 'finding');

    var rejected = false;
    try {
      Certificate.fromDer([1, 2, 3]);
    } on BindingError catch (error) {
      rejected = error.code() == 1;
    }
    _check(rejected, 'typed error');

    signer.dispose();
    signer.dispose();
    var disposed = false;
    try {
      signer.certificate();
    } on StateError {
      disposed = true;
    }
    _check(disposed, 'use after dispose');
  } on BindingError catch (error) {
    throw StateError('native error ${error.code()}: ${error.message()}');
  }
  return timings.join(' ');
}
