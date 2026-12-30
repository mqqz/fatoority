// Pricing, VAT, credit note and prepayment recipes. Each
// section adds to creation.cs.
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
    using var discount = amount.WithReason("Volume discount");
    line.AddAllowance(discount);
    using var item = line.Build();
    builder.AddItem(item);
    // --8<-- [end:price-per-pack]
    return builder;
}

static InvoiceBuilder DocumentDiscount()
{
    var builder = NewInvoice();
    builder.AddLineItem(
        "Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    // --8<-- [start:document-discount]
    using var amount = Adjustment.Amount(10m);
    using var discount = amount.WithReason("Loyalty discount");
    using var exemption = TaxExemption.Create(); // None: the discount is standard-rated.
    builder.AddAllowance(discount, VatCategory.Standard, 15m, exemption);
    // --8<-- [end:document-discount]
    return builder;
}

static InvoiceBuilder MixedVat()
{
    var builder = NewInvoice();
    builder.AddLineItem(
        "Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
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
    using var original = OriginalInvoiceRef.Create("INV-1001");
    var builder = InvoiceBuilder.NewWithReference(
        InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified, original, "Return of goods");
    // --8<-- [end:credit-note]
    SetHeader(builder);
    builder.AddLineItem(
        "Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    return builder;
}

static InvoiceBuilder Prepayment()
{
    var builder = NewInvoice();
    builder.AddLineItem(
        "Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    // --8<-- [start:prepayment]
    using var original = OriginalInvoiceRef.Create(
        "PRE-1001", "b2a43c49-3aab-4e3b-9d67-0da45a5e33cc", "2026-10-25", "09:00:00Z");
    using var exemption = TaxExemption.Create();
    using var paid = VatBreakdown.Create(VatCategory.Standard, 15m, 20m, 3m, exemption);
    using var advance = InvoiceLineItem.Prepayment("Advance payment", original, paid);
    builder.AddItem(advance);
    // --8<-- [end:prepayment]
    return builder;
}

static InvoiceBuilder NewInvoice()
{
    var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
    SetHeader(builder);
    return builder;
}

static void SetHeader(InvoiceBuilder builder)
{
    builder.SetId("INV-1002");
    builder.SetUuid("0a1f4f6e-6c0a-4b0f-9b53-6a3f0f6f2c11");
    builder.SetIssueDatetime(new DateTimeOffset(2026, 10, 26, 12, 30, 0, TimeSpan.FromHours(3)));
    builder.SetCurrency("SAR");
    // INV-1001 from creation.cs came before this one. Use the
    // counter and hash you stored.
    using var position = ChainPosition.After(1, "nLj2Twaqy+N9jwxfSZSpu6e/UpdJu+06nwp/rk9hY84=");
    builder.SetChainPosition(position);
    using var address = Address.Create(
        "SA", "Riyadh", "King Fahd Road", "1234", "12222",
        additionalNumber: "5678", district: "Olaya");
    builder.SetSeller("Example Store", address, "399999999900003");
    using var cash = PaymentMeans.Create("10");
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
