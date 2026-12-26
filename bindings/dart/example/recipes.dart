// Pricing, VAT, credit note and prepayment recipes. Each section adds to
// creation.dart.
import 'package:fatoority/fatoority.dart';

InvoiceBuilder pricePerPack() {
  final builder = newInvoice();
  // --8<-- [start:price-per-pack]
  final line = LineItemBuilder()
    ..setItemName('Notebook')
    ..setInvoicedQuantity(Decimal.fromInt(25))
    ..setInvoicedQuantityUnitCode('PCE')
    ..setItemNetPrice(Decimal.fromInt(100)) // SAR 100 for ...
    ..setItemPriceBaseQuantity(Decimal.fromInt(10)) // ... every 10 units
    ..setVatCategory(VatCategory.standard)
    ..setVatRate(Decimal.fromInt(15))
    ..addAllowance(
      Adjustment.amount(
        Decimal.fromInt(10),
      ).withReason(reason: 'Volume discount'),
    );
  builder.addItem(line.build());
  // --8<-- [end:price-per-pack]
  return builder;
}

InvoiceBuilder documentDiscount() {
  final builder = newInvoice();
  addNotebooks(builder);
  // --8<-- [start:document-discount]
  builder.addAllowance(
    Adjustment.amount(
      Decimal.fromInt(10),
    ).withReason(reason: 'Loyalty discount'),
    VatCategory.standard,
    Decimal.fromInt(15),
  );
  // --8<-- [end:document-discount]
  return builder;
}

InvoiceBuilder mixedVat() {
  final builder = newInvoice();
  addNotebooks(builder);
  // --8<-- [start:mixed-vat]
  builder
    ..addLineItem(
      description: 'Medicine',
      quantity: Decimal.one,
      unitCode: 'PCE',
      unitPrice: Decimal.fromInt(50),
      vatRate: Decimal.zero,
      category: VatCategory.zero,
    )
    ..addTaxExemption(
      VatCategory.zero,
      Decimal.zero,
      TaxExemption(
        reasonCode: 'VATEX-SA-35',
        reason: 'Medicines and medical equipment',
      ),
    );
  // --8<-- [end:mixed-vat]
  return builder;
}

InvoiceBuilder creditNote() {
  // --8<-- [start:credit-note]
  final builder = InvoiceBuilder(
    InvoiceTypeKind.creditNote,
    InvoiceSubType.simplified,
    originalInvoice: OriginalInvoiceRef('INV-1001'),
    reason: 'Return of goods',
  );
  // --8<-- [end:credit-note]
  setHeader(builder);
  addNotebooks(builder);
  return builder;
}

InvoiceBuilder prepayment() {
  final builder = newInvoice();
  addNotebooks(builder);
  // --8<-- [start:prepayment]
  final advance = LineItemBuilder()
    ..setItemName('Advance payment')
    ..setInvoicedQuantity(Decimal.zero)
    ..setInvoicedQuantityUnitCode('PCE')
    ..setItemNetPrice(Decimal.zero)
    ..setVatCategory(VatCategory.standard)
    ..setVatRate(Decimal.fromInt(15))
    ..addDocumentReference(
      OriginalInvoiceRef(
        'PRE-1001',
        uuid: 'b2a43c49-3aab-4e3b-9d67-0da45a5e33cc',
        issueDate: '2026-10-25',
        issueTime: '09:00:00Z',
        documentTypeCode: '386',
      ),
    )
    ..addTaxSubtotal(
      VatBreakdown(
        category: VatCategory.standard,
        rate: Decimal.fromInt(15),
        taxableAmount: Decimal.fromInt(20),
        taxAmount: Decimal.fromInt(3),
      ),
    );
  builder
    ..addItem(advance.build())
    ..setPrepaidAmount(Decimal.fromInt(23));
  // --8<-- [end:prepayment]
  return builder;
}

InvoiceBuilder newInvoice() {
  final builder = InvoiceBuilder(
    InvoiceTypeKind.tax,
    InvoiceSubType.simplified,
  );
  setHeader(builder);
  return builder;
}

void setHeader(InvoiceBuilder builder) => builder
  ..setId('INV-1002')
  ..setUuid('0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11')
  ..setIssueDateTime(DateTime.utc(2026, 10, 26, 9, 30))
  ..setCurrency('SAR')
  ..setInvoiceCounter(2)
  ..setPreviousInvoiceHash(
    'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==',
  )
  ..setVatCategory(VatCategory.standard)
  ..setSeller(
    name: 'Example Store',
    vatId: '399999999900003',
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
  ..addPaymentMeans(PaymentMeans('10'));

void addNotebooks(InvoiceBuilder builder) => builder.addLineItem(
  description: 'Notebook',
  quantity: Decimal.fromInt(2),
  unitCode: 'PCE',
  unitPrice: Decimal.fromInt(50),
  vatRate: Decimal.fromInt(15),
  category: VatCategory.standard,
);

void check(String name, InvoiceBuilder builder, String vat, String payable) {
  final invoice = builder.build();
  final totals = invoice.totals;
  invoice.dispose();
  if (totals.taxAmount != Decimal.parse(vat) ||
      totals.payableAmount != Decimal.parse(payable)) {
    throw StateError('$name: unexpected totals');
  }
  print('$name: VAT ${totals.taxAmount}, payable ${totals.payableAmount}');
}

void main() {
  check('price-per-pack', pricePerPack(), '36', '276');
  check('document-discount', documentDiscount(), '13.50', '103.50');
  check('mixed-vat', mixedVat(), '15', '165');
  check('credit-note', creditNote(), '15', '115');
  check('prepayment', prepayment(), '15', '92');
}
