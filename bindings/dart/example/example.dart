// Builds a simplified invoice, signs it and validates it, all offline.
//
// The key and certificate are made for each device during onboarding; see
// csr.dart and api.dart. Run: dart run example/example.dart certificate.pem key.pem
import 'dart:io';

import 'package:fatoority/fatoority.dart';

FinalizedInvoice buildInvoice({required String previousInvoiceHash}) {
  final builder = InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
    ..setId('INV-1001')
    ..setUuid('8e6000cf-1a98-4174-b3e7-b5d5954bc10d')
    ..setIssueDateTime(DateTime.now())
    ..setInvoiceCounter(1)
    ..setPreviousInvoiceHash(previousInvoiceHash)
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

/// Returns the signed XML after checking it against ZATCA's rules.
Future<String> signAndValidate(
  FinalizedInvoice invoice,
  InvoiceSigner signer, {
  required String previousInvoiceHash,
}) async {
  final signed = signer.sign(invoice);
  try {
    final report = await Xml.validateZatcaAsync(
      signed.xml,
      previousInvoiceHash: previousInvoiceHash,
    );
    for (final finding in report.stages.expand((stage) => stage.findings)) {
      print('${finding.severity.name} ${finding.code}: ${finding.message}');
    }
    if (!report.isValid) throw StateError('The invoice breaks ZATCA rules');
    return signed.xml;
  } finally {
    signed.dispose();
  }
}

Future<void> main(List<String> args) async {
  // The hash of the previous invoice, or this value for a device's first one.
  const firstHash =
      'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==';
  final signer = InvoiceSigner.fromPem(
    certPem: File(args[0]).readAsStringSync(),
    keyPem: File(args[1]).readAsStringSync(),
  );
  final invoice = buildInvoice(previousInvoiceHash: firstHash);
  print('Total with VAT: ${invoice.totals.taxInclusive}');
  final xml = await signAndValidate(
    invoice,
    signer,
    previousInvoiceHash: firstHash,
  );
  File('signed-invoice.xml').writeAsStringSync(xml);
  invoice.dispose();
  signer.dispose();
}
