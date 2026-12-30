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
      timed('hash', () => Xml.computeInvoiceHash(invoiceXml)) ==
          'aqY8frWKpauDQqXCsdne5hYwMQCo1DUUNKLfSAtT2mg=',
      'invoice hash matches the official SDK',
    );

    final csr = timed(
      'csr',
      () => CsrProperties.parse(
        csrProperties,
      ).build(SigningKey.generate(), Environment.nonProduction).toPem(),
    );
    _check(csr.contains('CERTIFICATE REQUEST'), 'CSR');

    final signer = InvoiceSigner.fromDer(
      certDer: certificateDer,
      keyDer: privateKeyDer,
    );
    // The XML states the second of signing, so both signatures use the same time.
    final signingTime = DateTime.utc(2026, 12, 23, 9);
    final signed = timed(
      'sign',
      () => signer.signAt(FinalizedInvoice.fromXml(invoiceXml), signingTime),
    );
    _check(signed.qrCode.isNotEmpty, 'QR code');

    final pending = FinalizedInvoice.fromXml(
      invoiceXml,
    ).beginSigningAt(Certificate.fromDer(certificateDer), signingTime);
    _check(pending.prehash.length == 32, 'prehash length');
    final external = pending.finishDer(base64.decode(signed.signature));
    _check(external.xml == signed.xml, 'external signing matches software');

    // Creating a client sets up the native TLS stack. Nothing is sent.
    final client = ZatcaClient(Environment.nonProduction);
    final request = timed(
      'prepare',
      () => client.prepareReportSimplifiedInvoice(
        signed,
        ProductionCsid(
          environment: Environment.nonProduction,
          binarySecurityToken: 'token',
          secret: 'secret',
        ),
      ),
    );
    _check(request.body.isNotEmpty, 'prepared request');
    request.dispose();
    client.dispose();

    for (final step in ['validate_first', 'validate_again']) {
      final report = timed(
        step,
        () => Xml.validateZatca(signed.xml, previousInvoiceHash: _previousHash),
      );
      _check(report.isComplete && report.isValid, 'ZATCA validation');
    }
    final invalid = Xml.validateZatca('<wrong/>');
    _check(
      invalid.stages.first.findings.first.code == 'XSD_INVALID',
      'finding',
    );

    var rejected = false;
    try {
      Certificate.fromDer([1, 2, 3]);
    } on InvalidInputException {
      rejected = true;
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
  } on FatooraException catch (error) {
    throw StateError('native error ${error.code}: $error');
  }
  return timings.join(' ');
}
