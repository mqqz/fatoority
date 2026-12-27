// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
using System.Globalization;
using Fatoora;

try
{
    // The place of this invoice in the chain of the device. After the first one, store the
    // counter and hash of each invoice, and use ChainPosition.After(counter, hash).
    using var position = ChainPosition.First();

    // 1. Build the invoice. Totals and VAT are calculated for you.
    using var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
    builder.SetId("INV-1001");
    builder.SetUuid(Guid.NewGuid().ToString());
    builder.SetIssueDatetime(DateTime.UtcNow.ToString("yyyy-MM-dd'T'HH:mm:ss'Z'", CultureInfo.InvariantCulture));
    builder.SetCurrency("SAR");
    builder.SetChainPosition(position);
    builder.SetVatCategory(VatCategory.Standard);
    using var address = Address.Create("SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
    builder.SetSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
    using (var cash = PaymentMeans.Create("10", null)) // 10 = cash
        builder.AddPaymentMeans(cash);
    builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    using var invoice = builder.Build();
    using (var totals = invoice.Totals())
        Console.WriteLine(FormattableString.Invariant(
            $"Net: {totals.LineExtension} SAR, VAT: {totals.TaxAmount} SAR, payable: {totals.PayableAmount} SAR"));

    // 2. Sign it. This adds the cryptographic stamp, the invoice hash and the QR code.
    using var signer = InvoiceSigner.FromPem(File.ReadAllText("certificate.pem"), File.ReadAllText("private-key.pem"));
    using var signed = signer.Sign(invoice);
    Console.WriteLine($"Invoice hash: {signed.InvoiceHash}");
    Console.WriteLine($"QR payload: {signed.QrCode[..32]}...");

    // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR, hash chain and
    // certificate. It throws if a check fails.
    using var validated = signed.ValidateForIssuance(position);
    for (nuint i = 0; i < validated.WarningsLen; i++)
    {
        using var warning = validated.Warning(i);
        Console.WriteLine($"Warning: {warning.Code} {warning.Message}");
    }
    Console.WriteLine("Local ZATCA validation: passed");

    using var checkedInvoice = validated.Invoice();
    File.WriteAllText("signed.xml", checkedInvoice.Xml);
    Console.WriteLine("Saved signed.xml");
    return 0;
}
catch (IssuanceValidationException error)
{
    foreach (var finding in error.Findings)
        Console.Error.WriteLine($"{finding.Severity}: {finding.Code} {finding.Message}");
    Console.Error.WriteLine("Local ZATCA validation failed; nothing was saved");
    return 1;
}
catch (FatooraException error)
{
    Console.Error.WriteLine($"{error.GetType().Name} (code {error.Code}): {error.Message}");
    return 1;
}
