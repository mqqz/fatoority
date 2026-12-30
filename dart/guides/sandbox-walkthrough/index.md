# Send your first sandbox invoice

Source: https://docs.fatoority.com/dart/guides/sandbox-walkthrough/

You run one program that creates an invoice for SAR 115, signs it, checks it and
sends it to ZATCA's test system. First you run it offline, then for real.

## 1. Download the project

[Download the Dart project](https://docs.fatoority.com/assets/examples/journey/dart.zip)

Extract it into an empty folder, open a terminal there, and prepare it:

```sh
dart pub get
```

**Read the program**

```dart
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

/// The place after the last invoice of this device. [last] is
/// null if there is none.
ChainPosition positionAfter(Map<String, dynamic>? last) => last == null
    ? ChainPosition.first()
    : ChainPosition.after(
        int.parse(last['counter'] as String),
        last['hash'] as String,
      );

/// Checks the invoice strictly and keeps its report,
/// whether it passed or not.
void validate(SignedInvoice signed, ChainPosition position, String path) {
  try {
    final validated = signed.validateForIssuance(position);
    saveJson(path, validated.report.toJson());
    validated.dispose();
  } on IssuanceValidationException catch (error) {
    saveJson(path, error.report.toJson());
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
  // Read credentials before creating an invoice; never
  // write them into artifacts.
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

```

## 2. Run it offline

Use the public practice certificate first. Nothing is sent.

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

**Linux, macOS**

```sh
export ZATCA_CERT_PATH=certificate.pem
export ZATCA_KEY_PATH=private-key.pem
dart run bin/main.dart
```

**PowerShell**

```powershell
$env:ZATCA_CERT_PATH = "certificate.pem"
$env:ZATCA_KEY_PATH = "private-key.pem"
dart run bin/main.dart
```

You should see:

```text
Artifacts: runs/<uuid>
Created: SAR 100 net + SAR 15 VAT = SAR 115 payable
Local validation passed; inspect validation.json for warnings
Local run complete. No reporting request sent. Use --submit with sandbox credentials.
```

The invoice is in `runs/<uuid>/signed.xml`.

If a check fails, for example because the VAT number is not the one in the certificate, the program
stops and prints the code of each error. `runs/<uuid>/validation.json` has
the same report as for an invoice that passed, now with the `outcome` `rejected`.

## 3. Get sandbox credentials

Follow [get credentials](https://docs.fatoority.com/dart/guides/api/#get-credentials) with the sandbox. You end up with:

| You need | Where it comes from |
| --- | --- |
| Token | `binarySecurityToken` in the final response |
| Secret | `secret` in the final response |

ZATCA's [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
(PDF) shows the portal's screens.

Keep the practice certificate and key. The sandbox does not issue a final certificate for your own
key: everyone gets this sample, so only its key can sign. In simulation and production you
[sign with the certificate in your credentials](https://docs.fatoority.com/dart/guides/api/#use-the-certificate).

## 4. Send it to ZATCA

Set the token and secret:

**Linux, macOS**

```sh
export ZATCA_TOKEN='...'
export ZATCA_SECRET='...'
dart run bin/main.dart --submit
```

**PowerShell**

```powershell
$env:ZATCA_TOKEN = '...'
$env:ZATCA_SECRET = '...'
dart run bin/main.dart --submit
```

When ZATCA accepts the invoice, the last line is:

```text
Sandbox reporting accepted. Keep any warnings in response.json.
```

ZATCA's full response is in `response.json`, next to the invoice. For anything else,
see [what each result means](https://docs.fatoority.com/dart/guides/api/#read-the-result) and
[common errors](https://docs.fatoority.com/dart/guides/troubleshooting/).

## Send another one

Before the next run, change `input.json`:

- `invoice_id`: a new number
- `last_invoice`: the counter and hash of the last invoice, from `state.json` of the last run:

    ```json
    "last_invoice": { "counter": "1", "hash": "..." }
    ```

In a real application your database does this for you.

## What the sandbox cannot show

The sandbox checks the form of your requests but keeps no state about your devices or invoices, so
some of your code never runs there. Test these parts in [simulation](https://docs.fatoority.com/dart/guides/go-live/) before production.

| | The sandbox | Expected in simulation and production | So you cannot test here |
| --- | --- | --- | --- |
| The same invoice twice | Accepts it again, as if it were new | Return HTTP 208 for a clearance and HTTP 409 for a report of a simplified invoice, for 24 hours | What your code does with a [duplicate](https://docs.fatoority.com/dart/reference/send-again/), and sending an invoice again after a lost response |
| The cleared invoice | Has the public sample certificate, and a signature that is not from its key | Has ZATCA's signature | [Checking the signature](https://docs.fatoority.com/dart/reference/cleared-invoices/) of a cleared invoice. It always fails here. Matching it with your invoice works. |
| The production certificate | The same sample for everyone, whatever key your CSR has | A certificate for the key of your CSR | Signing with your own key and the certificate from your credentials |
| A renewal | Returns the final credentials at once | Returns HTTP 428 with compliance credentials. You run the compliance checks and then ask for the final ones. | The [steps of a renewal](https://docs.fatoority.com/dart/reference/credentials/#renewal) |
| An old invoice | A simplified invoice with an issue time 30 hours ago got no warning | Warn with `BR-KSA-98` after 24 hours | That your invoices arrive in time |

The first column is what we saw in sandbox calls with synthetic data in December 2026. ZATCA can change
the sandbox, and does not document these points. The second column is from ZATCA's documents and
announcements, not from calls of our own. The announcement about duplicates only names production. The pages on
[cleared invoices](https://docs.fatoority.com/development/cleared-invoice-evidence/), [renewals](https://docs.fatoority.com/development/renewal-evidence/)
and [credentials](https://docs.fatoority.com/development/binary-security-token-evidence/) have the sources.

## Next

- [Clear a standard (B2B) invoice](https://docs.fatoority.com/dart/guides/api/#clear-a-standard-invoice)
- [Go live](https://docs.fatoority.com/dart/guides/go-live/)
