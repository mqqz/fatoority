import { writeFileSync } from 'node:fs';
import {
  Address, ChainPosition, InvoiceBuilder, InvoiceSubType, InvoiceTypeKind,
  PaymentMeans, VatCategory,
} from 'fatoority';

const address = Address.create(
  'SA', 'Riyadh', 'King Fahd Road', '1234', '12222', null, '5678', 'Olaya',
);
const builder = InvoiceBuilder.create(
  InvoiceTypeKind.Tax, InvoiceSubType.Simplified,
);
builder.setId('INV-1001');
builder.setUuid('8e6000cf-1a98-4174-b3e7-b5d5954bc10d');
builder.setIssueDatetime(new Date('2026-10-26T12:00:00+03:00'));
builder.setCurrency('SAR');
// The device's first invoice. For the next one, use
// ChainPosition.after(counter, hash).
builder.setChainPosition(ChainPosition.first());
builder.setSeller(
  'Example Store', address, '399999999900003', '7003339333', 'CRN',
);
builder.addPaymentMeans(PaymentMeans.create('10')); // 10 = cash
// Amounts are exact decimal strings, never numbers.
builder.addLineItem('Notebook', '2', 'PCE', '50', '15', VatCategory.Standard);

const invoice = builder.build();
writeFileSync('invoice.xml', invoice.xml);
const totals = invoice.totals();
console.log(`VAT: ${totals.taxAmount} SAR`);
console.log(`Payable: ${totals.payableAmount} SAR`);
console.log('Saved invoice.xml');
