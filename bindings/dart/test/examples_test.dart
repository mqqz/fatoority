import 'dart:convert';

import 'package:fatoority/fatoority.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:test/test.dart';

import '../example/api.dart' as api;
import '../example/csr.dart' as csr;
import '../example/example.dart' as example;
import '../example/qr.dart' as qr;
import '../example/recovery.dart' as recovery;
import '../example/renewal.dart' as renewal;
import '../example/signing.dart' as signing;
import '../example/validation.dart' as validation;
import 'fixtures.dart';

final certificatePem = Certificate.fromDer(certificateDer).toPem();
final keyPem = SigningKey.fromDer(privateKeyDer).toPem();

ZatcaClient client(Map<String, (int, Object)> answers) => ZatcaClient(
  Environment.nonProduction,
  httpClient: MockClient((request) async {
    final (status, body) = answers.entries
        .firstWhere((entry) => request.url.path.endsWith(entry.key))
        .value;
    return http.Response(jsonEncode(body), status);
  }),
);

void main() {
  test('build, sign and validate', () async {
    final position = ChainPosition.first();
    final invoice = example.buildInvoice(position);
    expect(invoice.totals.taxInclusive, Decimal.parse('24.15'));
    final xml = example.signAndValidate(invoice, newSigner(), position);
    expect(await validation.validateInvoice(xml), isFalse);
    expect(qr.readQr(xml), isNotEmpty);
  });

  test('CSR', () {
    final result = csr.createCsr(csrProperties, Environment.simulation);
    expect(result.csrPem, contains('CERTIFICATE REQUEST'));
    expect(result.keyPem, contains('PRIVATE KEY'));
  });

  test('a stored response is read in a second run', () {
    addTearDown(() {
      for (final file in [recovery.bodyFile, recovery.detailsFile]) {
        if (file.existsSync()) file.deleteSync();
      }
    });
    expect(recovery.main, prints(startsWith('Stored the answer.')));
    expect(recovery.main, prints('Outcome: accepted\nWarning: BR-KSA-98\n'));
  });

  test('signing', () async {
    final signed = signing.signInvoice(invoiceXml, certificatePem, keyPem);
    final software = SignedInvoice.fromXml(signed);
    final external = await signing.signWithExternalKey(
      invoiceXml,
      certificatePem,
      (prehash) async => base64.decode(software.signature),
    );
    // Two signings differ only in the time. The QR code has the hash,
    // signature and key.
    expect(SignedInvoice.fromXml(external).qrCode, software.qrCode);
    expect(validation.describeFailure(signed), startsWith('signed by '));
    expect(validation.describeFailure('<bad'), startsWith('xml: '));
  });

  test('API', () async {
    const accepted = {
      'validationResults': {'status': 'PASS'},
      'reportingStatus': 'REPORTED',
    };
    final issued = {
      'requestID': 1,
      'binarySecurityToken': securityToken,
      'secret': 'secret',
    };
    final clearance =
        jsonDecode(utf8.decode(syntheticClearance)) as Map<String, Object?>;
    final onboarding = client({
      '/compliance': (200, issued),
      '/compliance/invoices': (200, accepted),
      '/production/csids': (200, issued),
      '/reporting/single': (200, accepted),
      '/clearance/single': (200, clearance),
    });
    final key = SigningKey.fromDer(privateKeyDer);
    final request = CsrProperties.parse(
      csrProperties,
    ).build(key, Environment.nonProduction);
    final credentials = await api.onboard(onboarding, request, key, '123456', [
      FinalizedInvoice.fromXml(invoiceXml),
    ]);
    final signer = api.createSigner(credentials, key);
    final at = DateTime.utc(2026, 12, 23, 9);
    expect(
      signer.signAt(FinalizedInvoice.fromXml(invoiceXml), at).xml,
      newSigner().signAt(FinalizedInvoice.fromXml(invoiceXml), at).xml,
    );
    expect(
      await api.reportInvoice(onboarding, signedInvoice(), credentials),
      isTrue,
    );
    expect(
      await api.clearInvoice(
        onboarding,
        SignedInvoice.fromXml(submittedXml),
        credentials,
      ),
      utf8.decode(base64.decode(clearance['clearedInvoice'] as String)),
    );
    expect(
      await api.reportInvoice(
        client({
          '/reporting/single': (503, {'error': 'busy'}),
        }),
        signedInvoice(),
        credentials,
      ),
      isFalse,
    );
  });

  test('renewal', () async {
    Map<String, Object> issued(String token, String disposition) => {
      'requestID': 1,
      'dispositionMessage': disposition,
      'binarySecurityToken': token,
      'secret': 'secret',
    };
    final current = ProductionCsid(
      environment: Environment.nonProduction,
      binarySecurityToken: 'current',
      secret: 'secret',
    );
    final request = CsrProperties.parse(
      csrProperties,
    ).build(SigningKey.generate(), Environment.nonProduction);

    // PATCH renews and POST issues at the same address.
    ZatcaClient answering(int status, List<String> calls) => ZatcaClient(
      Environment.nonProduction,
      httpClient: MockClient((request) async {
        final call = '${request.method} ${request.url.pathSegments.last}';
        calls.add(call);
        final (code, body) = switch (call) {
          'PATCH csids' => (
            status,
            issued('renewed', status == 428 ? 'NOT_COMPLIANT' : 'ISSUED'),
          ),
          'POST invoices' => (
            200,
            {
              'validationResults': {'status': 'PASS'},
            },
          ),
          _ => (200, issued('final', 'ISSUED')),
        };
        return http.Response(jsonEncode(body), code);
      }),
    );
    Future<String> renew(int status, List<String> calls) async {
      final credentials = await renewal.renew(
        answering(status, calls),
        current,
        request,
        '123456',
        (compliance) {
          expect(compliance.binarySecurityToken, 'renewed');
          return [signedInvoice()];
        },
      );
      return credentials.binarySecurityToken;
    }

    final calls = <String>[];
    expect(await renew(428, calls), 'final');
    expect(calls, ['PATCH csids', 'POST invoices', 'POST csids']);
    expect(await renew(200, []), 'renewed');
  });
}
