# Create an invoice

Source: https://docs.fatoority.com/dart/guides/invoice-creation/

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [a project with the package installed](https://docs.fatoority.com/dart/#set-up-a-project).

Save this file, or [download it](https://github.com/mqqz/fatoority/blob/main/bindings/dart/example/creation.dart):

```dart title="bin/main.dart"
// Builds a simplified invoice and writes its XML.
import 'dart:io';

import 'package:fatoority/fatoority.dart';

void main() {
  final builder = InvoiceBuilder(InvoiceTypeKind.tax, InvoiceSubType.simplified)
    ..setId('INV-1001')
    ..setUuid('8e6000cf-1a98-4174-b3e7-b5d5954bc10d')
    ..setIssueDateTime(DateTime.utc(2026, 10, 26, 9))
    ..setCurrency('SAR')
    // The device's first invoice. For the next one, use
    // ChainPosition.after(counter, hash).
    ..setChainPosition(ChainPosition.first())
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

```

Run it:

```sh
dart run bin/main.dart
```

You should see:

```text
VAT: 15 SAR
Payable: 115 SAR
Saved invoice.xml
```

## What you provide

- An ID of your own, such as `INV-1001`, and a new random UUID for each invoice.
- The issue time. Between midnight and 03:00 in Riyadh, the date in UTC is the day
  before; see [time of issue](https://docs.fatoority.com/dart/reference/invoice-model/#issue-time).
- Its place in the chain: its counter, and the hash of the
  [invoice before it](https://docs.fatoority.com/dart/concepts/e-invoicing/#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](https://docs.fatoority.com/dart/reference/invoice-model/#chain-position).
- The seller, with a VAT number and address. A standard (B2B) invoice also needs the buyer.
- At least one item, with its price before VAT.

Amounts are `Decimal`, so nothing is rounded on the way in. Avoid creating them from a `double`.

## Next

- [Add discounts, other VAT rates and credit notes](https://docs.fatoority.com/dart/guides/invoice-recipes/)
- [Sign the invoice](https://docs.fatoority.com/dart/guides/invoice-signing/)
- [Every field you can set](https://docs.fatoority.com/dart/reference/invoice-model/)
