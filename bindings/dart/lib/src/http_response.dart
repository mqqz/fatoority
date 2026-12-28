part of 'facade.dart';

/// An HTTP response before it is decoded: as it arrived from [ZatcaClient.send], or
/// your own.
///
/// To decode it again later, store its [status], [body], [isComplete],
/// [exceededLimit] and [retryAfter], with the operation of the request. For
/// credentials, store the environment and what you asked for instead. The body can have an invoice, or the token
/// and secret of new credentials, so protect it and keep it out of your logs.
final class ZatcaHttpResponse {
  /// A response that you received with your own HTTP code or stored, or for a
  /// test.
  ///
  /// Pass it to [PreparedRequest.decodeResponse], or to `decodeResponse` of
  /// [ValidationResponse], [ComplianceCsid], [ProductionCsid] or [RenewalOutcome].
  /// With its [headers], an exception has
  /// [FatooraException.retryAfter], which [PreparedRequest.decode] cannot know.
  /// Set [isComplete] to false if part of the body is missing, because the
  /// connection broke, for example. Set [exceededLimit], in bytes, if the body was
  /// not read to the end because it is larger: the [exceededLimit] of a response
  /// that you stored. The response is not complete then.
  factory ZatcaHttpResponse({
    required int status,
    required Map<String, String> headers,
    required List<int> body,
    bool isComplete = true,
    int? exceededLimit,
  }) => ZatcaHttpResponse._(
    _unsigned(status, 0xFFFF, 'status'),
    Map.unmodifiable({
      for (final MapEntry(:key, :value) in headers.entries)
        key.toLowerCase(): value,
    }),
    body is Uint8List ? body : Uint8List.fromList(_bytes(body)),
    isCut: !isComplete,
    exceededLimit: switch (exceededLimit) {
      final limit? => _unsigned(limit, 0xFFFFFFFF, 'exceededLimit'),
      null => null,
    },
  );

  ZatcaHttpResponse._(
    this.status,
    this.headers,
    this.body, {
    NetworkException? failure,
    int? exceededLimit,
    bool isCut = false,
  }) : _failure = failure,
       exceededLimit = exceededLimit,
       isComplete = !isCut && failure == null && exceededLimit == null;

  /// The HTTP status.
  final int status;

  /// The headers. Names are in lower case, and a repeated header is one value with
  /// commas.
  final Map<String, String> headers;

  /// The exact bytes of the body, or those that arrived if it is not complete.
  final Uint8List body;

  /// Why the rest of the body is missing, if reading it failed.
  final NetworkException? _failure;

  /// The limit in bytes, if the body was not read to the end because it is
  /// larger, or null: for a complete body and for one that broke off.
  ///
  /// The two give different exceptions. A body that broke off can be asked for
  /// again, and one above the limit comes again until you raise the limit. So
  /// store this with an incomplete response.
  final int? exceededLimit;

  /// Whether the whole body was read.
  ///
  /// It is not if the connection broke, the request timed out or the body is
  /// larger than the limit. If you store an incomplete response, store this and
  /// [exceededLimit] too.
  final bool isComplete;

  /// How long the server asks you to wait, from the `Retry-After` header, or null
  /// when it does not say.
  Duration? get retryAfter =>
      switch (_lend((native) => native.retryAfterSeconds(), const [])) {
        final seconds? => Duration(seconds: seconds),
        null => null,
      };

  /// Runs [action] with a temporary native copy that has [body].
  T _lend<T>(
    T Function(raw.HttpResponse native) action,
    List<int> body,
  ) => _native(() {
    final headers = jsonEncode([
      for (final MapEntry(:key, :value) in this.headers.entries) [key, value],
    ]);
    final native = switch (exceededLimit) {
      final limit? => raw.HttpResponse.tooLarge(status, headers, body, limit),
      null when !isComplete => raw.HttpResponse.interrupted(
        status,
        headers,
        body,
        _failure == null ? 'the body is incomplete' : '',
      ),
      null => raw.HttpResponse.received(status, headers, body),
    };
    return _copy(native, native.dispose, action);
  });

  T _decode<T>(T Function(raw.HttpResponse native) decode) {
    try {
      return _lend(decode, body);
    } on NetworkException catch (error) {
      // The status alone was not enough, so say why the body is missing. But only
      // the library knows what the status says about the invoice.
      if (_failure case final failure?) {
        // Nor that the request had an OTP, which cannot be sent again.
        final lost = error.details['type'] == 'api_credentials_response_lost';
        throw NetworkException(
          failure.message,
          details: lost
              ? {...error.details, 'message': failure.details['message']}
              : {
                  ...failure.details,
                  'resend_to_confirm': error.shouldResendToConfirm,
                },
        );
      }
      rethrow;
    }
  }
}
