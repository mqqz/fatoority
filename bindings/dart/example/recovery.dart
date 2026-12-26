// Keeps ZATCA's answer, so a restarted program can still read it.
import 'dart:convert';
import 'dart:io';

import 'package:fatoority/fatoority.dart';

final bodyFile = File('response.body');
final detailsFile = File('response.txt');

// --8<-- [start:store]
/// Keeps an answer. A database row with three columns works as well.
void store(InvoiceOperation operation, int status, List<int> body) {
  bodyFile.writeAsBytesSync(body);
  detailsFile.writeAsStringSync('${operation.name} $status');
}

/// Reads the answer again. This needs no client, invoice or credentials.
ValidationResponse load() {
  final [operation, status] = detailsFile.readAsStringSync().split(' ');
  return ValidationResponse.decodeResponse(
    InvoiceOperation.values.byName(operation),
    int.parse(status),
    bodyFile.readAsBytesSync(),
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
    // This is where your HTTP client gets ZATCA's answer. We made this one up.
    final body = jsonEncode({
      'validationResults': {
        'status': 'WARNING',
        'warningMessages': [
          {'code': 'BR-KSA-98'},
        ],
      },
      'reportingStatus': 'REPORTED',
    });
    store(InvoiceOperation.reporting, 200, utf8.encode(body));
    print('Stored the answer. Run this again to read it.');
  }
}
