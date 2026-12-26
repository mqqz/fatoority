// Builds a simplified invoice and writes its XML.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

void main() {
  final builder = InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
    ..setId('INV-1001')
    ..setUuid('8e6000cf-1a98-4174-b3e7-b5d5954bc10d')
    ..setIssueDateTime(DateTime.utc(2026, 10, 26, 9))
    ..setCurrency('SAR')
    // Demonstration predecessor; use your own invoice history in production.
    ..setPreviousInvoiceHash(
      'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==',
    )
    ..setInvoiceCounter(1)
    ..setVatCategory(VatCategory.standard)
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
  File('invoice.xml').writeAsStringSync(invoice.xml);
  print('VAT: ${invoice.totals.taxAmount} SAR');
  print('Payable: ${invoice.totals.payableAmount} SAR');
  print('Saved invoice.xml');
  invoice.dispose();
}
