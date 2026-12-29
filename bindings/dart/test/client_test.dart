import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';
import 'dart:isolate';

import 'package:fatoority/fatoority.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:test/test.dart';

import 'fixtures.dart';

const token = 'TOKEN-7f3a';
const secret = 'SECRET-91bc';
const accepted =
    '{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}';

final credentials = ProductionCsid(
  environment: Environment.nonProduction,
  binarySecurityToken: token,
  secret: secret,
);
final compliance = ComplianceCsid(
  environment: Environment.nonProduction,
  binarySecurityToken: token,
  secret: secret,
  requestId: '1234',
);

/// A request as the server received it.
typedef Received = ({
  String method,
  String path,
  HttpHeaders headers,
  List<int> body,
});

/// Connects every `dart:io` HTTP client to a local server, whatever the URL.
/// No test can reach ZATCA.
final class Redirected extends HttpOverrides {
  Redirected(this.connect);

  final Future<Socket> Function() connect;
  final created = <HttpClient>[];

  @override
  HttpClient createHttpClient(SecurityContext? context) {
    final client = super.createHttpClient(context)
      ..connectionFactory = (_, _, _) async =>
          ConnectionTask.fromSocket(connect(), () {});
    created.add(client);
    return client;
  }
}

/// Fails if a test uses it before it is closed on purpose.
final class TrackingClient extends http.BaseClient {
  TrackingClient(this.handler);

  final Future<http.StreamedResponse> Function(http.BaseRequest) handler;
  bool closed = false;

  @override
  Future<http.StreamedResponse> send(http.BaseRequest request) =>
      handler(request);

  @override
  void close() => closed = true;
}

/// An answer that the application stored: its status and its whole body.
ZatcaHttpResponse answered(int status, List<int> body) =>
    ZatcaHttpResponse(status: status, headers: const {}, body: body);

void main() {
  final received = <Received>[];
  late HttpServer server;
  late Future<void> Function(HttpResponse) respond;

  setUp(() async {
    received.clear();
    server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
    server.listen((request) async {
      final body = <int>[];
      await request.forEach(body.addAll);
      received.add((
        method: request.method,
        path: request.uri.path,
        headers: request.headers,
        body: body,
      ));
      await respond(request.response);
    }, onError: (_) {});
    respond = (response) async {
      response.write(accepted);
      await response.close();
    };
  });
  tearDown(() => server.close(force: true));

  Future<Socket> connect() =>
      Socket.connect(InternetAddress.loopbackIPv4, server.port);

  /// Runs [body] with a client the package created itself.
  Future<T> withClient<T>(
    Future<T> Function(ZatcaClient) body, {
    Duration? timeout,
    int? maxResponseBytes,
    Future<Socket> Function()? connection,
  }) => HttpOverrides.runWithHttpOverrides(() async {
    final client = ZatcaClient(
      Environment.nonProduction,
      timeout: timeout,
      maxResponseBytes: maxResponseBytes,
    );
    try {
      return await body(client);
    } finally {
      client.dispose();
    }
  }, Redirected(connection ?? connect));

  Future<ValidationResponse> report(ZatcaClient client) =>
      client.reportSimplifiedInvoice(signedInvoice(), credentials);

  void answer(
    int status,
    String body, {
    Map<String, String> headers = const {},
  }) {
    respond = (response) async {
      response.statusCode = status;
      headers.forEach(response.headers.set);
      response.write(body);
      await response.close();
    };
  }

  Matcher networkError(
    String message, {
    required bool transient,
    bool resend = true,
  }) => throwsA(
    isA<NetworkException>()
        .having((e) => e.message, 'message', contains(message))
        .having((e) => e.isTransient, 'isTransient', transient)
        // ZATCA may have it, also after a request that was stopped here.
        .having((e) => e.shouldResendToConfirm, 'resend', resend)
        .having((e) => '$e ${e.details}', 'secrets', isNot(contains('SECRET')))
        .having((e) => '$e ${e.details}', 'token', isNot(contains('TOKEN'))),
  );

  test('sends the prepared request unchanged', () async {
    await withClient((client) async {
      final invoice = signedInvoice();
      final prepared = client.prepareReportSimplifiedInvoice(
        invoice,
        credentials,
        acceptLanguage: 'ar',
      );
      final pending = client.reportSimplifiedInvoice(
        invoice,
        credentials,
        acceptLanguage: 'ar',
      );
      expect(utf8.decode(prepared.body), invoice.toSubmissionJson());
      // Everything was read before the future was returned.
      invoice.dispose();
      final response = await pending;
      expect(response.outcome, InvoiceOutcome.accepted);
      expect(response.reportingStatus, ReportingStatus.reported);
      expect(response.reportingStatusRaw, 'REPORTED');
      expect(response.clearanceStatus, isNull);
      expect(response.clearedInvoiceXml, isNull);
      expect(response.validationResults.status, ValidationStatus.pass);
      response.ensureAccepted();

      final request = received.single;
      expect(request.method, prepared.method);
      expect(request.path, prepared.url.path);
      expect(request.body, prepared.body);
      prepared.headers.forEach(
        (name, value) => expect(request.headers.value(name), value),
      );
      expect(prepared.headers.values, contains('ar'));
      expect(request.headers.value('user-agent'), isNull);
    });
  });

  test('decodes credentials', () async {
    answer(
      200,
      jsonEncode({
        'requestID': 42,
        'dispositionMessage': 'ISSUED',
        'binarySecurityToken': 'new-token',
        'secret': 'new-secret',
      }),
    );
    await withClient((client) async {
      final csr = CsrProperties.parse(
        csrProperties,
      ).build(SigningKey.generate(), Environment.nonProduction);
      final first = await client.requestComplianceCsid(csr, '123345');
      expect(first.requestId, '42');
      expect(first.binarySecurityToken, 'new-token');
      final production = await client.requestProductionCsid(compliance);
      expect(production.secret, 'new-secret');
      final renewed = await client.renewCsid(credentials, csr, '123345');
      expect(
        renewed,
        isA<Renewed>()
            .having((r) => r.credentials.secret, 'secret', 'new-secret')
            .having(
              (r) => r.credentials.environment,
              'environment',
              Environment.nonProduction,
            ),
      );
      expect(received.map((r) => r.method), ['POST', 'POST', 'PATCH']);
      answer(200, accepted);
      expect(
        (await client.checkInvoiceCompliance(
          signedInvoice(),
          compliance,
        )).httpStatus,
        200,
      );
    });
  });

  test('a renewal says when compliance checks come first', () async {
    answer(
      428,
      jsonEncode({
        'requestID': 88,
        'dispositionMessage': 'NOT_COMPLIANT',
        'binarySecurityToken': 'new-token',
        'secret': 'new-secret',
      }),
    );
    await withClient((client) async {
      final csr = CsrProperties.parse(
        csrProperties,
      ).build(SigningKey.generate(), Environment.nonProduction);
      final next = switch (await client.renewCsid(credentials, csr, '123345')) {
        ComplianceRequired(:final credentials) => credentials,
        Renewed() => fail('HTTP 428 credentials need compliance checks'),
      };
      expect(next.requestId, '88');
      expect(next.binarySecurityToken, 'new-token');
      final exchange = client.prepareRequestProductionCsid(next);
      expect(exchange.operation, isNull);
      expect(exchange.environment, next.environment);
      expect(jsonDecode(utf8.decode(exchange.body)), {
        'compliance_request_id': '88',
      });
      exchange.dispose();
      // The same credentials with a success status are neither kind.
      final body = jsonEncode({
        'requestID': 88,
        'dispositionMessage': 'NOT_COMPLIANT',
        'binarySecurityToken': 'new-token',
        'secret': 'new-secret',
      });
      answer(200, body);
      await expectLater(
        client.renewCsid(credentials, csr, '123345'),
        throwsA(
          isA<ParseException>().having(
            (e) => e.toString(),
            'text',
            isNot(contains('new-secret')),
          ),
        ),
      );
    });
  });

  test('stored responses decode without the client', () {
    final reported = utf8.encode(
      jsonEncode({
        'operation': 'Clearance',
        'validationResults': {'status': 'PASS'},
        'reportingStatus': 'REPORTED',
      }),
    );
    for (final (operation, status, body, outcome) in [
      (InvoiceOperation.reporting, 200, reported, InvoiceOutcome.accepted),
      (InvoiceOperation.clearance, 200, reported, InvoiceOutcome.unknown),
      (InvoiceOperation.reporting, 409, <int>[], InvoiceOutcome.duplicate),
    ]) {
      final response = ValidationResponse.decodeResponse(
        operation,
        answered(status, body),
      );
      expect(response.httpStatus, status);
      expect(response.outcome, outcome);
    }
    expect(
      () => ValidationResponse.decodeResponse(
        InvoiceOperation.clearance,
        answered(409, const []),
      ),
      throwsA(isA<ApiException>()),
    );

    List<int> stored(String disposition) => utf8.encode(
      jsonEncode({
        'requestID': 88,
        'dispositionMessage': disposition,
        'binarySecurityToken': 'new-token',
        'secret': 'new-secret',
      }),
    );
    const environment = Environment.simulation;
    final issued = stored('ISSUED');
    final provisional = stored('NOT_COMPLIANT');
    expect(
      ComplianceCsid.decodeResponse(
        environment,
        answered(200, issued),
      ).environment,
      environment,
    );
    expect(
      ProductionCsid.decodeResponse(
        environment,
        answered(200, issued),
      ).environment,
      environment,
    );
    expect(
      RenewalOutcome.decodeResponse(environment, answered(200, issued)),
      isA<Renewed>(),
    );
    expect(
      RenewalOutcome.decodeResponse(environment, answered(428, provisional)),
      isA<ComplianceRequired>(),
    );
    expect(
      () => ProductionCsid.decodeResponse(
        environment,
        answered(428, provisional),
      ),
      throwsA(isA<ApiException>()),
    );
    expect(
      () => ProductionCsid.decodeResponse(environment, answered(-1, issued)),
      throwsArgumentError,
    );
  });

  test('stored credentials keep the headers and what is missing', () {
    const environment = Environment.simulation;
    final slow = ZatcaHttpResponse(
      status: 429,
      headers: {'Retry-After': '120'},
      body: utf8.encode('later'),
    );
    // It looks like a whole answer, and the credentials in it are not used.
    final cut = ZatcaHttpResponse(
      status: 200,
      headers: const {},
      body: utf8.encode(
        '{"requestID":88,"dispositionMessage":"ISSUED",'
        '"binarySecurityToken":"new-token","secret":"new-secret"}',
      ),
      isComplete: false,
    );
    for (final (decode, transient)
        in <(Object Function(ZatcaHttpResponse), bool)>[
          (
            (response) => ComplianceCsid.decodeResponse(environment, response),
            false,
          ),
          (
            (response) => ProductionCsid.decodeResponse(environment, response),
            true,
          ),
          (
            (response) => RenewalOutcome.decodeResponse(environment, response),
            false,
          ),
        ]) {
      expect(
        () => decode(slow),
        throwsA(
          isA<ApiException>()
              .having((e) => e.retryAfter, 'wait', const Duration(minutes: 2))
              .having((e) => e.isTransient, 'transient', transient),
        ),
      );
      expect(
        () => decode(cut),
        throwsA(
          isA<NetworkException>()
              .having((e) => e.httpStatus, 'status', 200)
              .having((e) => e.isTransient, 'transient', transient),
        ),
      );
    }
  });

  test('compressed responses are decoded', () async {
    respond = (response) async {
      response.headers.set('content-encoding', 'gzip');
      response.add(gzip.encode(utf8.encode(accepted)));
      await response.close();
    };
    expect((await withClient(report)).outcome, InvoiceOutcome.accepted);
  });

  test('the response limit counts a compressed body once opened', () async {
    final text = utf8.encode(accepted);
    // Without compression, gzip only adds its header, so more bytes arrive.
    final compressed = GZipCodec(level: 0).encode(text);
    expect(compressed.length, greaterThan(text.length));
    respond = (response) async {
      response.headers.set('content-encoding', 'gzip');
      response.contentLength = compressed.length;
      response.add(compressed);
      await response.close();
    };
    final response = await withClient(report, maxResponseBytes: text.length);
    expect(response.outcome, InvoiceOutcome.accepted);
    await expectLater(
      withClient(report, maxResponseBytes: text.length - 1),
      throwsA(isA<NetworkException>()),
    );
  });

  test('duplicates are answers, not errors', () async {
    answer(409, '{"validationResults":{"status":"ERROR"}}');
    final response = await withClient(report);
    expect(response.outcome, InvoiceOutcome.duplicate);
    expect(response.httpStatus, 409);
  });

  test('server errors are transient and never retried', () async {
    answer(503, 'unavailable');
    await expectLater(
      withClient(report),
      throwsA(isA<ApiException>().having((e) => e.isTransient, 't', isTrue)),
    );
    answer(401, '');
    await expectLater(
      withClient(report),
      throwsA(isA<UnauthorizedException>()),
    );
    expect(received, hasLength(2));
  });

  test('redirects are not followed', () async {
    for (final status in [302, 307, 308]) {
      received.clear();
      answer(status, '', headers: {'location': 'https://example.invalid/'});
      await expectLater(withClient(report), throwsA(isA<FatooraException>()));
      expect(received, hasLength(1));
    }
  });

  test('a cleared invoice is matched with the submitted one', () async {
    final submitted = SignedInvoice.fromXml(submittedXml);
    addTearDown(submitted.dispose);
    ValidationResponse decode(int status, List<int> body) =>
        ValidationResponse.decodeResponse(
          InvoiceOperation.clearance,
          answered(status, body),
        );
    Matcher problem(String reason, {String? field, int? status}) => throwsA(
      isA<ClearedInvoiceException>()
          .having((error) => error, 'as before', isA<ParseException>())
          .having((error) => error.reason, 'reason', reason)
          .having((error) => error.field, 'field', field)
          .having((error) => error.httpStatus, 'httpStatus', status),
    );
    for (final (status, body) in [
      (202, sandboxClearance),
      (208, syntheticClearance),
    ]) {
      final response = decode(status, body);
      final cleared = response.matchClearedInvoice(submitted)!;
      expect(cleared.xml, response.clearedInvoiceXml);
      expect(cleared.uuid, submitted.data.uuid);
      expect(cleared.invoiceHash, submitted.invoiceHash);
      expect(cleared.qrCode, isNot(submitted.qrCode));
      cleared.dispose();
      cleared.dispose();
      expect(() => cleared.xml, throwsStateError);
    }
    decode(
      200,
      syntheticClearance,
    ).matchClearedInvoice(submitted)!.verifySignature();
    final stamped = decode(
      200,
      syntheticClearance,
    ).matchClearedInvoice(submitted)!;
    final signer = stamped.signerCertificate();
    expect(stamped.xml, contains(base64.encode(signer.toDer())));
    expect(signer.publicKeySpkiDer().first, 0x30);
    // A P-256 key, like that of the simulation: bytes to compare, but no key to sign with.
    expect(signer.publicKey, throwsA(isA<FatooraException>()));
    final sample = decode(
      202,
      sandboxClearance,
    ).matchClearedInvoice(submitted)!.signerCertificate();
    expect(sample.publicKey().toSpkiDer(), sample.publicKeySpkiDer());
    expect(sample.publicKeySpkiDer(), isNot(signer.publicKeySpkiDer()));
    expect(
      decode(
        202,
        sandboxClearance,
      ).matchClearedInvoice(submitted)!.verifySignature,
      problem('invalid_signature'),
    );
    expect(decode(208, const []).matchClearedInvoice(submitted), isNull);
    final unreadable = decode(208, utf8.encode('{'));
    final lost = problem('unreadable_response', status: 208);
    expect(() => unreadable.matchClearedInvoice(submitted), lost);
    expect(() => unreadable.clearedInvoiceXml, lost);
    expect(
      () =>
          decode(200, syntheticClearance).matchClearedInvoice(signedInvoice()),
      problem('field_mismatch', field: 'id', status: 200),
    );
    // A response is plain data, which can go to another isolate and back.
    final moved = await Isolate.run(
      () => ValidationResponse.decodeResponse(
        InvoiceOperation.clearance,
        answered(200, syntheticClearance),
      ),
    );
    moved.matchClearedInvoice(submitted)!.verifySignature();
  });

  test('rejected and cleared invoices', () async {
    answer(
      200,
      '{"validationResults":{"status":"ERROR","errorMessages":[{"type":"ERROR",'
      '"code":"X","message":"no"}]},"reportingStatus":"NOT_REPORTED"}',
    );
    final rejected = await withClient(report);
    expect(rejected.validationResults.errors.single.code, 'X');
    expect(rejected.validationResults.errors.single.status, isNull);
    expect(rejected.outcome, InvoiceOutcome.rejected);
    final outcome = isA<ApiException>().having(
      (e) => e.outcome,
      'outcome',
      InvoiceOutcome.rejected,
    );
    expect(rejected.ensureAccepted, throwsA(outcome));
    // A rejection with HTTP 400 has the same outcome, and one with HTTP 503 has none.
    const refusal =
        '{"validationResults":{"status":"ERROR"},"reportingStatus":"NOT_REPORTED"}';
    answer(400, refusal);
    await expectLater(withClient(report), throwsA(outcome));
    answer(503, refusal);
    await expectLater(
      withClient(report),
      throwsA(
        isA<FatooraException>().having((e) => e.outcome, 'outcome', isNull),
      ),
    );
    answer(200, '{"validationResults":{},"clearedInvoice":"PEludm9pY2UvPg=="}');
    expect((await withClient(report)).clearedInvoiceXml, '<Invoice/>');
    answer(200, '{"validationResults":{},"clearedInvoice":"!!!"}');
    final broken = await withClient(report);
    expect(broken.clearedInvoiceBase64, '!!!');
    expect(() => broken.clearedInvoiceXml, throwsA(isA<ParseException>()));
  });

  group('timeout', () {
    const limit = Duration(milliseconds: 250);

    Future<void> expectTimeout({Future<Socket> Function()? connection}) async {
      final watch = Stopwatch()..start();
      await expectLater(
        withClient(report, timeout: limit, connection: connection),
        networkError('timed out after 250 ms', transient: true),
      );
      expect(watch.elapsedMilliseconds, inInclusiveRange(200, 2000));
    }

    test('covers connecting', () async {
      await expectTimeout(connection: () => Completer<Socket>().future);
    });

    test('covers waiting for a response', () async {
      final closed = Completer<void>();
      respond = (response) async {
        final socket = await response.detachSocket(writeHeaders: false);
        socket.listen(null, onDone: closed.complete, onError: (_) {});
      };
      await expectTimeout();
      await closed.future.timeout(const Duration(seconds: 2));
    });

    test('covers reading the body', () async {
      respond = (response) async {
        response.contentLength = 1000;
        response.write('{');
        await response.flush();
      };
      await expectTimeout();
    });

    test('nothing is sent once it has passed', () async {
      final opened = Completer<void>();
      await HttpOverrides.runWithHttpOverrides(
        () async {
          // A supplied client does not know the limit and keeps connecting.
          final supplied = http.Client();
          final client = ZatcaClient(
            Environment.nonProduction,
            timeout: limit,
            httpClient: supplied,
          );
          await expectLater(
            report(client),
            networkError('timed out', transient: true),
          );
          await opened.future;
          await Future<void>.delayed(const Duration(milliseconds: 200));
          expect(received, isEmpty);
          supplied.close();
        },
        Redirected(() async {
          await Future<void>.delayed(const Duration(milliseconds: 500));
          final socket = await connect();
          opened.complete();
          return socket;
        }),
      );
    });

    test('must be positive and fit 32 bits of milliseconds', () {
      for (final bad in [
        Duration.zero,
        const Duration(milliseconds: -1),
        const Duration(milliseconds: 4294967295, microseconds: 1),
      ]) {
        expect(
          () => ZatcaClient(Environment.nonProduction, timeout: bad),
          throwsArgumentError,
        );
      }
      for (final (given, used) in [
        (const Duration(microseconds: 1), const Duration(milliseconds: 1)),
        (
          const Duration(milliseconds: 4294967295),
          const Duration(milliseconds: 4294967295),
        ),
      ]) {
        final client = ZatcaClient(Environment.nonProduction, timeout: given);
        expect(client.timeout, used);
        client.dispose();
      }
    });
  });

  test('the endpoint replaces the address of the environment', () async {
    // Without an override, so this connects to the server through its address.
    final client = ZatcaClient(
      Environment.nonProduction,
      endpoint: Uri.parse('http://127.0.0.1:${server.port}/zatca'),
    );
    addTearDown(client.dispose);
    await report(client);
    expect(received.single.path, '/zatca/invoices/reporting/single');

    for (final (environment, endpoint, reason) in [
      (Environment.simulation, '//gateway.example', 'invalid_endpoint'),
      (
        Environment.simulation,
        'https://user:SECRET@gateway.example',
        'invalid_endpoint',
      ),
      (Environment.production, 'http://gateway.example', 'insecure_endpoint'),
    ]) {
      expect(
        () => ZatcaClient(environment, endpoint: Uri.parse(endpoint)),
        throwsA(
          isA<InvalidInputException>()
              .having((e) => e.details, 'details', {
                'type': 'client_config',
                'reason': reason,
                'transient': false,
                'unsent': true,
                'resend_to_confirm': false,
              })
              .having((e) => '$e', 'text', isNot(contains('SECRET'))),
        ),
      );
    }
  });

  test('defaults and settings', () {
    final client = ZatcaClient(Environment.production);
    expect(client.timeout, const Duration(seconds: 60));
    expect(client.maxResponseBytes, 16 * 1024 * 1024);
    client.dispose();
    for (final bad in [-1, 0x100000000]) {
      expect(
        () => ZatcaClient(Environment.production, maxResponseBytes: bad),
        throwsRangeError,
      );
    }
    expect(
      () => ZatcaClient(Environment.production, maxResponseBytes: 0),
      throwsA(isA<InvalidInputException>()),
    );
    expect(
      () => ZatcaClient(Environment.production, connectTimeout: Duration.zero),
      throwsArgumentError,
    );
    expect(
      () => ZatcaClient(
        Environment.production,
        connectTimeout: const Duration(seconds: 1),
        httpClient: TrackingClient((_) => throw UnsupportedError('unused')),
      ),
      throwsArgumentError,
    );
  });

  group('response limit', () {
    Future<T> limitedTo<T>(
      int limit,
      Future<T> Function(ZatcaClient) call,
    ) async {
      final client = ZatcaClient(
        Environment.nonProduction,
        maxResponseBytes: limit,
        endpoint: Uri.parse('http://127.0.0.1:${server.port}'),
      );
      try {
        return await call(client);
      } finally {
        client.dispose();
      }
    }

    Future<ValidationResponse> limited(int limit) => limitedTo(limit, report);

    Matcher tooLarge(int limit, {int status = 200}) => throwsA(
      isA<NetworkException>().having((e) => e.details, 'details', {
        'type': 'api_response_too_large',
        'http_status': status,
        'limit': limit,
        'transient': false,
        'unsent': false,
        'resend_to_confirm': status == 200,
      }),
    );

    test('includes the limit itself', () async {
      final response = await limited(accepted.length);
      expect(response.outcome, InvoiceOutcome.accepted);
      await expectLater(
        limited(accepted.length - 1),
        tooLarge(accepted.length - 1),
      );
    });

    test('covers an announced size', () async {
      respond = (response) async {
        response
          ..statusCode = 200
          ..contentLength = 1000000;
        response.write('{');
        await response.flush();
      };
      await expectLater(limited(2000), tooLarge(2000));
    });

    test('covers an endless chunked body', () async {
      respond = (response) =>
          response.addStream(Stream.periodic(Duration.zero, (_) => [32, 32]));
      await expectLater(limited(2000), tooLarge(2000));
    });

    test('keeps the meaning of a credential error', () async {
      Future<Object> exchange(ZatcaClient client) =>
          client.requestProductionCsid(compliance);
      Future<Object> renew(ZatcaClient client) => client.renewCsid(
        credentials,
        CsrProperties.parse(
          csrProperties,
        ).build(SigningKey.generate(), Environment.nonProduction),
        '123345',
      );
      answer(401, 'x' * 5000);
      await expectLater(
        limitedTo(1000, renew),
        throwsA(isA<UnauthorizedException>()),
      );
      await expectLater(
        limitedTo(1000, exchange),
        throwsA(isA<UnauthorizedException>()),
      );
      await expectLater(limited(1000), throwsA(isA<UnauthorizedException>()));
      answer(400, 'x' * 5000);
      await expectLater(limited(1000), tooLarge(1000, status: 400));
      answer(200, 'x' * 5000);
      await expectLater(limitedTo(1000, exchange), tooLarge(1000));
      // A renewal has an OTP, which ZATCA takes once: it cannot be sent again.
      answer(428, 'x' * 5000);
      await expectLater(
        limitedTo(1000, renew),
        throwsA(
          isA<NetworkException>().having((e) => e.details, 'details', {
            'type': 'api_credentials_response_lost',
            'http_status': 428,
            'message': 'the response is larger than 1000 bytes',
            'transient': false,
            'unsent': false,
            'resend_to_confirm': false,
          }),
        ),
      );
    });
  });

  group('send', () {
    late ZatcaClient client;
    setUp(() {
      client = ZatcaClient(
        Environment.nonProduction,
        endpoint: Uri.parse('http://127.0.0.1:${server.port}'),
        timeout: const Duration(milliseconds: 500),
      );
    });
    tearDown(() => client.dispose());

    TypeMatcher<FatooraException> failure(
      int? status, {
      required bool transient,
    }) => isA<FatooraException>()
        .having((e) => e.httpStatus, 'httpStatus', status)
        .having((e) => e.isTransient, 'isTransient', transient)
        .having((e) => e.isUnsent, 'isUnsent', false);

    test('keeps the response as it arrived', () async {
      respond = (response) async {
        response
          ..statusCode = 503
          ..headers.set('Retry-After', '30')
          ..headers.set('X-Request-Id', 'abc-1')
          ..add([0xFF, 0, 1]);
        await response.close();
      };
      final request = client.prepareReportSimplifiedInvoice(
        signedInvoice(),
        credentials,
      );
      final response = await client.send(request);
      expect(response.status, 503);
      expect(response.body, [0xFF, 0, 1]);
      expect(response.headers['x-request-id'], 'abc-1');
      expect(response.retryAfter, const Duration(seconds: 30));
      expect(response.isComplete, isTrue);
      expect(
        () => request.decodeResponse(response),
        throwsA(
          failure(503, transient: true).having(
            (e) => e.retryAfter,
            'retryAfter',
            const Duration(seconds: 30),
          ),
        ),
      );
      // The request is still the caller's, so it can be sent again.
      respond = (response) async {
        response.write(accepted);
        await response.close();
      };
      final repeated = await client.send(request);
      expect(repeated.retryAfter, isNull);
      expect(request.decodeResponse(repeated).outcome, InvoiceOutcome.accepted);
      request.dispose();
    });

    test('keeps what arrived of a body', () async {
      Future<void> partial(HttpResponse response, int status) async {
        response
          ..statusCode = status
          ..bufferOutput = false
          ..contentLength = 1000
          ..write(accepted);
        await response.flush();
      }

      for (final (status, cut) in [(200, true), (200, false), (400, false)]) {
        respond = (response) async {
          if (!cut) return partial(response, status);
          final socket = await response.detachSocket(writeHeaders: false);
          socket.write(
            'HTTP/1.1 $status Test\r\nContent-Length: 1000\r\n\r\n$accepted',
          );
          await socket.flush();
          socket.destroy();
        };
        final request = client.prepareReportSimplifiedInvoice(
          signedInvoice(),
          credentials,
        );
        final response = await client.send(request);
        expect(response.isComplete, isFalse);
        expect(utf8.decode(response.body), accepted);
        expect(
          () => request.decodeResponse(response),
          throwsA(
            failure(status, transient: true).having(
              (e) => e.shouldResendToConfirm,
              'shouldResendToConfirm',
              status == 200, // A refusal is one without its message too.
            ),
          ),
        );
        request.dispose();
      }
      // Without its body, an error status still says enough about credentials.
      for (final (status, matcher) in [
        (401, isA<UnauthorizedException>()),
        (429, isA<ApiException>()),
      ]) {
        respond = (response) => partial(response, status);
        await expectLater(
          client.requestProductionCsid(compliance),
          throwsA(matcher.having((e) => e.httpStatus, 'httpStatus', status)),
        );
      }
    });

    test('caps a very long wait', () async {
      respond = (response) async {
        response
          ..statusCode = 429
          ..headers.set('Retry-After', '9999999999999');
        await response.close();
      };
      await expectLater(
        report(client),
        throwsA(
          failure(429, transient: true).having(
            (e) => e.retryAfter,
            'retryAfter',
            const Duration(seconds: 0xFFFFFFFF),
          ),
        ),
      );
    });

    test('says that a wrong input was not sent', () async {
      final properties = CsrProperties.parse(csrProperties);
      final csr = properties.build(
        SigningKey.generate(),
        Environment.nonProduction,
      );
      await expectLater(
        client.requestComplianceCsid(csr, '12\u00003'),
        throwsA(
          isA<InvalidInputException>()
              .having((e) => e.isUnsent, 'isUnsent', isTrue)
              .having((e) => e.isTransient, 'isTransient', isFalse),
        ),
      );
      expect(received, isEmpty);
      expect(
        () => SignedInvoice.fromXml('<nope/>'),
        throwsA(
          isA<FatooraException>().having(
            (e) => e.isUnsent,
            'isUnsent',
            isFalse,
          ),
        ),
      );
    });

    test('an address below another is not the same address', () async {
      ZatcaClient at(String path) {
        final client = ZatcaClient(
          Environment.nonProduction,
          endpoint: Uri.parse('http://127.0.0.1:9$path'),
          httpClient: MockClient((_) async => http.Response('{}', 500)),
        );
        addTearDown(client.dispose);
        return client;
      }

      final (outer, inner) = (at('/api'), at('/api/simulation'));
      for (final (from, to) in [(outer, inner), (inner, outer)]) {
        final request = from.prepareRequestProductionCsid(compliance);
        await expectLater(
          to.send(request),
          throwsA(
            isA<InvalidInputException>().having(
              (e) => e.details['reason'],
              'reason',
              'endpoint_mismatch',
            ),
          ),
        );
        expect((await from.send(request)).status, 500);
        request.dispose();
      }
    });

    test('does not send a request that was prepared for another address', () {
      final other = ZatcaClient(Environment.nonProduction);
      addTearDown(other.dispose);
      final request = other.prepareRequestProductionCsid(compliance);
      expect(
        client.send(request),
        throwsA(
          isA<InvalidInputException>()
              .having((e) => e.details['reason'], 'reason', 'endpoint_mismatch')
              .having((e) => e.isUnsent, 'isUnsent', isTrue)
              .having((e) => e.httpStatus, 'httpStatus', isNull)
              .having((e) => e.retryAfter, 'retryAfter', isNull),
        ),
      );
    });
  });

  group('transport failures', () {
    test('refused connections', () async {
      final port = server.port;
      await server.close(force: true);
      await expectLater(
        withClient(
          report,
          connection: () => Socket.connect(InternetAddress.loopbackIPv4, port),
        ),
        networkError('ZATCA request failed', transient: true),
      );
    });

    test('bodies cut short', () async {
      respond = (response) async {
        final socket = await response.detachSocket(writeHeaders: false);
        socket.write('HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n{');
        await socket.flush();
        socket.destroy();
      };
      await expectLater(withClient(report), throwsA(isA<NetworkException>()));
      // The status counts without the body too: a refusal stays one.
      for (final (status, resend) in [(200, true), (400, false)]) {
        final client = ZatcaClient(
          Environment.nonProduction,
          httpClient: TrackingClient(
            (_) async => http.StreamedResponse(
              Stream.error(http.ClientException('cut')),
              status,
            ),
          ),
        );
        await expectLater(
          report(client),
          networkError(
            'Could not read the ZATCA response',
            transient: true,
            resend: resend,
          ),
        );
      }
    });

    test('a request with an OTP cannot be sent again', () async {
      Csr csr() => CsrProperties.parse(
        csrProperties,
      ).build(SigningKey.generate(), Environment.nonProduction);
      final withOtp = <Future<Object> Function(ZatcaClient)>[
        (client) => client.requestComplianceCsid(csr(), '123345'),
        (client) => client.renewCsid(credentials, csr(), '123345'),
      ];
      Future<Object> exchange(ZatcaClient client) =>
          client.requestProductionCsid(compliance);
      Matcher lost(int? status, String message) => throwsA(
        isA<NetworkException>()
            .having(
              (e) => e.details['type'],
              'type',
              'api_credentials_response_lost',
            )
            .having((e) => e.httpStatus, 'httpStatus', status)
            .having((e) => e.details['message'], 'message', contains(message))
            .having((e) => e.isTransient, 'isTransient', isFalse)
            .having((e) => e.isUnsent, 'isUnsent', isFalse)
            .having((e) => e.shouldResendToConfirm, 'resend', isFalse)
            .having(
              (e) => '$e ${e.details}',
              'secrets',
              isNot(contains('SECRET')),
            ),
      );
      ZatcaClient failing() => ZatcaClient(
        Environment.nonProduction,
        httpClient: TrackingClient(
          (_) async => throw http.ClientException('no answer'),
        ),
      );
      ZatcaClient cut() => ZatcaClient(
        Environment.nonProduction,
        httpClient: TrackingClient(
          (_) async => http.StreamedResponse(
            Stream.error(http.ClientException('cut')),
            200,
          ),
        ),
      );
      for (final call in withOtp) {
        await expectLater(call(failing()), lost(null, 'no answer'));
        await expectLater(call(cut()), lost(200, 'cut'));
      }
      // The exchange for production credentials has no OTP.
      await expectLater(
        exchange(failing()),
        networkError('ZATCA request failed', transient: true),
      );
      await expectLater(
        exchange(cut()),
        networkError('Could not read the ZATCA response', transient: true),
      );
    });

    test('programming errors in a supplied client are not hidden', () async {
      final client = ZatcaClient(
        Environment.nonProduction,
        httpClient: TrackingClient((_) => throw UnsupportedError('bug')),
      );
      await expectLater(report(client), throwsUnsupportedError);
    });
  });

  group('dispose', () {
    test('stops running requests and closes its own client', () async {
      final arrived = Completer<void>();
      final closed = Completer<void>();
      respond = (response) async {
        final socket = await response.detachSocket(writeHeaders: false);
        socket.listen(null, onDone: closed.complete, onError: (_) {});
        arrived.complete();
      };
      await withClient((client) async {
        final request = report(client);
        final stopped = expectLater(
          request,
          networkError('disposed during a request', transient: false),
        );
        await arrived.future;
        client.dispose();
        client.dispose();
        await stopped;
        await closed.future.timeout(const Duration(seconds: 2));
        await expectLater(report(client), throwsStateError);
      });
    });

    test('leaves a supplied client open', () async {
      final cancelled = Completer<void>();
      final late = Completer<http.StreamedResponse>();
      final supplied = TrackingClient((_) => late.future);
      final client = ZatcaClient(
        Environment.nonProduction,
        httpClient: supplied,
      );
      final stopped = expectLater(
        report(client),
        networkError('disposed', transient: false),
      );
      client.dispose();
      await stopped;
      expect(supplied.closed, isFalse);
      // A response that arrives anyway is dropped, not leaked.
      late.complete(
        http.StreamedResponse(
          StreamController<List<int>>(onCancel: cancelled.complete).stream,
          200,
        ),
      );
      await cancelled.future.timeout(const Duration(seconds: 2));
    });
  });

  group('a standard invoice while clearance is disabled', () {
    SignedInvoice standard() =>
        newSigner().sign(FinalizedInvoice.fromXml(standardXml));
    Matcher plainApiError(int status) => throwsA(
      isA<ApiException>()
          .having((e) => e.runtimeType, 'type', ApiException)
          .having((e) => e.httpStatus, 'httpStatus', status),
    );

    /// What an application does: clear, then report if ZATCA asks for it.
    Future<ValidationResponse> submit(
      ZatcaClient client,
      SignedInvoice it,
    ) async {
      try {
        return await client.clearStandardInvoice(it, credentials);
      } on ClearanceDisabledException catch (error) {
        expect(error, isA<ApiException>());
        expect('$error', startsWith('ClearanceDisabledException: '));
        expect(
          [error.httpStatus, error.isTransient, error.isUnsent],
          [303, false, false],
        );
        return client.reportStandardInvoice(it, credentials);
      }
    }

    void answers(Map<String, (int, String)> byPath) {
      respond = (response) async {
        final (status, body) = byPath[received.last.path]!;
        response.statusCode = status;
        response.write(body);
        await response.close();
      };
    }

    const clearance = '/e-invoicing/developer-portal/invoices/clearance/single';
    const reporting = '/e-invoicing/developer-portal/invoices/reporting/single';

    test('is reported when the caller asks for it', () async {
      answers({
        clearance: (303, clearanceDisabled),
        reporting: (200, accepted),
      });
      final invoice = standard();
      final response = await withClient((client) => submit(client, invoice));
      expect(
        [for (final request in received) request.path],
        [clearance, reporting],
      );
      expect(received[1].body, received[0].body);
      expect(
        [for (final it in received) it.headers.value('Clearance-Status')],
        ['1', '0'],
      );
      expect(response.outcome, InvoiceOutcome.accepted);
      expect(response.clearedInvoiceXml, isNull);
      expect(
        () => response.matchClearedInvoice(invoice),
        throwsA(
          isA<ClearedInvoiceException>().having(
            (e) => e.reason,
            'reason',
            'not_clearance',
          ),
        ),
      );
    });

    test('the sandbox can answer as if clearance were disabled', () async {
      answers({
        clearance: (303, clearanceDisabled),
        reporting: (200, accepted),
      });
      final client = ZatcaClient(
        Environment.nonProduction,
        endpoint: Uri.parse(
          'http://127.0.0.1:${server.port}/e-invoicing/developer-portal',
        ),
        disableSandboxClearance: true,
      );
      addTearDown(client.dispose);
      await submit(client, standard());
      await report(client);
      // Only the clearance has another header than usual.
      expect(
        [for (final it in received) it.headers.value('Clearance-Status')],
        ['0', '0', '0'],
      );

      for (final environment in [
        Environment.simulation,
        Environment.production,
      ]) {
        expect(
          () => ZatcaClient(environment, disableSandboxClearance: true),
          throwsA(
            isA<InvalidInputException>().having(
              (e) => e.details['reason'],
              'reason',
              'sandbox_only',
            ),
          ),
        );
      }
    });

    test('is not reported after any other answer', () async {
      for (final (status, body) in [
        (303, ''),
        (303, '{"message":"See other"}'),
        (400, clearanceDisabled),
      ]) {
        received.clear();
        answers({clearance: (status, body), reporting: (200, accepted)});
        await expectLater(
          withClient((client) => submit(client, standard())),
          plainApiError(status),
        );
        expect(received, hasLength(1));
      }
    });

    test('leads to no third request', () async {
      answers({
        clearance: (303, clearanceDisabled),
        reporting: (303, clearanceDisabled),
      });
      await expectLater(
        withClient((client) => submit(client, standard())),
        plainApiError(303),
      );
      expect(received, hasLength(2));
    });

    test('has a prepared request of its own', () {
      final client = ZatcaClient(Environment.nonProduction);
      final request = client.prepareReportStandardInvoice(
        standard(),
        credentials,
      );
      expect(request.operation, InvoiceOperation.standardReporting);
      expect(
        () => request.decodeResponse(answered(409, [])),
        plainApiError(409),
      );
      expect(
        () => client.prepareReportStandardInvoice(signedInvoice(), credentials),
        throwsA(isA<InvalidInputException>()),
      );
      request.dispose();
      client.dispose();
    });
  });

  test('prepared requests work with another transport', () {
    final client = ZatcaClient(Environment.nonProduction);
    final request = client.prepareReportSimplifiedInvoice(
      signedInvoice(),
      credentials,
    );
    client.dispose();
    expect(request.method, 'POST');
    expect(request.url.scheme, 'https');
    expect(request.operation, InvoiceOperation.reporting);
    expect(request.environment, Environment.nonProduction);
    expect(utf8.decode(request.body), contains('invoiceHash'));
    expect(
      request.decodeResponse(answered(200, utf8.encode(accepted))).outcome,
      InvoiceOutcome.accepted,
    );
    expect(() => request.decodeResponse(answered(-1, [])), throwsRangeError);
    expect(
      () => request.decodeResponse(answered(400, utf8.encode('bad response'))),
      throwsA(isA<FatooraException>()),
    );
    request.dispose();
    request.dispose();
    expect(() => request.decodeResponse(answered(200, [])), throwsStateError);
  });

  test('a stored incomplete response is decoded without its request', () {
    final accepted = utf8.encode(
      '{"validationResults":{"status":"PASS"},"clearanceStatus":"CLEARED"}',
    );
    ValidationResponse decode(
      InvoiceOperation operation,
      int status,
      List<int> body, {
      Map<String, String> headers = const {},
      bool isComplete = true,
    }) => ValidationResponse.decodeResponse(
      operation,
      ZatcaHttpResponse(
        status: status,
        headers: headers,
        body: body,
        isComplete: isComplete,
      ),
    );
    expect(
      decode(InvoiceOperation.clearance, 200, accepted).outcome,
      InvoiceOutcome.accepted,
    );
    expect(
      decode(InvoiceOperation.clearance, 208, []).outcome,
      InvoiceOutcome.duplicate,
    );
    // Not the whole answer, even if it looks like one.
    for (final (status, body) in [
      (200, accepted),
      (208, <int>[]),
      (208, accepted),
    ]) {
      expect(
        () =>
            decode(InvoiceOperation.clearance, status, body, isComplete: false),
        throwsA(
          isA<NetworkException>()
              .having((e) => e.httpStatus, 'httpStatus', status)
              .having((e) => e.message, 'message', contains('incomplete'))
              .having((e) => e.shouldResendToConfirm, 'resend', isTrue),
        ),
      );
    }
    // A stored answer keeps why it is incomplete: too large is another exception
    // than broken off, and the same request gets it again.
    final tooLarge = ZatcaHttpResponse(
      status: 200,
      headers: const {},
      body: accepted,
      exceededLimit: 16,
    );
    expect((tooLarge.isComplete, tooLarge.exceededLimit), (false, 16));
    final cut = ZatcaHttpResponse(
      status: 200,
      headers: const {},
      body: accepted,
      isComplete: false,
    );
    expect((cut.isComplete, cut.exceededLimit), (false, null));
    ZatcaHttpResponse restart(ZatcaHttpResponse response) => ZatcaHttpResponse(
      status: response.status,
      headers: {
        if (response.retryAfter case final wait?)
          'retry-after': '${wait.inSeconds}',
      },
      body: response.body,
      isComplete: response.isComplete,
      exceededLimit: response.exceededLimit,
    );
    for (final (response, transient) in [
      (tooLarge, false),
      (restart(tooLarge), false),
      (cut, true),
      (restart(cut), true),
    ]) {
      expect(
        () => ValidationResponse.decodeResponse(
          InvoiceOperation.clearance,
          response,
        ),
        throwsA(
          isA<NetworkException>()
              .having((e) => e.isTransient, 'transient', transient)
              .having((e) => e.shouldResendToConfirm, 'resend', isTrue),
        ),
      );
    }
    expect(
      () => ZatcaHttpResponse(
        status: 200,
        headers: const {},
        body: accepted,
        exceededLimit: -1,
      ),
      throwsA(isA<Error>()),
    );
    // This status says enough, and the headers say how long to wait.
    expect(
      () => decode(
        InvoiceOperation.reporting,
        503,
        utf8.encode('{'),
        headers: {'Retry-After': '7'},
        isComplete: false,
      ),
      throwsA(
        isA<ApiException>()
            .having((e) => e.httpStatus, 'httpStatus', 503)
            .having(
              (e) => e.retryAfter,
              'retryAfter',
              const Duration(seconds: 7),
            ),
      ),
    );
  });

  test('a response from another HTTP client keeps its headers', () {
    final client = ZatcaClient(Environment.nonProduction);
    addTearDown(client.dispose);
    final request = client.prepareReportSimplifiedInvoice(
      signedInvoice(),
      credentials,
    );
    addTearDown(request.dispose);
    final body = utf8.encode('later');
    final response = ZatcaHttpResponse(
      status: 429,
      headers: {'Retry-After': '120'},
      body: body,
    );
    expect(response.headers, {'retry-after': '120'});
    expect((response.status, response.isComplete), (429, true));
    expect(response.retryAfter, const Duration(seconds: 120));
    expect(
      () => request.decodeResponse(response),
      throwsA(
        isA<ApiException>().having(
          (error) => error.retryAfter,
          'retryAfter',
          const Duration(seconds: 120),
        ),
      ),
    );
    // Code for 0.8 passes only these two, which do not say how long to wait.
    expect(
      // ignore: deprecated_member_use_from_same_package
      () => request.decode(429, body),
      throwsA(
        isA<ApiException>().having((e) => e.retryAfter, 'retryAfter', isNull),
      ),
    );
    expect(
      () => ZatcaHttpResponse(status: 70000, headers: {}, body: body),
      throwsRangeError,
    );
    // Bytes from `dart:io` are often a plain list, as `decode` takes them.
    final collected = ZatcaHttpResponse(
      status: 200,
      headers: {},
      body: <int>[...body],
    );
    expect(collected.body, isA<Uint8List>());
    expect(collected.body, body);
    expect(
      () => ZatcaHttpResponse(status: 200, headers: {}, body: [256]),
      throwsArgumentError,
    );
  });

  // Dart's own HTTP client sends here, and not the Rust client that
  // interop/consumer tests.
  test('a lost answer is resolved by sending the same document', () async {
    var answers = 0;
    respond = (response) async {
      if (++answers == 1) {
        // ZATCA keeps the invoice, but the answer is lost.
        (await response.detachSocket(writeHeaders: false)).destroy();
        return;
      }
      response.statusCode = 409;
      response.write(
        '{"validationResults":{"status":"PASS"},"reportingStatus":"NOT_REPORTED"}',
      );
      await response.close();
    };
    // Only text and bytes survive from one run of the program to the next.
    final issued = SignedInvoice.fromXml(issuedXml);
    issued.validateForIssuance(ChainPosition.first()).dispose();
    final submission = issued.toSubmissionJson();
    issued.dispose();
    Future<(String, int, List<int>)> submit() => withClient((client) async {
      final request = client.prepareReportSimplifiedInvoice(
        SignedInvoice.fromSubmissionJson(submission),
        credentials,
      );
      try {
        final response = await client.send(request);
        expect(response.isComplete, isTrue);
        return (request.operation!.name, response.status, response.body);
      } finally {
        request.dispose();
      }
    });

    await expectLater(
      submit(),
      throwsA(
        isA<NetworkException>()
            .having((error) => error.httpStatus, 'httpStatus', isNull)
            .having((error) => error.isUnsent, 'isUnsent', isFalse)
            .having((error) => error.isTransient, 'isTransient', isTrue)
            .having((error) => error.shouldResendToConfirm, 'resend', isTrue),
      ),
    );
    expect(received, hasLength(1)); // It was not sent again by itself.
    final (operation, status, body) = await submit();
    expect(
      [for (final request in received) utf8.decode(request.body)],
      [submission, submission],
    );
    final answer = ValidationResponse.decodeResponse(
      InvoiceOperation.values.byName(operation),
      answered(status, body),
    );
    expect(answer.outcome, InvoiceOutcome.duplicate);
    expect(answer.httpStatus, 409);
    answer.ensureAccepted();
  });

  test('a language is understood or refused', () {
    final client = ZatcaClient(Environment.nonProduction);
    addTearDown(client.dispose);
    PreparedRequest<ValidationResponse> prepare(String? language) =>
        client.prepareReportSimplifiedInvoice(
          signedInvoice(),
          credentials,
          acceptLanguage: language,
        );
    for (final (language, sent) in [
      (null, 'en'),
      ('en-US', 'en'),
      ('AR', 'ar'),
      ('ar-SA', 'ar'),
    ]) {
      final request = prepare(language);
      expect(request.headers['accept-language'], sent);
      request.dispose();
    }
    expect(
      () => prepare('fr'),
      throwsA(
        isA<InvalidInputException>().having(
          (error) => error.details['reason'],
          'reason',
          'unsupported_language',
        ),
      ),
    );
  });

  test('the isolate stays responsive while a request runs', () async {
    respond = (response) async {
      await Future<void>.delayed(const Duration(milliseconds: 500));
      response.write(accepted);
      await response.close();
    };
    var ticks = 0;
    final timer = Timer.periodic(
      const Duration(milliseconds: 20),
      (_) => ticks++,
    );
    await withClient(report);
    timer.cancel();
    expect(ticks, greaterThan(10));
  });
}
