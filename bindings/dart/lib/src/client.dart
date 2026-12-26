part of 'facade.dart';

/// Sends requests to the ZATCA API.
///
/// Requests are never retried and redirects are not followed. A failed request
/// throws a [NetworkException], [UnauthorizedException], [ApiException] or
/// [ParseException]. After a timeout or a lost connection, ZATCA may still have
/// processed the request; see [FatooraException.isTransient].
///
/// Arguments are read before a method returns its future, so they can be
/// disposed while the request is running.
final class ZatcaClient {
  /// Creates a client for [environment].
  ///
  /// [timeout] limits each whole request, from connecting until the response is
  /// read. It is rounded up to whole milliseconds. There is no limit without it.
  ///
  /// Pass [httpClient] to control proxies, certificates or logging. [dispose]
  /// does not close it, and it should not retry or log request headers, which
  /// contain credentials.
  factory ZatcaClient(
    Environment environment, {
    Duration? timeout,
    http.Client? httpClient,
  }) {
    final limit = _checkedTimeout(timeout);
    final config = _native(
      () => raw.Config.new_(raw.Environment.values[environment.index]),
    );
    return ZatcaClient._(
      _copy(config, config.dispose, raw.ZatcaClient.new_),
      environment,
      limit,
      httpClient ?? _createHttpClient(limit),
      httpClient == null,
    );
  }

  ZatcaClient._(
    this._raw,
    this.environment,
    this.timeout,
    this._http,
    this._ownsHttp,
  );

  final raw.ZatcaClient _raw;
  final http.Client _http;
  final bool _ownsHttp;
  final _running = <_Exchange>{};

  /// The ZATCA environment requests are sent to.
  final Environment environment;

  /// The limit for each whole request, or null for none.
  final Duration? timeout;

  static http.Client _createHttpClient(Duration? timeout) => IOClient(
    HttpClient()
      ..connectionTimeout = timeout
      ..userAgent = null,
  );

  /// Requests a compliance CSID for [csr] with a one-time password from the
  /// Fatoora portal.
  Future<ComplianceCsid> requestComplianceCsid(Csr csr, String otp) async =>
      _send(prepareRequestComplianceCsid(csr, otp));

  /// Exchanges a compliance CSID for a production CSID.
  Future<ProductionCsid> requestProductionCsid(
    ComplianceCsid credentials,
  ) async => _send(prepareRequestProductionCsid(credentials));

  /// Renews a production CSID with a new [csr] and one-time password.
  ///
  /// ZATCA normally returns a compliance CSID, which must pass the compliance
  /// checks first: see [RenewalOutcome]. Keep [credentials] until you have the
  /// new production CSID.
  Future<RenewalOutcome> renewCsid(
    ProductionCsid credentials,
    Csr csr,
    String otp, {
    String? acceptLanguage,
  }) async => _send(
    prepareRenewCsid(credentials, csr, otp, acceptLanguage: acceptLanguage),
  );

  /// Submits an invoice to the compliance check that precedes a production CSID.
  Future<ValidationResponse> checkInvoiceCompliance(
    SignedInvoice invoice,
    ComplianceCsid credentials,
  ) async => _send(prepareCheckInvoiceCompliance(invoice, credentials));

  /// Reports a simplified invoice.
  ///
  /// [clearanceMode] is the `Clearance-Status` header, which rarely needs another
  /// value. [acceptLanguage] is the language of ZATCA's messages, such as `ar`.
  Future<ValidationResponse> reportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    ClearanceMode clearanceMode = ClearanceMode.disabled,
    String? acceptLanguage,
  }) async => _send(
    prepareReportSimplifiedInvoice(
      invoice,
      credentials,
      clearanceMode: clearanceMode,
      acceptLanguage: acceptLanguage,
    ),
  );

  /// Submits a standard invoice for clearance.
  ///
  /// Give the buyer the invoice ZATCA returns in
  /// [ValidationResponse.clearedInvoiceXml]. See [reportSimplifiedInvoice] for the
  /// optional arguments.
  Future<ValidationResponse> clearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    ClearanceMode clearanceMode = ClearanceMode.enabled,
    String? acceptLanguage,
  }) async => _send(
    prepareClearStandardInvoice(
      invoice,
      credentials,
      clearanceMode: clearanceMode,
      acceptLanguage: acceptLanguage,
    ),
  );

  /// Prepares [requestComplianceCsid] for another transport.
  PreparedRequest<ComplianceCsid> prepareRequestComplianceCsid(
    Csr csr,
    String otp,
  ) => PreparedRequest._compliance(
    environment,
    _native(() => _raw.prepareRequestComplianceCsid(csr._raw, _text(otp))),
  );

  /// Prepares [requestProductionCsid] for another transport.
  PreparedRequest<ProductionCsid> prepareRequestProductionCsid(
    ComplianceCsid credentials,
  ) => PreparedRequest._production(
    environment,
    _native(() => _raw.prepareRequestProductionCsid(credentials._raw)),
  );

  /// Prepares [renewCsid] for another transport.
  PreparedRequest<RenewalOutcome> prepareRenewCsid(
    ProductionCsid credentials,
    Csr csr,
    String otp, {
    String? acceptLanguage,
  }) => PreparedRequest._renewal(
    environment,
    _native(
      () => _raw.prepareRenewCsid(
        credentials._raw,
        csr._raw,
        _text(otp),
        _optionalText(acceptLanguage),
      ),
    ),
  );

  /// Prepares [checkInvoiceCompliance] for another transport.
  PreparedRequest<ValidationResponse> prepareCheckInvoiceCompliance(
    SignedInvoice invoice,
    ComplianceCsid credentials,
  ) => PreparedRequest._invoice(
    environment,
    _native(
      () => _raw.prepareCheckInvoiceCompliance(invoice._raw, credentials._raw),
    ),
  );

  /// Prepares [reportSimplifiedInvoice] for another transport.
  PreparedRequest<ValidationResponse> prepareReportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    ClearanceMode clearanceMode = ClearanceMode.disabled,
    String? acceptLanguage,
  }) => PreparedRequest._invoice(
    environment,
    _native(
      () => _raw.prepareReportSimplifiedInvoice(
        invoice._raw,
        credentials._raw,
        raw.ClearanceMode.values[clearanceMode.index],
        _optionalText(acceptLanguage),
      ),
    ),
  );

  /// Prepares [clearStandardInvoice] for another transport.
  PreparedRequest<ValidationResponse> prepareClearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    ClearanceMode clearanceMode = ClearanceMode.enabled,
    String? acceptLanguage,
  }) => PreparedRequest._invoice(
    environment,
    _native(
      () => _raw.prepareClearStandardInvoice(
        invoice._raw,
        credentials._raw,
        raw.ClearanceMode.values[clearanceMode.index],
        _optionalText(acceptLanguage),
      ),
    ),
  );

  Future<T> _send<T>(PreparedRequest<T> request) async {
    final exchange = _Exchange();
    _running.add(exchange);
    final limit = timeout;
    final timer = limit == null
        ? null
        : Timer(
            limit,
            () => exchange.stop(
              'ZATCA request timed out after ${limit.inMilliseconds} ms; '
              'ZATCA may still have received it',
              transient: true,
            ),
          );
    try {
      final (status, body) = await exchange.run(_http, request);
      return request.decode(status, body);
    } finally {
      timer?.cancel();
      _running.remove(exchange);
      request.dispose();
    }
  }

  /// Stops running requests, which fail with a [NetworkException], and releases
  /// the client. Closes the HTTP client unless it was passed in.
  ///
  /// Calling this again does nothing.
  void dispose() {
    for (final exchange in _running.toList()) {
      exchange.stop(
        'ZATCA client was disposed during a request; '
        'ZATCA may still have received it',
        transient: false,
      );
    }
    if (_ownsHttp) _http.close();
    _raw.dispose();
  }
}

/// A request to send with your own transport, and the decoder for its response.
///
/// Send [method], [url], [headers] and [body] unchanged, do not follow
/// redirects, then pass any response to [decode], whatever its status.
/// [headers] and [body] contain credentials, so do not log them.
final class PreparedRequest<T> {
  PreparedRequest._(
    this.environment,
    String method,
    String url,
    String headersJson,
    raw.Bytes body,
    this._decode,
    this._dispose, {
    this.operation,
  }) : method = method,
       url = Uri.parse(url),
       headers = Map.unmodifiable({
         for (final [name as String, value as String]
             in (jsonDecode(headersJson) as List).cast<List<Object?>>())
           name: value,
       }),
       body = _takeBytes(body);

  static PreparedRequest<ComplianceCsid> _compliance(
    Environment environment,
    raw.ComplianceRequest native,
  ) => _native(
    () => PreparedRequest._(
      environment,
      native.method(),
      native.url(),
      native.headersJson(),
      native.body(),
      (status, body) => ComplianceCsid._(native.decode(status, body)),
      native.dispose,
    ),
  );

  static PreparedRequest<ProductionCsid> _production(
    Environment environment,
    raw.ProductionRequest native,
  ) => _native(
    () => PreparedRequest._(
      environment,
      native.method(),
      native.url(),
      native.headersJson(),
      native.body(),
      (status, body) => ProductionCsid._(native.decode(status, body)),
      native.dispose,
    ),
  );

  static PreparedRequest<RenewalOutcome> _renewal(
    Environment environment,
    raw.RenewalRequest native,
  ) => _native(
    () => PreparedRequest._(
      environment,
      native.method(),
      native.url(),
      native.headersJson(),
      native.body(),
      (status, body) => RenewalOutcome._from(native.decode(status, body)),
      native.dispose,
    ),
  );

  static PreparedRequest<ValidationResponse> _invoice(
    Environment environment,
    raw.InvoiceRequest native,
  ) => _native(
    () => PreparedRequest._(
      environment,
      native.method(),
      native.url(),
      native.headersJson(),
      native.body(),
      (status, body) => ValidationResponse._from(native.decode(status, body)),
      native.dispose,
      operation: InvoiceOperation.values[native.operation().index],
    ),
  );

  final T Function(int status, List<int> body) _decode;
  final void Function() _dispose;

  /// The ZATCA environment this request goes to. To decode a response for
  /// credentials later, store this with it.
  final Environment environment;

  /// The operation of an invoice request, or null for a request for credentials.
  /// To decode the response later, store this with it.
  final InvoiceOperation? operation;

  /// The HTTP method.
  final String method;

  /// The request URL.
  final Uri url;

  /// The request headers, including credentials.
  final Map<String, String> headers;

  /// The request body.
  final Uint8List body;

  /// Decodes a response with any [status].
  ///
  /// Throws the [FatooraException] that describes an unsuccessful one.
  T decode(int status, List<int> body) =>
      _native(() => _decode(_unsigned(status, 0xFFFF, 'status'), _bytes(body)));

  /// Releases the native decoder. Calling this again does nothing.
  void dispose() => _dispose();
}

/// One request in flight. Stopping it ends the wait at once, even if the HTTP
/// client is still connecting and cannot be aborted yet.
final class _Exchange {
  final _result = Completer<(int, Uint8List)>();
  final _abort = Completer<void>();

  Future<(int, Uint8List)> run(
    http.Client client,
    PreparedRequest<Object?> request,
  ) {
    _transfer(client, request).then(
      (response) {
        if (!_result.isCompleted) _result.complete(response);
      },
      onError: (Object error, StackTrace stackTrace) {
        if (!_result.isCompleted) _result.completeError(error, stackTrace);
      },
    );
    return _result.future;
  }

  void stop(String message, {required bool transient}) {
    if (_result.isCompleted) return;
    _result.completeError(
      _transportError(message, transient: transient),
      StackTrace.current,
    );
    _abort.complete();
  }

  Future<(int, Uint8List)> _transfer(
    http.Client client,
    PreparedRequest<Object?> request,
  ) async {
    final http.StreamedResponse response;
    try {
      response = await client.send(
        http.AbortableRequest(
            request.method,
            request.url,
            abortTrigger: _abort.future,
          )
          ..followRedirects = false
          ..headers.addAll(request.headers)
          ..bodyBytes = request.body,
      );
    } on Exception catch (error) {
      throw _transportError(
        'ZATCA request failed: $error',
        transient: true,
        cause: error,
      );
    }
    if (_result.isCompleted) {
      // Stopped, but this client does not support aborting: drop the response.
      response.stream.listen(null, onError: (_) {}).cancel().ignore();
      throw StateError('request was stopped');
    }
    try {
      return (response.statusCode, await response.stream.toBytes());
    } on Exception catch (error) {
      throw NetworkException(
        'Could not read the ZATCA response: $error',
        details: {
          'type': 'api_response_read',
          'http_status': response.statusCode,
          'transient': true,
          'message': '$error',
        },
      );
    }
  }
}

NetworkException _transportError(
  String message, {
  required bool transient,
  Object? cause,
}) => NetworkException(
  message,
  details: {
    'type': 'network',
    'transient': transient,
    'diagnostics': [
      {'message': '${cause ?? message}'},
    ],
  },
);
