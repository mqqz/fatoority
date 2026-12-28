part of 'facade.dart';

/// ZATCA's answer to a compliance check, reporting or clearance request.
///
/// A response is returned whether or not ZATCA accepted the invoice. Check
/// [outcome] or call [ensureAccepted].
final class ValidationResponse {
  ValidationResponse._(
    raw.ValidationResponse native,
    this._operation,
    this._body,
  ) : httpStatus = native.httpStatus(),
      outcome = InvoiceOutcome.values[native.outcome().index],
      shouldResendToConfirm = native.shouldResendToConfirm(),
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

  /// Decodes the response to [operation] from its HTTP [status] and [body], for
  /// example one stored before a restart.
  ///
  /// The result is the same as from the client or the prepared request. A status
  /// or operation inside the body is ignored. The body has to be complete: for one
  /// that broke off, use [ValidationResponse.decodeHttpResponse].
  ///
  /// Throws the [FatooraException] that describes an unsuccessful response.
  factory ValidationResponse.decodeResponse(
    InvoiceOperation operation,
    int status,
    List<int> body,
  ) => _native(
    () => ValidationResponse._from(
      raw.ValidationResponse.decodeResponse(
        raw.InvoiceOperation.values[operation.index],
        _unsigned(status, 0xFFFF, 'status'),
        _bytes(body),
      ),
      operation,
      body,
    ),
  );

  /// Decodes the [response] to [operation], also if its body is not complete, by
  /// the same rules as [PreparedRequest.decodeResponse].
  ///
  /// An incomplete response is never accepted and never a duplicate.
  ///
  /// Throws a [NetworkException] if the body matters and is not complete. For other
  /// statuses, such as HTTP 503, the exception is that of the status.
  factory ValidationResponse.decodeHttpResponse(
    InvoiceOperation operation,
    ZatcaHttpResponse response,
  ) => response._decode(
    (native) => ValidationResponse._from(
      raw.ValidationResponse.decodeHttpResponse(
        raw.InvoiceOperation.values[operation.index],
        native,
      ),
      operation,
      response.body,
    ),
  );

  /// Copies [native], which was decoded from the [body] that answers [operation].
  static ValidationResponse _from(
    raw.ValidationResponse native,
    InvoiceOperation operation,
    List<int> body,
  ) => _copy(
    native,
    native.dispose,
    (native) =>
        ValidationResponse._(native, operation, Uint8List.fromList(body)),
  );

  // Decoded again for [matchClearedInvoice]. A native object could not be sent to
  // another isolate.
  final InvoiceOperation _operation;
  final Uint8List _body;

  /// The HTTP status of the response.
  final int? httpStatus;

  /// Whether ZATCA accepted the invoice.
  final InvoiceOutcome outcome;

  /// Whether ZATCA may have the reported or cleared invoice, and sending the same
  /// signed XML again is the way to find out: the [outcome] is unknown.
  ///
  /// If the second answer is the same, look into it yourself. ZATCA only
  /// recognises a duplicate for 24 hours. It is false for a compliance check, which
  /// neither reports nor clears the invoice. The library never sends anything again
  /// on its own. For a request without a response, see
  /// [FatooraException.shouldResendToConfirm].
  final bool shouldResendToConfirm;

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

  /// The cleared invoice, after checking that ZATCA accepted it and that it is the
  /// [submitted] one.
  ///
  /// Null means that ZATCA accepted the invoice and did not return it. Look for the
  /// cleared invoice in an earlier response, and do not give the buyer the XML that
  /// you submitted.
  ///
  /// The invoice must have the same UUID and invoice hash, a new signature, and a QR
  /// code that belongs to both. A duplicate works too. See
  /// [ClearedInvoice.verifySignature] for the new signature.
  ///
  /// Throws an [ApiException] unless ZATCA accepted the invoice. Any other error has
  /// the details type `api_cleared_invoice`, and does not mean that ZATCA rejected the
  /// invoice.
  ClearedInvoice? matchClearedInvoice(SignedInvoice submitted) => _native(() {
    final response = raw.ValidationResponse.decodeResponse(
      raw.InvoiceOperation.values[_operation.index],
      httpStatus!,
      _body,
    );
    return _copy(response, response.dispose, (response) {
      final cleared = response.matchClearedInvoice(submitted._raw);
      return cleared == null ? null : ClearedInvoice._(cleared);
    });
  });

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
