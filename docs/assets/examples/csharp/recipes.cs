// Pricing, VAT, credit note and prepayment recipes. Each section adds to creation.cs.
using Fatoora;

Check("price-per-pack", PricePerPack(), 36m, 276m);
Check("document-discount", DocumentDiscount(), 13.50m, 103.50m);
Check("mixed-vat", MixedVat(), 15m, 165m);
Check("credit-note", CreditNote(), 15m, 115m);
Check("prepayment", Prepayment(), 15m, 92m);

static InvoiceBuilder PricePerPack()
{
    var builder = NewInvoice();
    // --8<-- [start:price-per-pack]
    using var line = LineItemBuilder.Create();
    line.SetItemName("Notebook");
    line.SetInvoicedQuantity(25m);
    line.SetInvoicedQuantityUnitCode("PCE");
    line.SetItemNetPrice(100m); // SAR 100 for ...
    line.SetItemPriceBaseQuantity(10m); // ... every 10 units
    line.SetVatCategory(VatCategory.Standard);
    line.SetVatRate(15m);
    using var amount = Adjustment.Amount(10m);
    using var discount = amount.WithReason("Volume discount", null);
    line.AddAllowance(discount);
    using var item = line.Build();
    builder.AddItem(item);
    // --8<-- [end:price-per-pack]
    return builder;
}

static InvoiceBuilder DocumentDiscount()
{
    var builder = NewInvoice();
    builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    // --8<-- [start:document-discount]
    using var amount = Adjustment.Amount(10m);
    using var discount = amount.WithReason("Loyalty discount", null);
    using var exemption = TaxExemption.Create(null, null); // None: the discount is standard-rated.
    builder.AddAllowance(discount, VatCategory.Standard, 15m, exemption);
    // --8<-- [end:document-discount]
    return builder;
}

static InvoiceBuilder MixedVat()
{
    var builder = NewInvoice();
    builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    // --8<-- [start:mixed-vat]
    builder.AddLineItem("Medicine", 1m, "PCE", 50m, 0m, VatCategory.Zero);
    using var exemption = TaxExemption.Create("VATEX-SA-35", "Medicines and medical equipment");
    builder.AddTaxExemption(VatCategory.Zero, 0m, exemption);
    // --8<-- [end:mixed-vat]
    return builder;
}

static InvoiceBuilder CreditNote()
{
    // --8<-- [start:credit-note]
    using var original = OriginalInvoiceRef.Create("INV-1001", null, null, null, null);
    var builder = InvoiceBuilder.NewWithReference(
        InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified, original, "Return of goods");
    // --8<-- [end:credit-note]
    SetHeader(builder);
    builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    return builder;
}

static InvoiceBuilder Prepayment()
{
    var builder = NewInvoice();
    builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    // --8<-- [start:prepayment]
    using var line = LineItemBuilder.Create();
    line.SetItemName("Advance payment");
    line.SetInvoicedQuantity(0m);
    line.SetInvoicedQuantityUnitCode("PCE");
    line.SetItemNetPrice(0m);
    line.SetVatCategory(VatCategory.Standard);
    line.SetVatRate(15m);
    using var original = OriginalInvoiceRef.Create(
        "PRE-1001", "b2a43c49-3aab-4e3b-9d67-0da45a5e33cc", "2026-10-25", "09:00:00Z", "386");
    line.AddDocumentReference(original);
    using var exemption = TaxExemption.Create(null, null);
    using var paid = VatBreakdown.Create(VatCategory.Standard, 15m, 20m, 3m, exemption);
    line.AddTaxSubtotal(paid);
    using var advance = line.Build();
    builder.AddItem(advance);
    builder.SetPrepaidAmount(23m);
    // --8<-- [end:prepayment]
    return builder;
}

static InvoiceBuilder NewInvoice()
{
    var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
    SetHeader(builder);
    return builder;
}

static void SetHeader(InvoiceBuilder builder)
{
    builder.SetId("INV-1002");
    builder.SetUuid("0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11");
    builder.SetIssueDatetime("2026-10-26T09:30:00Z");
    builder.SetCurrency("SAR");
    builder.SetInvoiceCounter(2);
    builder.SetPreviousInvoiceHash("NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==");
    builder.SetVatCategory(VatCategory.Standard);
    using var address = Address.Create("SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
    builder.SetSeller("Example Store", address, "399999999900003", null, null);
    using var cash = PaymentMeans.Create("10", null);
    builder.AddPaymentMeans(cash);
}

static void Check(string name, InvoiceBuilder builder, decimal vat, decimal payable)
{
    using (builder)
    using (var invoice = builder.Build())
    using (var totals = invoice.Totals())
    {
        if (totals.TaxAmount != vat || totals.PayableAmount != payable)
            throw new InvalidOperationException($"{name}: unexpected totals");
        Console.WriteLine($"{name}: VAT {totals.TaxAmount}, payable {totals.PayableAmount}");
    }
}
