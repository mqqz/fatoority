# Discounts, VAT and credit notes

Source: https://docs.fatoority.com/csharp/guides/invoice-recipes/

Each recipe changes a few lines of [the invoice you created](https://docs.fatoority.com/csharp/guides/invoice-creation/).

## Price per pack, with a line discount

SAR 100 buys a pack of 10. Selling 25 units with SAR 10 off costs SAR 240, plus
SAR 36 VAT.

```csharp
using var line = LineItemBuilder.Create();
line.SetItemName("Notebook");
line.SetInvoicedQuantity(25m);
line.SetInvoicedQuantityUnitCode("PCE");
line.SetItemNetPrice(100m); // SAR 100 for ...
line.SetItemPriceBaseQuantity(10m); // ... every 10 units
line.SetVatCategory(VatCategory.Standard);
line.SetVatRate(15m);
using var amount = Adjustment.Amount(10m);
using var discount = amount.WithReason("Volume discount");
line.AddAllowance(discount);
using var item = line.Build();
builder.AddItem(item);
```

## Discount on the whole invoice

SAR 10 off a SAR 100 invoice leaves SAR 90, plus SAR 13.50 VAT. The buyer pays
SAR 103.50. A discount has its own VAT rate, because it lowers the taxable amount
of that rate.

```csharp
using var amount = Adjustment.Amount(10m);
using var discount = amount.WithReason("Loyalty discount");
using var exemption = TaxExemption.Create(); // None: the discount is standard-rated.
builder.AddAllowance(discount, VatCategory.Standard, 15m, exemption);
```

Delivery fees and other surcharges work the same way, with
`InvoiceBuilder.AddCharge`.

## Items with different VAT rates

SAR 100 at 15% and SAR 50 at 0% gives SAR 15 VAT. The buyer pays SAR 165. Give
each item its own category; the totals per rate are calculated for you.

```csharp
builder.AddLineItem("Medicine", 1m, "PCE", 50m, 0m, VatCategory.Zero);
using var exemption = TaxExemption.Create("VATEX-SA-35", "Medicines and medical equipment");
builder.AddTaxExemption(VatCategory.Zero, 0m, exemption);
```

The totals have the taxable amount and the VAT of each category and rate:

```csharp
using var totals = invoice.Totals();
foreach (var group in totals.VatBreakdowns)
    Console.WriteLine($"{group.Category} {group.Rate}%: " +
        $"{group.TaxableAmount} + {group.TaxAmount} VAT");
```

Zero-rated and exempt items usually need a reason code. The local
[validation](https://docs.fatoority.com/csharp/guides/validation/) tells you when one is missing.

## Credit note

A credit note names the invoice it corrects and says why. Amounts stay positive.
It needs its own ID, UUID, counter and previous hash, and a payment means code like any invoice.

```csharp
using var original = OriginalInvoiceRef.Create("INV-1001");
var builder = InvoiceBuilder.NewWithReference(
    InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified, original, "Return of goods");
```

A debit note is the same with the debit-note type.

## Deduct a prepayment

The buyer already paid SAR 23 in advance (SAR 20 plus SAR 3 VAT), so SAR 92 is
left to pay. The prepayment invoice appears as an extra line with a zero price.

```csharp
using var original = OriginalInvoiceRef.Create(
    "PRE-1001", "b2a43c49-3aab-4e3b-9d67-0da45a5e33cc", "2026-10-25", "09:00:00Z");
using var exemption = TaxExemption.Create();
using var paid = VatBreakdown.Create(VatCategory.Standard, 15m, 20m, 3m, exemption);
using var advance = InvoiceLineItem.Prepayment("Advance payment", original, paid);
builder.AddItem(advance);
```

`InvoiceLineItem.Prepayment` marks the line with `386`, the code for a prepayment invoice. ZATCA requires the
ID, issue date and issue time of that invoice.

- If there are several advances, add one line for each. The prepaid amount is the sum of what they state,
  so you do not set it. If you do set it with `SetPrepaidAmount`, it must be equal to that sum.
- If an advance has more than one VAT rate, add the others to the line with `WithTaxSubtotal`.
  Start with a VAT category that this invoice also sells, or the ZATCA check gives a warning
  such as `BR-Z-01`.
- State the VAT amount as the advance invoice does. A [small rounding difference](https://docs.fatoority.com/csharp/reference/numbers/#calculated-and-supplied-values)
  is allowed. An amount that does not fit the rate, or VAT in a category other than standard, fails
  when you build the invoice.

## Next

- [Sign the invoice](https://docs.fatoority.com/csharp/guides/invoice-signing/)
- [How amounts are rounded](https://docs.fatoority.com/csharp/reference/numbers/)
- [Every field you can set](https://docs.fatoority.com/csharp/reference/invoice-model/), such as purchase orders, delivery dates and notes
