// One simplified invoice: create, sign, validate, report, inspect the result.
import 'dart:convert';
import 'dart:io';

import 'package:fatoority/fatoority.dart';
import 'package:uuid/uuid.dart';

const sandbox = Environment.nonProduction; // Integration Sandbox only.

String required(String name) {
  final value = Platform.environment[name]?.trim() ?? '';
  if (value.isEmpty) throw StateError('Set $name first');
  return value;
}

String pretty(Object? value) =>
    const JsonEncoder.withIndent('  ').convert(value);

void saveJson(String path, Object? value) =>
    File(path).writeAsStringSync('${pretty(value)}\n');

List<Object> messages(List<ValidationMessage> items) => [
  for (final item in items) {'code': item.code, 'message': item.message},
];

void handleResponse(ValidationResponse response, String output) {
  final results = response.validationResults;
  final summary = {
    'http_status': response.httpStatus,
    'outcome': response.outcome.name,
    'reporting_status': response.reportingStatusRaw,
    'validation_status': results.statusRaw,
    'info': messages(results.infos),
    'warnings': messages(results.warnings),
    'errors': messages(results.errors),
  };
  saveJson('$output/response.json', summary);
  print(pretty(summary));
  response.ensureAccepted(); // A successful HTTP status alone is insufficient.
  print('Sandbox reporting accepted. Keep any warnings in response.json.');
}

/// The place after the last invoice of this device. [last] is null if there is none.
ChainPosition positionAfter(Map<String, dynamic>? last) => last == null
    ? ChainPosition.first()
    : ChainPosition.after(
        int.parse(last['counter'] as String),
        last['hash'] as String,
      );

/// Checks the invoice strictly and keeps the report, or every finding if a check fails.
void validate(SignedInvoice signed, ChainPosition position, String path) {
  try {
    final validated = signed.validateForIssuance(position);
    saveJson(path, validated.report.toJson());
    validated.dispose();
  } on IssuanceValidationException catch (error) {
    saveJson(path, error.details);
    rethrow;
  }
}

FinalizedInvoice buildInvoice(
  Map<String, dynamic> data,
  String uuid,
  ChainPosition position,
) {
  final seller = data['seller'] as Map<String, dynamic>;
  final builder = InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
    ..setId(data['invoice_id'] as String)
    ..setUuid(uuid)
    ..setIssueDateTime(DateTime.now())
    ..setCurrency('SAR')
    ..setChainPosition(position)
    ..setVatCategory(VatCategory.standard)
    ..setSeller(
      name: seller['name'] as String,
      vatId: seller['vat_id'] as String,
      otherId: seller['crn'] as String,
      scheme: 'CRN',
      address: Address(
        countryCode: 'SA',
        city: seller['city'] as String,
        street: seller['street'] as String,
        buildingNumber: seller['building_number'] as String,
        postalCode: seller['postal_code'] as String,
        additionalNumber: seller['additional_number'] as String,
        district: seller['district'] as String,
      ),
    )
    ..addPaymentMeans(PaymentMeans('10'))
    ..addLineItem(
      description: 'دفتر',
      quantity: Decimal.fromInt(2),
      unitCode: 'PCE',
      unitPrice: Decimal.fromInt(50),
      vatRate: Decimal.fromInt(15),
      category: VatCategory.standard,
    );
  return builder.build();
}

Future<void> run(String inputPath, {required bool submit}) async {
  // Read credentials before creating an invoice; never write them into artifacts.
  final certificate = File(required('ZATCA_CERT_PATH')).readAsStringSync();
  final key = File(required('ZATCA_KEY_PATH')).readAsStringSync();
  final credentials = submit
      ? ProductionCsid(
          environment: sandbox,
          binarySecurityToken: required('ZATCA_TOKEN'),
          secret: required('ZATCA_SECRET'),
        )
      : null;
  final data =
      jsonDecode(File(inputPath).readAsStringSync()) as Map<String, dynamic>;
  final uuid = const Uuid().v4();
  final output = 'runs/$uuid';
  Directory(output).createSync(recursive: true);
  print('Artifacts: $output');
  final state = <String, Object?>{
    'uuid': uuid,
    'invoice_id': data['invoice_id'],
    'stage': 'create',
    'submitted': false,
  };
  saveJson('$output/state.json', state);
  try {
    if (!data.containsKey('last_invoice')) {
      throw StateError('Missing input field: last_invoice');
    }
    final position = positionAfter(
      data['last_invoice'] as Map<String, dynamic>?,
    );
    state['invoice_counter'] = '${position.invoiceCounter}';
    final invoice = buildInvoice(data, uuid, position);
    File('$output/invoice.xml').writeAsStringSync(invoice.xml);
    print('Created: SAR 100 net + SAR 15 VAT = SAR 115 payable');
    state['stage'] = 'sign';
    final signer = InvoiceSigner.fromPem(certPem: certificate, keyPem: key);
    final signed = signer.sign(invoice);
    File('$output/signed.xml').writeAsStringSync(signed.xml);
    state['invoice_hash'] = signed.invoiceHash;
    state['stage'] = 'validate';
    validate(signed, position, '$output/validation.json');
    print('Local validation passed; inspect validation.json for warnings');
    if (credentials == null) {
      state['stage'] = 'local_only';
      print(
        'Local run complete. No reporting request sent. '
        'Use --submit with sandbox credentials.',
      );
      return;
    }
    state['stage'] = 'report';
    state['submitted'] =
        true; // Attempted; a failed connection leaves the outcome unknown.
    saveJson('$output/state.json', state);
    final client = ZatcaClient(sandbox, timeout: const Duration(seconds: 30));
    try {
      final response = await client.reportSimplifiedInvoice(
        signed,
        credentials,
      );
      handleResponse(response, output);
    } finally {
      client.dispose();
    }
    state['stage'] = 'accepted';
  } catch (error) {
    state['error_type'] = '${error.runtimeType}';
    if (error is FatooraException) {
      saveJson('$output/error.json', {
        'code': error.code,
        'details': error.details,
      });
    }
    rethrow;
  } finally {
    saveJson('$output/state.json', state);
  }
}

Future<void> main(List<String> args) async {
  try {
    var input = 'input.json';
    var submit = false;
    for (var i = 0; i < args.length; i++) {
      if (args[i] == '--submit') {
        submit = true; // Report to the Integration Sandbox.
      } else if (args[i] == '--input' && i + 1 < args.length) {
        input = args[++i];
      } else {
        throw ArgumentError(
          'Usage: dart run bin/main.dart [--input input.json] [--submit]',
        );
      }
    }
    await run(input, submit: submit);
  } catch (error) {
    stderr.writeln('Stopped: $error');
    stderr.writeln(
      'No automatic retry. Inspect saved artifacts before another run.',
    );
    exitCode = 1;
  }
}
