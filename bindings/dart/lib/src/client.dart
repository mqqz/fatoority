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
  /// read. It is rounded up to whole milliseconds. The default is 60 seconds.
  /// [connectTimeout] limits making the connection, and counts towards [timeout].
  /// The default is 10 seconds.
  ///
  /// [maxResponseBytes] limits the size of a response. A larger one throws a
  /// [NetworkException]. The default is 16 MiB.
  ///
  /// [endpoint] sends the requests, with the credentials and invoices in them, to
  /// another address: a test server, or a gateway that you are allowed to use. A
  /// production client only takes an `https` address, or `http` to this machine.
  ///
  /// Pass [httpClient] to control proxies, certificates or logging, and set its
  /// connect timeout there. [dispose] does not close it, and it should not retry or
  /// log request headers, which contain credentials.
  factory ZatcaClient(
    Environment environment, {
    Duration? timeout,
    Duration? connectTimeout,
    int? maxResponseBytes,
    Uri? endpoint,
    http.Client? httpClient,
  }) {
    final limit = _checkedTimeout(timeout);
    final connectLimit = _checkedTimeout(connectTimeout, 'connectTimeout');
    if (httpClient != null && connectLimit != null) {
      throw ArgumentError.value(
        connectTimeout,
        'connectTimeout',
        'must be set on the httpClient instead',
      );
    }
    final config = _native(
      () => raw.Config.new_(raw.Environment.values[environment.index]),
    );
    final builder = _copy(config, config.dispose, raw.ZatcaClientBuilder.new_);
    final native = _copy(builder, builder.dispose, (builder) {
      if (limit != null) builder.setTimeout(limit.inMilliseconds);
      if (connectLimit != null) {
        builder.setConnectTimeout(connectLimit.inMilliseconds);
      }
      if (maxResponseBytes != null) {
        builder.setMaxResponseBytes(
          _unsigned(maxResponseBytes, 0xFFFFFFFF, 'maxResponseBytes'),
        );
      }
      if (endpoint != null) builder.setEndpoint(_text('$endpoint'));
      return builder.build();
    });
    return ZatcaClient._(
      native,
      environment,
      Duration(milliseconds: native.timeoutMs()),
      native.maxResponseBytes(),
      httpClient ??
          _createHttpClient(
            Duration(milliseconds: native.connectTimeoutMs()),
            endpoint,
          ),
      httpClient == null,
    );
  }

  ZatcaClient._(
    this._raw,
    this.environment,
    this.timeout,
    this.maxResponseBytes,
    this._http,
    this._ownsHttp,
  );

  final raw.ZatcaClient _raw;
  final http.Client _http;
  final bool _ownsHttp;
  final _running = <_Exchange>{};

  /// The ZATCA environment requests are sent to.
  final Environment environment;

  /// The limit for each whole request.
  final Duration timeout;

  /// The largest response the client reads, in bytes.
  final int maxResponseBytes;

  static http.Client _createHttpClient(Duration connectTimeout, Uri? endpoint) {
    final client = HttpClient()
      ..connectionTimeout = connectTimeout
      ..userAgent = null;
    // A proxy from the environment would see the credentials in plain http.
    if (endpoint?.scheme == 'http') client.findProxy = (_) => 'DIRECT';
    return IOClient(client);
  }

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
  /// [ValidationResponse.matchClearedInvoice]. See [reportSimplifiedInvoice] for the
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
    final timer = Timer(
      timeout,
      () => exchange.stop(
        'ZATCA request timed out after ${timeout.inMilliseconds} ms; '
        'ZATCA may still have received it',
        transient: true,
      ),
    );
    try {
      final (status, body) = await exchange.run(
        _http,
        request,
        maxResponseBytes,
      );
      return request.decode(status, body);
    } finally {
      timer.cancel();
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
      (status, body) => ValidationResponse._from(
        native.decode(status, body),
        InvoiceOperation.values[native.operation().index],
        body,
      ),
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
    int maxResponseBytes,
  ) {
    _transfer(client, request, maxResponseBytes).then(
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
    int maxResponseBytes,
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
    final Uint8List? body;
    try {
      body = await _read(response, maxResponseBytes);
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
    if (body != null) return (response.statusCode, body);
    final status = response.statusCode;
    // As in the core: an error status of a credential request says enough by itself.
    if (request is! PreparedRequest<ValidationResponse> &&
        (status < 200 || status >= 300) &&
        status != 428) {
      return (status, Uint8List(0));
    }
    throw NetworkException(
      'ZATCA response (HTTP $status) is larger than $maxResponseBytes bytes',
      details: {
        'type': 'api_response_too_large',
        'http_status': status,
        'limit': maxResponseBytes,
        'transient': status == 429 || (status >= 500 && status < 600),
      },
    );
  }

  /// Reads a body, or returns null as soon as it is larger than [limit].
  Future<Uint8List?> _read(http.StreamedResponse response, int limit) async {
    // The length of a compressed body says nothing about its size once opened.
    if (!response.headers.containsKey('content-encoding') &&
        (response.contentLength ?? 0) > limit) {
      response.stream.listen(null, onError: (_) {}).cancel().ignore();
      return null;
    }
    final body = BytesBuilder(copy: false);
    await for (final chunk in response.stream) {
      if (chunk.length > limit - body.length) return null;
      body.add(chunk);
    }
    return body.takeBytes();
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
