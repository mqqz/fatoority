# Create an invoice

Source: https://docs.fatoority.com/csharp/guides/invoice-creation/

You give the seller and the items. fatoority calculates the VAT and totals and
writes the XML. This example sells two notebooks at SAR 50 each.

You need [a project with the package installed](https://docs.fatoority.com/csharp/#set-up-a-project).

Save this file, or [download it](https://docs.fatoority.com/assets/examples/csharp/creation.cs):

```csharp title="Program.cs"
using Fatoora;

using var address = Address.Create(
    "SA", "Riyadh", "King Fahd Road", "1234", "12222",
    additionalNumber: "5678", district: "Olaya");
using var cash = PaymentMeans.Create("10"); // 10 = cash
using var builder = InvoiceBuilder.Create(
    InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
builder.SetId("INV-1001");
builder.SetUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d");
builder.SetIssueDatetime(
    new DateTimeOffset(2026, 10, 26, 12, 0, 0, TimeSpan.FromHours(3)));
builder.SetCurrency("SAR");
// The device's first invoice. For the next one, use
// ChainPosition.After(counter, hash).
using var position = ChainPosition.First();
builder.SetChainPosition(position);
builder.SetSeller(
    "Example Store", address, "399999999900003", "7003339333", "CRN");
builder.AddPaymentMeans(cash);
builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);

using var invoice = builder.Build();
File.WriteAllText("invoice.xml", invoice.Xml);
using var totals = invoice.Totals();
Console.WriteLine($"VAT: {totals.TaxAmount} SAR");
Console.WriteLine($"Payable: {totals.PayableAmount} SAR");
Console.WriteLine("Saved invoice.xml");

```

Run it:

```sh
dotnet run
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
  before; see [time of issue](https://docs.fatoority.com/csharp/reference/invoice-model/#issue-time).
- Its place in the chain: its counter, and the hash of the
  [invoice before it](https://docs.fatoority.com/csharp/concepts/e-invoicing/#invoices-form-a-chain). This one is the first of its
  device. For the next one, see [chain position](https://docs.fatoority.com/csharp/reference/invoice-model/#chain-position).
- The seller, with a VAT number and address. A standard (B2B) invoice also needs the buyer.
- At least one item, with its price before VAT.

Amounts are `decimal`, so nothing is rounded on the way in.

## Next

- [Add discounts, other VAT rates and credit notes](https://docs.fatoority.com/csharp/guides/invoice-recipes/)
- [Sign the invoice](https://docs.fatoority.com/csharp/guides/invoice-signing/)
- [Every field you can set](https://docs.fatoority.com/csharp/reference/invoice-model/)
