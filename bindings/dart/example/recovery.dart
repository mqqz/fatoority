// Keeps ZATCA's answer, so a restarted program can still read it.
import 'dart:convert';
import 'dart:io';

import 'package:fatoority/fatoority.dart';

final bodyFile = File('response.body');
final detailsFile = File('response.txt');

// --8<-- [start:store]
/// Keeps an answer, also one that broke off. A database row with four columns
/// works as well.
void store(InvoiceOperation operation, ZatcaHttpResponse response) {
  bodyFile.writeAsBytesSync(response.body);
  detailsFile.writeAsStringSync(
    '${operation.name} ${response.status} ${response.isComplete}',
  );
}

/// Reads the answer again. This needs no client, invoice or credentials. An
/// answer that broke off throws an exception, and never gives the outcome of the
/// part that arrived.
ValidationResponse load() {
  final [operation, status, isComplete] = detailsFile.readAsStringSync().split(
    ' ',
  );
  return ValidationResponse.decodeHttpResponse(
    InvoiceOperation.values.byName(operation),
    ZatcaHttpResponse(
      status: int.parse(status),
      headers: {},
      body: bodyFile.readAsBytesSync(),
      isComplete: bool.parse(isComplete),
    ),
  );
}
// --8<-- [end:store]

void main() {
  if (detailsFile.existsSync()) {
    final response = load();
    print('Outcome: ${response.outcome.name}');
    for (final message in response.validationResults.warnings) {
      print('Warning: ${message.code}');
    }
  } else {
    // `client.send(request)` gives you ZATCA's answer. We made this one up.
    final body = jsonEncode({
      'validationResults': {
        'status': 'WARNING',
        'warningMessages': [
          {'code': 'BR-KSA-98'},
        ],
      },
      'reportingStatus': 'REPORTED',
    });
    store(
      InvoiceOperation.reporting,
      ZatcaHttpResponse(status: 200, headers: {}, body: utf8.encode(body)),
    );
    print('Stored the answer. Run this again to read it.');
  }
}
