# ZATCA Flutter and Dart SDK

Source: https://docs.fatoority.com/dart/

Create, sign and validate a Saudi e-invoice (ZATCA Phase 2, Fatoora) in a few
minutes. This runs on your computer. You need no ZATCA account and no internet
connection after the install.

## Set up a project

You need Dart 3.10 or later. For an app, follow
[the Flutter guide](https://docs.fatoority.com/dart/guides/flutter/) instead.

```sh
dart create zatca_demo && cd zatca_demo
dart pub add fatoority uuid
```

Then download a practice certificate and key. They are public, so use them only
for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Your first invoice

This sells two notebooks at SAR 50 each, plus 15% VAT.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/sdk/flutter/quickstart.dart):

```dart title="bin/main.dart"
// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
// Run: dart run bin/main.dart
import 'dart:io';

import 'package:fatoority/fatoority.dart';
import 'package:uuid/uuid.dart';

void main() {
  try {
    // The place of this invoice in the chain of the device. After the first
    // one, store the counter and hash of each invoice, and use
    // ChainPosition.after(counter, hash).
    final position = ChainPosition.first();

    // 1. Build the invoice. Totals and VAT are calculated for you.
    final builder =
        InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
          ..setId('INV-1001')
          ..setUuid(const Uuid().v4())
          ..setIssueDateTime(DateTime.now())
          ..setChainPosition(position)
          ..setCurrency('SAR')
          ..setSeller(
            name: 'Example Store',
            vatId: '399999999900003',
            otherId: '7003339333',
            scheme: 'CRN',
            address: Address(
              countryCode: 'SA',
              city: 'Riyadh',
              street: 'King Fahd Road',
              buildingNumber: '1234',
              postalCode: '12222',
              additionalNumber: '5678',
              district: 'Olaya',
            ),
          )
          ..addPaymentMeans(PaymentMeans('10')) // 10 = cash
          ..addLineItem(
            description: 'Notebook',
            quantity: Decimal.fromInt(2),
            unitCode: 'PCE',
            unitPrice: Decimal.fromInt(50),
            vatRate: Decimal.fromInt(15),
            category: VatCategory.standard,
          );
    final invoice = builder.build();
    final totals = invoice.totals;
    print(
      'Net: ${totals.lineExtension} SAR, VAT: ${totals.taxAmount} SAR, '
      'payable: ${totals.payableAmount} SAR',
    );

    // 2. Sign it. This adds the cryptographic stamp, the
    // invoice hash and the QR code.
    final signer = InvoiceSigner.fromPem(
      certPem: File('certificate.pem').readAsStringSync(),
      keyPem: File('private-key.pem').readAsStringSync(),
    );
    final signed = signer.sign(invoice);
    try {
      print('Invoice hash: ${signed.invoiceHash}');
      print('QR payload: ${signed.qrCode.substring(0, 32)}...');

      // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
      // hash chain and certificate. It throws if a check fails.
      final validated = signed.validateForIssuance(position);
      for (final warning in validated.warnings) {
        print('Warning: ${warning.code} ${warning.message}');
      }
      validated.dispose();
      print('Local ZATCA validation: passed');

      File('signed.xml').writeAsStringSync(signed.xml);
      print('Saved signed.xml');
    } finally {
      signed.dispose();
      signer.dispose();
      invoice.dispose();
    }
  } on IssuanceValidationException catch (error) {
    for (final finding in error.findings) {
      stderr.writeln(
        '${finding.severity.name}: ${finding.code} ${finding.message}',
      );
    }
    stderr.writeln('Local ZATCA validation failed; nothing was saved');
    exitCode = 1;
  } on FatooraException catch (error) {
    stderr.writeln(
      '${error.runtimeType} (code ${error.code}): ${error.message}',
    );
    exitCode = 1;
  }
}

```

Run it:

```sh
dart run bin/main.dart
```

You should see:

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

`signed.xml` is a complete Phase 2 invoice, with its signature, hash and QR code.
Your hash will be different, because every invoice has its own ID and time.

## What happened

1. You gave the seller and the items, and fatoority calculated the VAT and wrote the XML.
2. Signing added the signature, the hash and the QR code.
3. The strict check ran all of ZATCA's business rules on your computer. It also compared the
   invoice with the certificate and with its place in the chain.

Nothing was sent to ZATCA. [How e-invoicing works](https://docs.fatoority.com/dart/concepts/e-invoicing/) explains the
signature, the chain and the two kinds of invoice in five minutes.

## Add it to your application

There is a complete checkout screen for [Flutter](https://docs.fatoority.com/dart/guides/flutter/).

Wherever it runs, four things matter:

- Load the certificate and key once, when the application starts, and reuse the signer.
- Keep the counter and the last hash in your database, because every invoice contains the hash
  of the one before it. Lock the device while you issue an invoice, and save everything in one
  transaction.
- Store the signed XML exactly as you got it. Even formatting it breaks the signature.
- ZATCA must clear a standard (B2B) invoice before you give it to the buyer. You can hand over a
  simplified (B2C) invoice right away, and report it within 24 hours.

## Common errors

| You see | Do this |
| --- | --- |
| `version solving failed` | Run `flutter upgrade`. You need Flutter 3.38.1 or Dart 3.10. |
| The app does not compile for Chrome | Flutter Web is not supported. |
| `Unable to load asset: "assets/certificate.pem"` | Add the file to `pubspec.yaml` and restart the app. |
| `VCRUNTIME140.dll was not found` on Windows | Ship the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) with your installer. |

[Fix common errors](https://docs.fatoority.com/dart/guides/troubleshooting/) has the errors from building, validating and
sending. For a ZATCA code such as `BR-KSA-98`, see
[ZATCA errors explained](https://fatoority.com/errors/).

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually. The library checks the schema and all 257
business rules of ZATCA's SDK, but ZATCA has the final word. See
[what local validation proves](https://docs.fatoority.com/dart/concepts/validation/).

**Which invoices can it create?** Standard (B2B) and simplified (B2C) tax invoices, credit notes,
debit notes and prepayments.

**Which platforms work?** Android, iOS, macOS, Windows and Linux. Flutter Web does not. See
[the package reference](https://docs.fatoority.com/dart/reference/package/).

**Do I need a server?** No. The app can create, sign and report invoices by itself.

**Has it been tested on real devices?** So far on emulators and simulators only. Please
[tell us](https://github.com/mqqz/fatoority/issues) how it works on yours.

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](https://docs.fatoority.com/dart/reference/xml-and-schemas/#licenses).

## Next

- [Send your first sandbox invoice](https://docs.fatoority.com/dart/guides/sandbox-walkthrough/)  
  One complete program that you run offline, then against ZATCA's test system.
- [Discounts, VAT and credit notes](https://docs.fatoority.com/dart/guides/invoice-recipes/)  
  Short recipes, with prepayments and other VAT rates.
- [Validate an invoice](https://docs.fatoority.com/dart/guides/validation/)  
  Check your own invoices, or those of another system.
- [Read the QR code](https://docs.fatoority.com/dart/guides/qr/)  
  Get its text and draw it on a receipt.
- [Create a CSR and private key](https://docs.fatoority.com/dart/guides/csr/)  
  The first step to register a device with ZATCA.
- [Report and clear invoices](https://docs.fatoority.com/dart/guides/api/)  
  Get credentials, send invoices and read the result.
- [Sign with an HSM or KMS](https://docs.fatoority.com/dart/guides/external-signing/)  
  Keep the private key out of your application.
- [Go live](https://docs.fatoority.com/dart/guides/go-live/)  
  Move from the sandbox to production.
