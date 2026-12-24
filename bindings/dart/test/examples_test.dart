import 'dart:convert';

import 'package:fatoority/fatoority.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:test/test.dart';

import '../example/api.dart' as api;
import '../example/csr.dart' as csr;
import '../example/example.dart' as example;
import '../example/qr.dart' as qr;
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
    final invoice = example.buildInvoice(
      previousInvoiceHash: previousInvoiceHash,
    );
    expect(invoice.totals.taxInclusive, Decimal.parse('24.15'));
    final xml = await example.signAndValidate(
      invoice,
      newSigner(),
      previousInvoiceHash: previousInvoiceHash,
    );
    expect(await validation.validateInvoice(xml), isFalse);
    expect(qr.readQr(xml), isNotEmpty);
  });

  test('CSR', () {
    final result = csr.createCsr(csrProperties, Environment.simulation);
    expect(result.csrPem, contains('CERTIFICATE REQUEST'));
    expect(result.keyPem, contains('PRIVATE KEY'));
  });

  test('signing', () async {
    final signed = signing.signInvoice(invoiceXml, certificatePem, keyPem);
    final signature = SignedInvoice.fromXml(signed).signature;
    expect(
      await signing.signWithExternalKey(
        invoiceXml,
        certificatePem,
        (prehash) async => base64.decode(signature),
      ),
      signed,
    );
    expect(validation.describeFailure(signed), startsWith('signed by '));
    expect(validation.describeFailure('<bad'), startsWith('xml: '));
  });

  test('API', () async {
    const accepted = {
      'validationResults': {'status': 'PASS'},
      'reportingStatus': 'REPORTED',
    };
    const issued = {
      'requestID': 1,
      'binarySecurityToken': 'token',
      'secret': 'secret',
    };
    final onboarding = client({
      '/compliance': (200, issued),
      '/compliance/invoices': (200, accepted),
      '/production/csids': (200, issued),
      '/reporting/single': (200, accepted),
      '/clearance/single': (
        200,
        {
          'validationResults': {'status': 'PASS'},
          'clearanceStatus': 'CLEARED',
          'clearedInvoice': base64.encode(utf8.encode('<Invoice/>')),
        },
      ),
    });
    final request = CsrProperties.parse(
      csrProperties,
    ).build(SigningKey.generate(), Environment.nonProduction);
    final credentials = await api.onboard(onboarding, request, '123456', [
      signedInvoice(),
    ]);
    expect(
      await api.reportInvoice(onboarding, signedInvoice(), credentials),
      isTrue,
    );
    final standard = newSigner().sign(FinalizedInvoice.fromXml(standardXml));
    expect(
      await api.clearInvoice(onboarding, standard, credentials),
      '<Invoice/>',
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
}
