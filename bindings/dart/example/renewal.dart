// Renews a device's production credentials.
import 'package:fatoority/fatoority.dart';

// --8<-- [start:renew]
/// Returns the new credentials. Keep using [current] until then.
Future<ProductionCsid> renew(
  ZatcaClient client,
  ProductionCsid current,
  Csr csr,
  String otp,
  Iterable<SignedInvoice> Function(ComplianceCsid compliance) signSamples,
) async {
  switch (await client.renewCsid(current, csr, otp)) {
    case Renewed(:final credentials):
      return credentials;
    case ComplianceRequired(credentials: final compliance):
      for (final invoice in signSamples(compliance)) {
        final response = await client.checkInvoiceCompliance(
          invoice,
          compliance,
        );
        response.ensureAccepted();
      }
      return client.requestProductionCsid(compliance);
  }
}
// --8<-- [end:renew]
