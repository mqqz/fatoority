part of 'facade.dart';

/// What ZATCA returned for [ZatcaClient.renewCsid].
///
/// Switch over it: it is either [ComplianceRequired] or [Renewed]. Keep the
/// current production credentials until you have the new ones.
sealed class RenewalOutcome {
  const RenewalOutcome._();

  static RenewalOutcome _from(raw.RenewalOutcome native) =>
      _copy(native, native.dispose, (native) {
        final compliance = native.complianceCsid();
        return compliance == null
            ? Renewed(ProductionCsid._(native.productionCsid()!))
            : ComplianceRequired(ComplianceCsid._(compliance));
      });
}

/// The new certificate must pass the compliance checks first.
///
/// Send sample invoices with [credentials], then exchange them through
/// [ZatcaClient.requestProductionCsid].
final class ComplianceRequired extends RenewalOutcome {
  /// Creates an outcome, for example in a test.
  const ComplianceRequired(this.credentials) : super._();

  /// The credentials for the compliance checks. They cannot report or clear
  /// invoices.
  final ComplianceCsid credentials;
}

/// The renewal is complete.
final class Renewed extends RenewalOutcome {
  /// Creates an outcome, for example in a test.
  const Renewed(this.credentials) : super._();

  /// The new production credentials, ready to use.
  final ProductionCsid credentials;
}
