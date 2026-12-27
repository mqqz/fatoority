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
  /// [disableSandboxClearance] makes the sandbox answer every clearance as if ZATCA had
  /// disabled clearance, to try what your application does then. It changes nothing at
  /// ZATCA. For simulation and production it throws an [InvalidInputException].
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
    bool disableSandboxClearance = false,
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
      if (disableSandboxClearance) builder.disableSandboxClearance();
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
  /// new production CSID. See [reportSimplifiedInvoice] for [acceptLanguage].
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
  /// [acceptLanguage] is the language of ZATCA's messages: `en`, the default, or
  /// `ar`, with or without a region. Another value throws an [InvalidInputException].
  Future<ValidationResponse> reportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    String? acceptLanguage,
  }) async => _send(
    prepareReportSimplifiedInvoice(
      invoice,
      credentials,
      acceptLanguage: acceptLanguage,
    ),
  );

  /// Submits a standard invoice for clearance.
  ///
  /// Give the buyer the invoice ZATCA returns in
  /// [ValidationResponse.matchClearedInvoice]. See [reportSimplifiedInvoice] for
  /// [acceptLanguage].
  ///
  /// Throws a [ClearanceDisabledException] if ZATCA says that clearance is disabled.
  /// Then pass the same invoice to [reportStandardInvoice]. Only the English message is
  /// recognised, so leave [acceptLanguage] null, or `en`.
  Future<ValidationResponse> clearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    String? acceptLanguage,
  }) async => _send(
    prepareClearStandardInvoice(
      invoice,
      credentials,
      acceptLanguage: acceptLanguage,
    ),
  );

  /// Reports a standard invoice, credit note or debit note while ZATCA has disabled
  /// clearance. The response has no cleared invoice.
  ///
  /// Use it only after [clearStandardInvoice] threw a [ClearanceDisabledException] for
  /// this invoice, and pass the same signed invoice. HTTP 409 is an [ApiException]
  /// here: ZATCA describes it as a duplicate only for simplified invoices. The invoice
  /// may already be reported, so read the message.
  ///
  /// See [reportSimplifiedInvoice] for [acceptLanguage].
  Future<ValidationResponse> reportStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    String? acceptLanguage,
  }) async => _send(
    prepareReportStandardInvoice(
      invoice,
      credentials,
      acceptLanguage: acceptLanguage,
    ),
  );

  /// Prepares [requestComplianceCsid] for [send] or your own HTTP code.
  PreparedRequest<ComplianceCsid> prepareRequestComplianceCsid(
    Csr csr,
    String otp,
  ) => PreparedRequest._compliance(
    environment,
    _native(() => _raw.prepareRequestComplianceCsid(csr._raw, _text(otp))),
  );

  /// Prepares [requestProductionCsid] for [send] or your own HTTP code.
  PreparedRequest<ProductionCsid> prepareRequestProductionCsid(
    ComplianceCsid credentials,
  ) => PreparedRequest._production(
    environment,
    _native(() => _raw.prepareRequestProductionCsid(credentials._raw)),
  );

  /// Prepares [renewCsid] for [send] or your own HTTP code.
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

  /// Prepares [checkInvoiceCompliance] for [send] or your own HTTP code.
  PreparedRequest<ValidationResponse> prepareCheckInvoiceCompliance(
    SignedInvoice invoice,
    ComplianceCsid credentials,
  ) => PreparedRequest._invoice(
    environment,
    _native(
      () => _raw.prepareCheckInvoiceCompliance(invoice._raw, credentials._raw),
    ),
  );

  /// Prepares [reportSimplifiedInvoice] for [send] or your own HTTP code.
  PreparedRequest<ValidationResponse> prepareReportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    String? acceptLanguage,
  }) => PreparedRequest._invoice(
    environment,
    _native(
      () => _raw.prepareReportSimplifiedInvoice(
        invoice._raw,
        credentials._raw,
        _optionalText(acceptLanguage),
      ),
    ),
  );

  /// Prepares [clearStandardInvoice] for [send] or your own HTTP code. Leave
  /// [acceptLanguage] null, or `en`: a [ClearanceDisabledException] is only recognised in
  /// English.
  PreparedRequest<ValidationResponse> prepareClearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    String? acceptLanguage,
  }) => PreparedRequest._invoice(
    environment,
    _native(
      () => _raw.prepareClearStandardInvoice(
        invoice._raw,
        credentials._raw,
        _optionalText(acceptLanguage),
      ),
    ),
  );

  /// Prepares [reportStandardInvoice] for [send] or your own HTTP code. Use it only after
  /// the clearance of this invoice threw a [ClearanceDisabledException].
  PreparedRequest<ValidationResponse> prepareReportStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials, {
    String? acceptLanguage,
  }) => PreparedRequest._invoice(
    environment,
    _native(
      () => _raw.prepareReportStandardInvoice(
        invoice._raw,
        credentials._raw,
        _optionalText(acceptLanguage),
      ),
    ),
  );

  /// Sends a prepared request once and returns the response as it arrived,
  /// whatever its status is.
  ///
  /// Store it, then pass it to [PreparedRequest.decodeResponse]. The other methods
  /// do both in one step. The request is not disposed.
  ///
  /// Throws a [NetworkException] if no response arrived. ZATCA may still have
  /// received the request.
  Future<ZatcaHttpResponse> send(PreparedRequest<Object?> request) async {
    _native(() => _raw.ensureEndpoint(request._endpoint));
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
      return await exchange.run(_http, request, maxResponseBytes);
    } finally {
      timer.cancel();
      _running.remove(exchange);
    }
  }

  Future<T> _send<T>(PreparedRequest<T> request) async {
    try {
      return request.decodeResponse(await send(request));
    } finally {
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
    this._endpoint,
    String headersJson,
    raw.Bytes body,
    this._decode,
    this._decodeResponse,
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
      native.endpoint(),
      native.headersJson(),
      native.body(),
      (status, body) => ComplianceCsid._(native.decode(status, body)),
      (response) => ComplianceCsid._(native.decodeResponse(response)),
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
      native.endpoint(),
      native.headersJson(),
      native.body(),
      (status, body) => ProductionCsid._(native.decode(status, body)),
      (response) => ProductionCsid._(native.decodeResponse(response)),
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
      native.endpoint(),
      native.headersJson(),
      native.body(),
      (status, body) => RenewalOutcome._from(native.decode(status, body)),
      (response) => RenewalOutcome._from(native.decodeResponse(response)),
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
      native.endpoint(),
      native.headersJson(),
      native.body(),
      (status, body) => ValidationResponse._from(
        native.decode(status, body),
        InvoiceOperation.values[native.operation().index],
        body,
      ),
      (response) => ValidationResponse._from(
        native.decodeResponse(response),
        InvoiceOperation.values[native.operation().index],
        _takeBytes(response.body()),
      ),
      native.dispose,
      operation: InvoiceOperation.values[native.operation().index],
    ),
  );

  final String _endpoint;
  final T Function(int status, List<int> body) _decode;
  final T Function(raw.HttpResponse response) _decodeResponse;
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

  /// Decodes a response from [ZatcaClient.send].
  ///
  /// Throws the [FatooraException] that describes an unsuccessful one, or a
  /// [NetworkException] if the body is not complete.
  T decodeResponse(ZatcaHttpResponse response) =>
      response._decode(_decodeResponse);

  /// Releases the native decoder. Calling this again does nothing.
  void dispose() => _dispose();
}

/// One request in flight. Stopping it ends the wait at once, even if the HTTP
/// client is still connecting and cannot be aborted yet.
final class _Exchange {
  final _result = Completer<ZatcaHttpResponse>();
  final _abort = Completer<void>();
  final _body = BytesBuilder(copy: false);

  /// The status and headers, once they arrived.
  http.StreamedResponse? _head;

  /// Whether the request has an OTP. ZATCA takes one once, so it cannot be sent again.
  bool _hasOtp = false;

  Future<ZatcaHttpResponse> run(
    http.Client client,
    PreparedRequest<Object?> request,
    int maxResponseBytes,
  ) {
    _hasOtp = request.headers.keys.any((name) => name.toLowerCase() == 'otp');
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
    if (_head case final head?) {
      _result.complete(_interrupted(head, message, transient: transient));
    } else {
      _result.completeError(
        _transportError(message, transient: transient, hasOtp: _hasOtp),
        StackTrace.current,
      );
    }
    _abort.complete();
  }

  Future<ZatcaHttpResponse> _transfer(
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
        hasOtp: _hasOtp,
        cause: error,
      );
    }
    if (_result.isCompleted) {
      // Stopped, but this client does not support aborting: drop the response.
      response.stream.listen(null, onError: (_) {}).cancel().ignore();
      throw StateError('request was stopped');
    }
    _head = response;
    try {
      if (await _read(response, maxResponseBytes)) return _received(response);
    } on Exception catch (error) {
      return _interrupted(
        response,
        'Could not read the ZATCA response: $error',
        transient: true,
        cause: error,
      );
    }
    return _received(response, exceededLimit: maxResponseBytes);
  }

  ZatcaHttpResponse _received(
    http.StreamedResponse head, {
    NetworkException? failure,
    int? exceededLimit,
  }) => ZatcaHttpResponse._(
    head.statusCode,
    Map.unmodifiable(head.headers),
    _body.takeBytes(),
    failure: failure,
    exceededLimit: exceededLimit,
  );

  ZatcaHttpResponse _interrupted(
    http.StreamedResponse head,
    String message, {
    required bool transient,
    Object? cause,
  }) => _received(
    head,
    failure: NetworkException(
      message,
      details: {
        'type': 'api_response_read',
        'http_status': head.statusCode,
        'transient': transient,
        'unsent': false,
        'message': '${cause ?? message}',
      },
    ),
  );

  /// Reads a body, or returns false as soon as it is larger than [limit].
  Future<bool> _read(http.StreamedResponse response, int limit) async {
    // The length of a compressed body says nothing about its size once opened.
    if (!response.headers.containsKey('content-encoding') &&
        (response.contentLength ?? 0) > limit) {
      response.stream.listen(null, onError: (_) {}).cancel().ignore();
      return false;
    }
    await for (final chunk in response.stream) {
      // Also when the wait was stopped and this client does not support aborting.
      if (_result.isCompleted || chunk.length > limit - _body.length) {
        return false;
      }
      _body.add(chunk);
    }
    return true;
  }
}

NetworkException _transportError(
  String message, {
  required bool transient,
  required bool hasOtp,
  Object? cause,
}) => NetworkException(
  message,
  details: hasOtp
      ? {
          'type': 'api_credentials_response_lost',
          'http_status': null,
          'message': '${cause ?? message}',
          'transient': false,
          'unsent': false,
          'resend_to_confirm': false,
        }
      : {
          'type': 'network',
          'transient': transient,
          'unsent': false,
          'resend_to_confirm': true,
          'diagnostics': [
            {'message': '${cause ?? message}'},
          ],
        },
);
