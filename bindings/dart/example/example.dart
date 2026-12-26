// Builds a simplified invoice, signs it and validates it, all offline.
//
// The key and certificate are made for each device during onboarding; see
// csr.dart and api.dart. Run: dart run example/example.dart certificate.pem key.pem
import 'dart:io';

import 'package:fatoority/fatoority.dart';

FinalizedInvoice buildInvoice(ChainPosition position) {
  final builder = InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
    ..setId('INV-1001')
    ..setUuid('8e6000cf-1a98-4174-b3e7-b5d5954bc10d')
    ..setIssueDateTime(DateTime.now())
    ..setChainPosition(position)
    ..setCurrency('SAR')
    ..setVatCategory(VatCategory.standard)
    ..setSeller(
      name: 'شركة المثال',
      vatId: '399999999900003',
      otherId: '1010010000',
      scheme: 'CRN',
      address: Address(
        countryCode: 'SA',
        city: 'Riyadh',
        street: 'King Fahd Road',
        buildingNumber: '1234',
        postalCode: '12345',
        district: 'Al Olaya',
      ),
    )
    ..addPaymentMeans(PaymentMeans('10'))
    ..addLineItem(
      description: 'Coffee',
      quantity: Decimal.fromInt(2),
      unitCode: 'PCE',
      unitPrice: Decimal.parse('10.50'),
      vatRate: Decimal.fromInt(15),
      category: VatCategory.standard,
    );
  return builder.build();
}

/// Returns the signed XML to store and send. Throws an [IssuanceValidationException]
/// if the invoice breaks ZATCA's rules, or does not fit its place in the chain or
/// the certificate.
String signAndValidate(
  FinalizedInvoice invoice,
  InvoiceSigner signer,
  ChainPosition position,
) {
  final signed = signer.sign(invoice);
  try {
    final validated = signed.validateForIssuance(position);
    for (final warning in validated.warnings) {
      print('Warning ${warning.code}: ${warning.message}');
    }
    validated.dispose();
    return signed.xml;
  } finally {
    signed.dispose();
  }
}

void main(List<String> args) {
  // The device's first invoice. For the next one, use ChainPosition.after with the
  // counter and hash of this one.
  final position = ChainPosition.first();
  final signer = InvoiceSigner.fromPem(
    certPem: File(args[0]).readAsStringSync(),
    keyPem: File(args[1]).readAsStringSync(),
  );
  final invoice = buildInvoice(position);
  print('Total with VAT: ${invoice.totals.taxInclusive}');
  final xml = signAndValidate(invoice, signer, position);
  File('signed.xml').writeAsStringSync(xml);
  invoice.dispose();
  signer.dispose();
}
