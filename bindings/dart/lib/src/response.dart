part of 'facade.dart';

/// ZATCA's answer to a compliance check, reporting or clearance request.
///
/// A response is returned whether or not ZATCA accepted the invoice. Check
/// [outcome] or call [ensureAccepted].
final class ValidationResponse {
  ValidationResponse._(raw.ValidationResponse native)
    : httpStatus = native.httpStatus(),
      outcome = InvoiceOutcome.values[native.outcome().index],
      validationResults = ValidationResults._from(native.validationResults()),
      reportingStatus = switch (native.reportingStatus()) {
        final value? => ReportingStatus.values[value.index],
        null => null,
      },
      reportingStatusRaw = native.reportingStatusRaw(),
      clearanceStatus = switch (native.clearanceStatus()) {
        final value? => ClearanceStatus.values[value.index],
        null => null,
      },
      clearanceStatusRaw = native.clearanceStatusRaw(),
      qrSellerStatus = native.qrSellerStatus(),
      qrBuyerStatus = native.qrBuyerStatus(),
      clearedInvoiceBase64 = native.clearedInvoiceBase64(),
      _clearedInvoiceXml = native.clearedInvoiceXmlPresent()
          ? _attempt(native.clearedInvoiceXml)
          : null,
      _accepted = _attempt(native.ensureAccepted);

  static ValidationResponse _from(raw.ValidationResponse native) =>
      _copy(native, native.dispose, ValidationResponse._);

  /// The HTTP status of the response.
  final int? httpStatus;

  /// Whether ZATCA accepted the invoice.
  final InvoiceOutcome outcome;

  /// Messages from ZATCA's checks.
  final ValidationResults validationResults;

  /// The parsed `reportingStatus`, or null when the response has none.
  final ReportingStatus? reportingStatus;

  /// The `reportingStatus` exactly as ZATCA sent it, or null when absent.
  final String? reportingStatusRaw;

  /// The parsed `clearanceStatus`, or null when the response has none.
  final ClearanceStatus? clearanceStatus;

  /// The `clearanceStatus` exactly as ZATCA sent it, or null when absent.
  final String? clearanceStatusRaw;

  /// The `qrSellertStatus` value, or null when absent.
  final String? qrSellerStatus;

  /// The `qrBuyertStatus` value, or null when absent.
  final String? qrBuyerStatus;

  /// The cleared invoice exactly as ZATCA sent it, or null when absent.
  final String? clearedInvoiceBase64;

  final Object? _clearedInvoiceXml;
  final Object? _accepted;

  /// The decoded cleared invoice, or null when the response has none.
  ///
  /// Throws a [ParseException] when the content is not Base64-encoded text.
  String? get clearedInvoiceXml => switch (_clearedInvoiceXml) {
    final FatooraException error => throw error,
    final value => value as String?,
  };

  /// Throws an [ApiException] unless ZATCA accepted the invoice.
  void ensureAccepted() {
    if (_accepted case final FatooraException error) throw error;
  }
}

/// The result of [action], or its exception, to be thrown when it is read.
Object? _attempt(Object? Function() action) {
  try {
    return _native(action);
  } on FatooraException catch (error) {
    return error;
  }
}
