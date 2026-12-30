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
