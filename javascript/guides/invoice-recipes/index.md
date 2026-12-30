# Discounts, VAT and credit notes

Source: https://docs.fatoority.com/javascript/guides/invoice-recipes/

Each recipe changes a few lines of [the invoice you created](https://docs.fatoority.com/javascript/guides/invoice-creation/).

## Price per pack, with a line discount

SAR 100 buys a pack of 10. Selling 25 units with SAR 10 off costs SAR 240, plus
SAR 36 VAT.

```js
const line = LineItemBuilder.create();
line.setItemName('Notebook');
line.setInvoicedQuantity('25');
line.setInvoicedQuantityUnitCode('PCE');
line.setItemNetPrice('100'); // SAR 100 for ...
line.setItemPriceBaseQuantity('10'); // ... every 10 units
line.setVatCategory(VatCategory.Standard);
line.setVatRate('15');
line.addAllowance(Adjustment.amount('10').withReason('Volume discount'));
builder.addItem(line.build());
```

## Discount on the whole invoice

SAR 10 off a SAR 100 invoice leaves SAR 90, plus SAR 13.50 VAT. The buyer pays
SAR 103.50. A discount has its own VAT rate, because it lowers the taxable amount
of that rate.

```js
builder.addAllowance(
  Adjustment.amount('10').withReason('Loyalty discount'),
  VatCategory.Standard, '15', TaxExemption.create(),
);
```

Delivery fees and other surcharges work the same way, with
`InvoiceBuilder.addCharge`.

## Items with different VAT rates

SAR 100 at 15% and SAR 50 at 0% gives SAR 15 VAT. The buyer pays SAR 165. Give
each item its own category; the totals per rate are calculated for you.

```js
builder.addLineItem('Medicine', '1', 'PCE', '50', '0', VatCategory.Zero);
builder.addTaxExemption(
  VatCategory.Zero, '0',
  TaxExemption.create('VATEX-SA-35', 'Medicines and medical equipment'),
);
```

The totals have the taxable amount and the VAT of each category and rate:

```javascript
for (const group of invoice.totals().vatBreakdown()) {
  console.log(
    `${group.category.value} ${group.rate}%: ` +
    `${group.taxableAmount} + ${group.taxAmount} VAT`,
  );
}
```

Zero-rated and exempt items usually need a reason code. The local
[validation](https://docs.fatoority.com/javascript/guides/validation/) tells you when one is missing.

## Credit note

A credit note names the invoice it corrects and says why. Amounts stay positive.
It needs its own ID, UUID, counter and previous hash, and a payment means code like any invoice.

```js
const builder = InvoiceBuilder.newWithReference(
  InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified,
  OriginalInvoiceRef.create('INV-1001'),
  'Return of goods',
);
```

A debit note is the same with the debit-note type.

## Deduct a prepayment

The buyer already paid SAR 23 in advance (SAR 20 plus SAR 3 VAT), so SAR 92 is
left to pay. The prepayment invoice appears as an extra line with a zero price.

```js
const original = OriginalInvoiceRef.create(
  'PRE-1001', 'b2a43c49-3aab-4e3b-9d67-0da45a5e33cc', '2026-10-25', '09:00:00Z',
);
const paid = VatBreakdown.create(
  VatCategory.Standard, '15', '20', '3', TaxExemption.create(),
);
builder.addItem(InvoiceLineItem.prepayment('Advance payment', original, paid));
```

`InvoiceLineItem.prepayment` marks the line with `386`, the code for a prepayment invoice. ZATCA requires the
ID, issue date and issue time of that invoice.

- If there are several advances, add one line for each. The prepaid amount is the sum of what they state,
  so you do not set it. If you do set it with `setPrepaidAmount`, it must be equal to that sum.
- If an advance has more than one VAT rate, add the others to the line with `withTaxSubtotal`.
  Start with a VAT category that this invoice also sells, or the ZATCA check gives a warning
  such as `BR-Z-01`.
- State the VAT amount as the advance invoice does. A [small rounding difference](https://docs.fatoority.com/javascript/reference/numbers/#calculated-and-supplied-values)
  is allowed. An amount that does not fit the rate, or VAT in a category other than standard, fails
  when you build the invoice.

## Next

- [Sign the invoice](https://docs.fatoority.com/javascript/guides/invoice-signing/)
- [How amounts are rounded](https://docs.fatoority.com/javascript/reference/numbers/)
- [Every field you can set](https://docs.fatoority.com/javascript/reference/invoice-model/), such as purchase orders, delivery dates and notes
