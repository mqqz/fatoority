# Create an invoice

Source: https://docs.fatoority.com/javascript/guides/invoice-creation/

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [a project with the package installed](https://docs.fatoority.com/javascript/#set-up-a-project).

Save this file, or [download it](https://docs.fatoority.com/assets/examples/javascript/creation.mjs):

```js title="creation.mjs"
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

```

Run it:

```sh
node creation.mjs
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
  before; see [time of issue](https://docs.fatoority.com/javascript/reference/invoice-model/#issue-time).
- Its place in the chain: its counter, and the hash of the
  [invoice before it](https://docs.fatoority.com/javascript/concepts/e-invoicing/#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](https://docs.fatoority.com/javascript/reference/invoice-model/#chain-position).
- The seller, with a VAT number and address. A standard (B2B) invoice also needs the buyer.
- At least one item, with its price before VAT.

Pass amounts as strings, such as `'50'`, so nothing is rounded on the way in.

## Next

- [Add discounts, other VAT rates and credit notes](https://docs.fatoority.com/javascript/guides/invoice-recipes/)
- [Sign the invoice](https://docs.fatoority.com/javascript/guides/invoice-signing/)
- [Every field you can set](https://docs.fatoority.com/javascript/reference/invoice-model/)
