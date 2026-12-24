// Checks invoice XML against ZATCA's rules without a network connection.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

// --8<-- [start:validation]
Future<bool> validateInvoice(String xml, {String? previousInvoiceHash}) async {
  final report = await Xml.validateZatcaAsync(
    xml,
    previousInvoiceHash: previousInvoiceHash,
  );
  for (final stage in report.stages) {
    print('${stage.stage.name}: ${stage.status.name}');
    for (final finding in stage.findings) {
      print('  ${finding.severity.name} ${finding.code}: ${finding.message}');
    }
  }
  return report.isValid;
}
// --8<-- [end:validation]

// --8<-- [start:errors]
String describeFailure(String xml) {
  try {
    final invoice = SignedInvoice.fromXml(xml);
    final issuer = invoice.issuer;
    invoice.dispose();
    return 'signed by $issuer';
  } on InvalidInputException catch (error) {
    return 'bad input: ${error.message}';
  } on FatooraException catch (error) {
    return '${error.kind?.name}: ${error.message} ${error.details}';
  }
}
// --8<-- [end:errors]

Future<void> main(List<String> args) async {
  final xml = File('invoice.xml').readAsStringSync();
  if (!args.contains('--zatca')) {
    Xml.validate(xml);
    print('XSD valid');
    return;
  }
  final valid = await validateInvoice(
    xml,
    previousInvoiceHash: File('previous-hash.txt').readAsStringSync().trim(),
  );
  print(valid ? 'Valid' : 'Not valid');
  if (!valid) exitCode = 1;
}
