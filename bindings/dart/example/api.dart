// Onboards a device and submits invoices to ZATCA.
import 'package:fatoority/fatoority.dart';

// --8<-- [start:onboard]
Future<ProductionCsid> onboard(
  ZatcaClient client,
  Csr csr,
  String otp,
  Iterable<SignedInvoice> complianceInvoices,
) async {
  final compliance = await client.requestComplianceCsid(csr, otp);
  for (final invoice in complianceInvoices) {
    final response = await client.checkInvoiceCompliance(invoice, compliance);
    response.ensureAccepted();
  }
  return client.requestProductionCsid(compliance);
}
// --8<-- [end:onboard]

// --8<-- [start:report]
/// Returns whether the invoice is settled. If not, send the same signed XML
/// again later. Never sign it again: ZATCA recognizes a repeat by its hash.
Future<bool> reportInvoice(
  ZatcaClient client,
  SignedInvoice invoice,
  ProductionCsid credentials,
) async {
  try {
    final response = await client.reportSimplifiedInvoice(
      invoice,
      credentials,
      ClearanceMode.disabled,
    );
    for (final warning in response.validationResults.warnings) {
      print('${warning.code}: ${warning.message}');
    }
    response.ensureAccepted();
    return true;
  } on FatooraException catch (error) {
    if (error.isTransient) return false;
    rethrow;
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
  final response = await client.clearStandardInvoice(
    invoice,
    credentials,
    ClearanceMode.enabled,
  );
  response.ensureAccepted();
  return response.clearedInvoiceXml ?? invoice.xml;
}
// --8<-- [end:clear]

Future<void> main(List<String> args) async {
  final [signedXml, token, secret] = args;
  // --8<-- [start:client]
  final client = ZatcaClient(
    Environment.nonProduction,
    timeout: const Duration(seconds: 30),
  );
  // --8<-- [end:client]
  final settled = await reportInvoice(
    client,
    SignedInvoice.fromXml(signedXml),
    ProductionCsid(
      environment: Environment.nonProduction,
      binarySecurityToken: token,
      secret: secret,
    ),
  );
  print(settled ? 'Reported' : 'Try again later');
  client.dispose();
}
