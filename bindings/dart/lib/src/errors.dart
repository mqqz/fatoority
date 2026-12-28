part of 'facade.dart';

/// Category of a library failure.
enum ErrorKind {
  /// A caller-supplied value is malformed, out of range or does not fit the client.
  invalidInput(1),

  /// Input is well-formed but breaks invoice, CSR or schema rules.
  validation(2),

  /// Structured input, such as a properties file or an API response, could not be parsed.
  parse(3),

  /// XML could not be serialized, parsed or processed.
  xml(4),

  /// Key handling, signing, hashing or certificate processing failed.
  crypto(5),

  /// A file or other I/O operation failed.
  io(6),

  /// The HTTP request or response transport failed.
  network(7),

  /// The ZATCA API rejected the supplied credentials.
  unauthorized(8),

  /// An internal invariant error.
  internal(9),

  /// The ZATCA API returned an error or did not accept the invoice.
  api(10);

  const ErrorKind(this.code);

  /// Stable numeric code, shared with the library's other language bindings.
  final int code;

  /// The kind for [code], or null when this version does not know it.
  static ErrorKind? fromCode(int code) =>
      values.where((kind) => kind.code == code).firstOrNull;
}

/// Base class of every exception the library throws for a failed operation.
///
/// Failures with a known [kind] are thrown as the matching subclass, such as
/// [InvalidInputException] or [NetworkException]. It holds plain data, so it
/// needs no cleanup and can be sent between isolates.
class FatooraException implements Exception {
  /// Creates an exception without choosing a subclass; see [FatooraException.fromCode].
  FatooraException(
    this.code,
    this.message, {
    Map<String, Object?> details = const {},
  }) : details = Map.unmodifiable(details);

  /// Creates the subclass that matches [code], or a plain [FatooraException]
  /// for an unknown code.
  factory FatooraException.fromCode(
    int code,
    String message, {
    Map<String, Object?> details = const {},
  }) => switch (ErrorKind.fromCode(code)) {
    ErrorKind.invalidInput => InvalidInputException(message, details: details),
    ErrorKind.validation => ValidationException(message, details: details),
    ErrorKind.parse when details['type'] == 'api_cleared_invoice' =>
      ClearedInvoiceException(message, details: details),
    ErrorKind.parse => ParseException(message, details: details),
    ErrorKind.xml => XmlException(message, details: details),
    ErrorKind.crypto => CryptoException(message, details: details),
    ErrorKind.io => IoException(message, details: details),
    ErrorKind.network => NetworkException(message, details: details),
    ErrorKind.unauthorized => UnauthorizedException(message, details: details),
    ErrorKind.internal => InternalException(message, details: details),
    ErrorKind.api when details['type'] == 'api_clearance_disabled' =>
      ClearanceDisabledException(message, details: details),
    ErrorKind.api => ApiException(message, details: details),
    null => FatooraException(code, message, details: details),
  };

  /// Stable numeric code; see [ErrorKind.code].
  final int code;

  /// Human-readable text; the wording is not a stable API.
  final String message;

  /// Structured details, such as validation findings or an API response.
  final Map<String, Object?> details;

  /// The category, or null when this version does not know [code].
  ErrorKind? get kind => ErrorKind.fromCode(code);

  /// The HTTP status of the response, or null when none arrived.
  int? get httpStatus => switch (details['http_status']) {
    final int status => status,
    _ => null,
  };

  /// Whether the same request may succeed later without a change: a failed or
  /// broken connection, a timeout, HTTP 429 or HTTP 5xx.
  ///
  /// It does not say what happened to this request. Unless [isUnsent] is true,
  /// ZATCA may already have accepted the invoice. Resend the same signed XML:
  /// ZATCA recognizes the repeated hash and answers with
  /// [InvoiceOutcome.duplicate]. A copy that you sign again has the same hash,
  /// but it is not the document that ZATCA may have.
  ///
  /// It is false if a request with an OTP, for first credentials or a renewal,
  /// got no complete answer (the details type `api_credentials_response_lost`).
  /// ZATCA takes an OTP once, so get a new one.
  bool get isTransient => details['transient'] == true;

  /// Whether the request certainly never left, because it could not be prepared.
  /// An error that is not from a request, such as one from loading an invoice, is
  /// false.
  ///
  /// False does not mean that ZATCA received it. If [httpStatus] is null too,
  /// nobody knows. The Dart HTTP client does not say whether a failed request had
  /// a connection, so such a failure is false here.
  bool get isUnsent => details['unsent'] == true;

  /// Whether ZATCA may have the invoice of this request, and sending the same
  /// signed XML again is the way to find out: no answer arrived, it was HTTP 429
  /// or 5xx, or it was successful but broke off, is too large, cannot be read, or
  /// does not clearly say what ZATCA decided. If it is too large, raise
  /// `maxResponseBytes` first.
  ///
  /// False does not mean that the outcome is known, or that there is nothing to
  /// send. A request that [isUnsent] has nothing to confirm: send it later if it
  /// [isTransient]. A standard invoice that was reported with HTTP 409 may be
  /// reported already, but sending it again does not settle that.
  ///
  /// Only ask about the exception of a report or a clearance. ZATCA only
  /// recognises a duplicate for 24 hours. The library never sends anything again
  /// on its own.
  bool get shouldResendToConfirm => details['resend_to_confirm'] == true;

  /// What ZATCA decided about the invoice, if this exception is an answer of
  /// ZATCA that could be read: the same value as [ValidationResponse.outcome].
  ///
  /// A rejection with HTTP 400 is an exception with the outcome
  /// [InvoiceOutcome.rejected], and one with HTTP 200 is a response with that
  /// outcome, so ask both in the same way. [InvoiceOutcome.unknown] means that
  /// ZATCA answered and did not clearly say what it decided.
  ///
  /// Null means that there is no answer to read: nothing arrived, it broke off,
  /// or it had another error status than 400, whatever its body says. See
  /// [shouldResendToConfirm] and [isTransient] then.
  InvoiceOutcome? get outcome => switch (details['outcome']) {
    final String name => InvoiceOutcome.values.asNameMap()[name],
    _ => null,
  };

  /// How long the server asked to wait, from the `Retry-After` header, or null.
  Duration? get retryAfter => switch (details['retry_after_seconds']) {
    final int seconds => Duration(seconds: seconds),
    _ => null,
  };

  String get _name => 'FatooraException';

  @override
  String toString() => '$_name: $message';
}

/// A caller-supplied value is malformed, out of range or does not fit the client.
class InvalidInputException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.invalidInput].
  InvalidInputException(String message, {super.details})
    : super(ErrorKind.invalidInput.code, message);

  @override
  String get _name => 'InvalidInputException';
}

/// Input is well-formed but breaks invoice, CSR or schema rules.
class ValidationException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.validation].
  ValidationException(String message, {super.details})
    : super(ErrorKind.validation.code, message);

  @override
  String get _name => 'ValidationException';
}

/// A signed invoice did not pass [SignedInvoice.validateForIssuance].
class IssuanceValidationException extends ValidationException {
  IssuanceValidationException._(
    super.message, {
    required this.findings,
    required this.report,
    super.details,
  });

  /// Every finding, errors and warnings: those of the profile report, then those
  /// of the checks that it does not cover.
  final List<ZatcaFinding> findings;

  /// The report of the whole run, with the outcome [IssuanceOutcome.rejected].
  /// Store this one: [IssuanceReport.profileReport] alone can be valid, if only
  /// the counter or the certificate is wrong.
  final IssuanceReport report;

  @override
  String get _name => 'IssuanceValidationException';
}

/// Structured input, such as a properties file or an API response, could not be parsed.
class ParseException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.parse].
  ParseException(String message, {super.details})
    : super(ErrorKind.parse.code, message);

  @override
  String get _name => 'ParseException';
}

/// The cleared invoice in a response is missing, unreadable or not the submitted
/// one, or its signature could not be verified.
///
/// It does not mean that ZATCA rejected the invoice, so do not issue the invoice
/// again. [ClearedInvoice.verifySignature] sends nothing, so its exception has no
/// [httpStatus].
class ClearedInvoiceException extends ParseException {
  /// Creates an exception of kind [ErrorKind.parse].
  ClearedInvoiceException(super.message, {super.details});

  /// What is wrong, such as `missing` or `invoice_hash_mismatch`. New reasons can
  /// appear in any version.
  String get reason => switch (details['reason']) {
    final String reason => reason,
    _ => '',
  };

  /// The field that differs, such as `seller`, if [reason] is `field_mismatch`,
  /// otherwise null.
  String? get field => switch (details['field']) {
    final String field => field,
    _ => null,
  };

  @override
  String get _name => 'ClearedInvoiceException';
}

/// XML could not be serialized, parsed or processed.
class XmlException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.xml].
  XmlException(String message, {super.details})
    : super(ErrorKind.xml.code, message);

  @override
  String get _name => 'XmlException';
}

/// Key handling, signing, hashing or certificate processing failed.
class CryptoException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.crypto].
  CryptoException(String message, {super.details})
    : super(ErrorKind.crypto.code, message);

  @override
  String get _name => 'CryptoException';
}

/// A file or other I/O operation failed.
class IoException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.io].
  IoException(String message, {super.details})
    : super(ErrorKind.io.code, message);

  @override
  String get _name => 'IoException';
}

/// The HTTP request or response transport failed.
class NetworkException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.network].
  NetworkException(String message, {super.details})
    : super(ErrorKind.network.code, message);

  @override
  String get _name => 'NetworkException';
}

/// The ZATCA API rejected the supplied credentials.
class UnauthorizedException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.unauthorized].
  UnauthorizedException(String message, {super.details})
    : super(ErrorKind.unauthorized.code, message);

  @override
  String get _name => 'UnauthorizedException';
}

/// An internal invariant error.
class InternalException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.internal].
  InternalException(String message, {super.details})
    : super(ErrorKind.internal.code, message);

  @override
  String get _name => 'InternalException';
}

/// The ZATCA API returned an error or did not accept the invoice.
class ApiException extends FatooraException {
  /// Creates an exception of kind [ErrorKind.api].
  ApiException(String message, {super.details})
    : super(ErrorKind.api.code, message);

  @override
  String get _name => 'ApiException';
}

/// ZATCA answered a clearance request with HTTP 303 and its message that clearance
/// is disabled.
///
/// The invoice is neither cleared nor reported. Pass the same signed invoice to
/// [ZatcaClient.reportStandardInvoice]; the client never does that on its own. Any
/// other HTTP 303 is an [ApiException]. Only the English message is recognised, so
/// do not ask for Arabic messages when you clear.
class ClearanceDisabledException extends ApiException {
  /// Creates an exception of kind [ErrorKind.api].
  ClearanceDisabledException(super.message, {super.details});

  @override
  String get _name => 'ClearanceDisabledException';
}
