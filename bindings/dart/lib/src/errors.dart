part of 'facade.dart';

/// Category of a library failure.
enum ErrorKind {
  /// A caller-supplied value is malformed or out of range.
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

  /// An internal invariant or client state error.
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
    ErrorKind.parse => ParseException(message, details: details),
    ErrorKind.xml => XmlException(message, details: details),
    ErrorKind.crypto => CryptoException(message, details: details),
    ErrorKind.io => IoException(message, details: details),
    ErrorKind.network => NetworkException(message, details: details),
    ErrorKind.unauthorized => UnauthorizedException(message, details: details),
    ErrorKind.internal => InternalException(message, details: details),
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

  /// Whether the failure may clear on its own: a transport failure, an unread
  /// response, HTTP 429 or HTTP 5xx.
  ///
  /// ZATCA may already have accepted a submission that failed this way. Resend
  /// the same signed XML, never a newly signed copy: ZATCA recognizes the
  /// repeated hash and answers with [InvoiceOutcome.duplicate].
  bool get isTransient => details['transient'] == true;

  String get _name => 'FatooraException';

  @override
  String toString() => '$_name: $message';
}

/// A caller-supplied value is malformed or out of range.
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

  /// Every finding, errors and warnings: those of the report, then those of the
  /// checks that it does not cover.
  final List<ZatcaFinding> findings;

  /// The report of the ZATCA profile. It can be valid, if only one of the other
  /// checks found an error.
  final ZatcaValidationReport report;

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

/// An internal invariant or client state error.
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
