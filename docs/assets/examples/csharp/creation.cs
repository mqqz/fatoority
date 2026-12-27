using Fatoora;

using var address = Address.Create("SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
using var cash = PaymentMeans.Create("10"); // 10 = cash
using var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
builder.SetId("INV-1001");
builder.SetUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d");
builder.SetIssueDatetime(new DateTimeOffset(2026, 10, 26, 12, 0, 0, TimeSpan.FromHours(3)));
builder.SetCurrency("SAR");
// Demonstration predecessor; use your own invoice history in production.
builder.SetPreviousInvoiceHash("NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==");
builder.SetInvoiceCounter(1);
builder.SetVatCategory(VatCategory.Standard);
builder.SetSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
builder.AddPaymentMeans(cash);
builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);

using var invoice = builder.Build();
File.WriteAllText("invoice.xml", invoice.Xml);
using var totals = invoice.Totals();
Console.WriteLine($"VAT: {totals.TaxAmount} SAR");
Console.WriteLine($"Payable: {totals.PayableAmount} SAR");
Console.WriteLine("Saved invoice.xml");
