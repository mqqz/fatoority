part of 'facade.dart';

/// An HTTP response as it arrived, from [ZatcaClient.send].
///
/// Store its [status] and [body], with the operation or environment of the
/// request, to decode it again later. The body can have an invoice, or the token
/// and secret of new credentials, so protect it and keep it out of your logs.
final class ZatcaHttpResponse {
  ZatcaHttpResponse._(this.status, this.headers, this.body, [this._failure]);

  /// The HTTP status.
  final int status;

  /// The headers. Names are in lower case, and a repeated header is one value with
  /// commas.
  final Map<String, String> headers;

  /// The exact bytes of the body, or those that arrived if it is not complete.
  final Uint8List body;

  /// Why the rest of the body is missing.
  final NetworkException? _failure;

  /// Whether the whole body was read.
  ///
  /// It is not if the connection broke, the request timed out or the body is
  /// larger than the limit. Do not store an incomplete response as ZATCA's answer.
  bool get isComplete => _failure == null;

  /// How long the server asks you to wait, from the `Retry-After` header, or null
  /// when it does not say.
  Duration? get retryAfter =>
      switch (_lend((native) => native.retryAfterSeconds(), const [])) {
        final seconds? => Duration(seconds: seconds),
        null => null,
      };

  /// Runs [action] with a temporary native copy that has [body].
  T _lend<T>(T Function(raw.HttpResponse native) action, List<int> body) =>
      _native(() {
        final headers = jsonEncode([
          for (final MapEntry(:key, :value) in this.headers.entries)
            [key, value],
        ]);
        final native = _failure == null
            ? raw.HttpResponse.received(status, headers, body)
            : raw.HttpResponse.interrupted(status, headers, body, '');
        return _copy(native, native.dispose, action);
      });

  T _decode<T>(T Function(raw.HttpResponse native) decode) {
    try {
      return _lend(decode, body);
    } on NetworkException {
      // The status alone was not enough, so say why the body is missing.
      throw _failure!;
    }
  }
}
