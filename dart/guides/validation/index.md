# Validate an invoice

Source: https://docs.fatoority.com/dart/guides/validation/

Find mistakes before ZATCA does. Every check works offline. Which one you run depends on what you want to know:

| You want to | Use |
| --- | --- |
| Send an invoice | [The strict check](https://docs.fatoority.com/dart/guides/validation/#before-you-send-an-invoice), which fails unless the invoice passes |
| See what is wrong with an invoice | [The ZATCA check](https://docs.fatoority.com/dart/guides/validation/#run-the-zatca-check), which gives you a report |
| Know only that the XML has the right structure | [The schema check](https://docs.fatoority.com/dart/guides/validation/#check-only-the-schema) |

You need [a project with the package installed](https://docs.fatoority.com/dart/#set-up-a-project) and
a sample invoice:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/previous-hash.txt
```

## Run the ZATCA check

The ZATCA check runs the business rules and checks the signature, the QR code and the previous invoice hash.

Save this file, or [download it](https://github.com/mqqz/fatoority/blob/main/bindings/dart/example/validation.dart):

```dart title="bin/main.dart"
// Checks invoice XML against ZATCA's rules without a network connection.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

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

```

Run it:

```sh
dart run bin/main.dart --zatca
```

This sample is **not signed**, so the report lists signature and QR errors. That is
expected here. Run it on [an invoice you signed](https://docs.fatoority.com/dart/guides/invoice-signing/) to see it pass.

The previous hash is the hash of the invoice before this one. In your
application, take it from your own records, not from the invoice you are checking.

## Read the report

| Result | What to do |
| --- | --- |
| Valid | Continue. Keep any warnings. |
| Not valid, with errors | Fix the invoice data. Each finding has a rule code and a message. |
| Not valid, but no errors | The check is incomplete. Usually the previous hash is missing. |

Check `ZatcaValidationReport.isValid` first, then loop over the findings in
`ZatcaValidationReport.stages`. In a Flutter app, use
`Xml.validateZatcaAsync` so the screen stays responsive.

## Before you send an invoice

**New in 0.9** The report is for finding mistakes, and it is easy to forget to read it. As the last step
before you store and send a signed invoice, use the strict check instead. It takes the signed invoice and its
[place in the chain](https://docs.fatoority.com/dart/reference/invoice-model/#chain-position), and fails unless the invoice passes:

```dart
try {
  final validated = signed.validateForIssuance(position);
  for (final warning in validated.warnings) {
    print('${warning.code}: ${warning.message}');
  }
  final invoice = validated.invoice(); // store its xml, then send it
  validated.dispose();
} on IssuanceValidationException catch (error) {
  for (final finding in error.findings) {
    print('${finding.code}: ${finding.message}');
  }
}
```

The check runs all the rules before it returns. In a Flutter app,
[run it on another isolate](https://docs.fatoority.com/dart/guides/flutter/#strict-check).

Besides the ZATCA check, it compares the invoice counter and the certificate with the invoice.
To keep a record of the check, store the [issuance report](https://docs.fatoority.com/dart/reference/invoice-validation/#issuance-report).
The result and the error both have it.
See the [strict check](https://docs.fatoority.com/dart/reference/invoice-validation/#issuance) for the details.

## Check only the schema

The schema check is quick, and tells you that the XML has the structure of UBL 2.1. It does not run the
business rules, so an invoice that passes can still be rejected.

Run the same program without `--zatca`:

```sh
dart run bin/main.dart
```

It prints `XSD valid`.

## Next

- [What local validation proves](https://docs.fatoority.com/dart/concepts/validation/), and what only ZATCA can tell
- [Send the invoice to ZATCA](https://docs.fatoority.com/dart/guides/api/)
- [Validation reference](https://docs.fatoority.com/dart/reference/invoice-validation/)
