// Onboards a device and submits invoices to ZATCA.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

// --8<-- [start:onboard]
Future<ProductionCsid> onboard(
  ZatcaClient client,
  Csr csr,
  SigningKey key,
  String otp,
  Iterable<FinalizedInvoice> samples,
) async {
  final compliance = await client.requestComplianceCsid(csr, otp);
  final signer = InvoiceSigner(compliance.certificate(), key);
  for (final sample in samples) {
    final response = await client.checkInvoiceCompliance(
      signer.sign(sample),
      compliance,
    );
    response.ensureAccepted();
  }
  return client.requestProductionCsid(compliance);
}
// --8<-- [end:onboard]

// --8<-- [start:signer]
/// Signs real invoices with the certificate in the final credentials.
InvoiceSigner createSigner(ProductionCsid credentials, SigningKey key) {
  final certificate = credentials.certificate();
  print('Renew before ${certificate.notAfter}');
  return InvoiceSigner(certificate, key);
}
// --8<-- [end:signer]

// --8<-- [start:report]
/// Returns whether the invoice is settled. If not, send the same signed XML
/// again later. Never sign it again: ZATCA recognizes a repeat by its hash.
Future<bool> reportInvoice(
  ZatcaClient client,
  SignedInvoice invoice,
  ProductionCsid credentials,
) async {
  try {
    final response = await client.reportSimplifiedInvoice(invoice, credentials);
    for (final warning in response.validationResults.warnings) {
      print('${warning.code}: ${warning.message}');
    }
    response.ensureAccepted();
    return true;
  } on FatooraException catch (error) {
    if (!error.isTransient) rethrow;
    stderr.writeln(error.message);
    return false;
  }
}
// --8<-- [end:report]

// --8<-- [start:clear]
/// Returns the cleared XML, which is the invoice to give the buyer.
Future<String> clearInvoice(
  ZatcaClient client,
  SignedInvoice invoice,
  ProductionCsid credentials,
) async {
  final response = await client.clearStandardInvoice(invoice, credentials);
  response.ensureAccepted();
  final cleared = response.clearedInvoiceXml;
  if (cleared == null) {
    throw StateError(
      'ZATCA returned no cleared invoice: use the one stored the first time',
    );
  }
  return cleared;
}
// --8<-- [end:clear]

Future<void> main() async {
  final token = Platform.environment['ZATCA_TOKEN'];
  final secret = Platform.environment['ZATCA_SECRET'];
  if (token == null || secret == null) {
    stderr.writeln('Set ZATCA_TOKEN and ZATCA_SECRET first');
    exitCode = 1;
    return;
  }
  const environment = Environment.nonProduction; // Credentials must match.
  final invoice = SignedInvoice.fromXml(File('signed.xml').readAsStringSync());
  // --8<-- [start:client]
  final client = ZatcaClient(environment, timeout: const Duration(seconds: 30));
  // --8<-- [end:client]
  try {
    final settled = await reportInvoice(
      client,
      invoice,
      ProductionCsid(
        environment: environment,
        binarySecurityToken: token,
        secret: secret,
      ),
    );
    print(settled ? 'Invoice reporting accepted' : 'Try again later');
  } finally {
    client.dispose();
    invoice.dispose();
  }
}
