part of 'facade.dart';

/// Operations on invoice XML text.
abstract final class Xml {
  /// Calculates the invoice hash of [xml], signed or not, in Base64.
  ///
  /// The next invoice needs it as its previous invoice hash. It is not a
  /// checksum of the text: the signature and the QR code are left out. This does
  /// not check the signature or the hash inside the invoice;
  /// [SignedInvoice.fromXml] does.
  static String computeInvoiceHash(String xml) =>
      _native(() => raw.Xml.computeInvoiceHash(_text(xml)));

  // COMPAT(1.0): callers of 0.8 use `Xml.hash`; remove it.
  /// The former name of [computeInvoiceHash].
  @Deprecated('Renamed to computeInvoiceHash')
  static String hash(String xml) => computeInvoiceHash(xml);

  /// Checks [xml] against the UBL schema.
  ///
  /// Throws a [ValidationException] if it does not match. [validateZatca] also
  /// checks the business rules, signature and QR code.
  static void validate(String xml) =>
      _native(() => raw.Xml.validate(_text(xml)));

  /// [validate] on a background isolate, so the calling isolate stays free.
  static Future<void> validateAsync(String xml) =>
      _inBackground(_validate, xml);

  /// Runs ZATCA's validation rules locally and reports every finding.
  ///
  /// A rejected invoice does not throw; check [ZatcaValidationReport.isValid].
  /// Without [previousInvoiceHash], the stage that needs it reports
  /// [ZatcaStageStatus.contextRequired] and the report is incomplete.
  /// [evaluatedAt] is the time used by time-dependent rules, now by default.
  ///
  /// The first call also loads the rules, so it takes longer than later ones.
  /// In a user interface, prefer [validateZatcaAsync].
  static ZatcaValidationReport validateZatca(
    String xml, {
    String? previousInvoiceHash,
    DateTime? evaluatedAt,
  }) => _validateZatca((
    xml: xml,
    previousInvoiceHash: previousInvoiceHash,
    evaluatedAt: evaluatedAt,
  ));

  /// [validateZatca] on a background isolate, so the calling isolate stays free.
  static Future<ZatcaValidationReport> validateZatcaAsync(
    String xml, {
    String? previousInvoiceHash,
    DateTime? evaluatedAt,
  }) => _inBackground(_validateZatca, (
    xml: xml,
    previousInvoiceHash: previousInvoiceHash,
    evaluatedAt: evaluatedAt,
  ));

  /// Prepares invoice XML for a key held elsewhere, such as an HSM or KMS.
  ///
  /// To sign with a key in memory, use [InvoiceSigner.signXml].
  static PendingXmlSignature beginSigning(
    String xml,
    Certificate certificate,
  ) => PendingXmlSignature._(
    _native(() => raw.Xml.beginSigning(_text(xml), certificate._raw)),
  );

  /// [beginSigning] at a time that you give instead of the time of the system clock,
  /// for an application that decides with another clock, such as its database, and for
  /// tests.
  ///
  /// The certificate must be valid at [signingTime], and it is the signing time in the
  /// invoice, which states it in UTC and whole seconds.
  static PendingXmlSignature beginSigningAt(
    String xml,
    Certificate certificate,
    DateTime signingTime,
  ) => PendingXmlSignature._(
    _native(
      () => raw.Xml.beginSigningAt(
        _text(xml),
        certificate._raw,
        _timestamp(signingTime),
      ),
    ),
  );
}

typedef _ZatcaInput = ({
  String xml,
  String? previousInvoiceHash,
  DateTime? evaluatedAt,
});

void _validate(String xml) => Xml.validate(xml);

ZatcaValidationReport _validateZatca(_ZatcaInput input) {
  final options = jsonEncode({
    if (input.previousInvoiceHash case final hash?)
      'previous_invoice_hash': _text(hash),
    if (input.evaluatedAt case final time?)
      'evaluated_at': time.toUtc().toIso8601String(),
  });
  return ZatcaValidationReport._from(
    _native(() => raw.Xml.validateZatca(_text(input.xml), options)),
  );
}

/// Runs [action] in a short-lived isolate. Native objects cannot cross
/// isolates, so [input] and the result must be plain data.
Future<R> _inBackground<T, R>(R Function(T) action, T input) =>
    Isolate.run(() => action(input));
