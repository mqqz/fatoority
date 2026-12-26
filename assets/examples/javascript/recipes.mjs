// Pricing, VAT, credit note and prepayment recipes. Each section adds to creation.mjs.
import assert from 'node:assert';
import {
  Address, Adjustment, InvoiceBuilder, InvoiceSubType, InvoiceTypeKind, LineItemBuilder,
  OriginalInvoiceRef, PaymentMeans, TaxExemption, VatBreakdown, VatCategory,
} from 'fatoority';

function setHeader(builder) {
  builder.setId('INV-1002');
  builder.setUuid('0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11');
  builder.setIssueDatetime('2026-10-26T09:30:00Z');
  builder.setCurrency('SAR');
  builder.setInvoiceCounter(2n);
  builder.setPreviousInvoiceHash('NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==');
  builder.setVatCategory(VatCategory.Standard);
  builder.setSeller('Example Store', Address.create(
    'SA', 'Riyadh', 'King Fahd Road', '1234', '12222', null, '5678', 'Olaya',
  ), '399999999900003', null, null);
  builder.addPaymentMeans(PaymentMeans.create('10', null));
  return builder;
}

const newInvoice = () => setHeader(
  InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null),
);

const recipes = {
  'price-per-pack'() {
    const builder = newInvoice();
    // --8<-- [start:price-per-pack]
    const line = LineItemBuilder.create();
    line.setItemName('Notebook');
    line.setInvoicedQuantity('25');
    line.setInvoicedQuantityUnitCode('PCE');
    line.setItemNetPrice('100'); // SAR 100 for ...
    line.setItemPriceBaseQuantity('10'); // ... every 10 units
    line.setVatCategory(VatCategory.Standard);
    line.setVatRate('15');
    line.addAllowance(Adjustment.amount('10').withReason('Volume discount', null));
    builder.addItem(line.build());
    // --8<-- [end:price-per-pack]
    return builder;
  },

  'document-discount'() {
    const builder = newInvoice();
    builder.addLineItem('Notebook', '2', 'PCE', '50', '15', VatCategory.Standard);
    // --8<-- [start:document-discount]
    builder.addAllowance(
      Adjustment.amount('10').withReason('Loyalty discount', null),
      VatCategory.Standard, '15', TaxExemption.create(null, null),
    );
    // --8<-- [end:document-discount]
    return builder;
  },

  'mixed-vat'() {
    const builder = newInvoice();
    builder.addLineItem('Notebook', '2', 'PCE', '50', '15', VatCategory.Standard);
    // --8<-- [start:mixed-vat]
    builder.addLineItem('Medicine', '1', 'PCE', '50', '0', VatCategory.Zero);
    builder.addTaxExemption(
      VatCategory.Zero, '0',
      TaxExemption.create('VATEX-SA-35', 'Medicines and medical equipment'),
    );
    // --8<-- [end:mixed-vat]
    return builder;
  },

  'credit-note'() {
    // --8<-- [start:credit-note]
    const builder = InvoiceBuilder.newWithReference(
      InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified,
      OriginalInvoiceRef.create('INV-1001', null, null, null, null),
      'Return of goods',
    );
    // --8<-- [end:credit-note]
    setHeader(builder);
    builder.addLineItem('Notebook', '2', 'PCE', '50', '15', VatCategory.Standard);
    return builder;
  },

  prepayment() {
    const builder = newInvoice();
    builder.addLineItem('Notebook', '2', 'PCE', '50', '15', VatCategory.Standard);
    // --8<-- [start:prepayment]
    const advance = LineItemBuilder.create();
    advance.setItemName('Advance payment');
    advance.setInvoicedQuantity('0');
    advance.setInvoicedQuantityUnitCode('PCE');
    advance.setItemNetPrice('0');
    advance.setVatCategory(VatCategory.Standard);
    advance.setVatRate('15');
    advance.addDocumentReference(OriginalInvoiceRef.create(
      'PRE-1001', 'b2a43c49-3aab-4e3b-9d67-0da45a5e33cc', '2026-10-25', '09:00:00Z', '386',
    ));
    advance.addTaxSubtotal(VatBreakdown.create(
      VatCategory.Standard, '15', '20', '3', TaxExemption.create(null, null),
    ));
    builder.addItem(advance.build());
    builder.setPrepaidAmount('23');
    // --8<-- [end:prepayment]
    return builder;
  },
};

const expected = {
  'price-per-pack': [36, 276], 'document-discount': [13.5, 103.5], 'mixed-vat': [15, 165],
  'credit-note': [15, 115], prepayment: [15, 92],
};
for (const [name, recipe] of Object.entries(recipes)) {
  const totals = recipe().build().totals();
  assert.deepEqual([Number(totals.taxAmount), Number(totals.payableAmount)], expected[name]);
  console.log(`${name}: VAT ${totals.taxAmount}, payable ${totals.payableAmount}`);
}
