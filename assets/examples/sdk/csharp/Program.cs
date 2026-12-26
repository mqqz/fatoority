// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
using System.Globalization;
using System.Text.Json;
using Fatoora;

// Hash of the previous invoice from this device. A device's first invoice uses
// this fixed value; afterwards, store each invoice hash and pass it to the next.
const string PreviousHash = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

try
{
    // 1. Build the invoice. Totals and VAT are calculated for you.
    using var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
    builder.SetId("INV-1001");
    builder.SetUuid(Guid.NewGuid().ToString());
    builder.SetIssueDatetime(DateTime.UtcNow.ToString("yyyy-MM-dd'T'HH:mm:ss'Z'", CultureInfo.InvariantCulture));
    builder.SetCurrency("SAR");
    builder.SetInvoiceCounter(1);
    builder.SetPreviousInvoiceHash(PreviousHash);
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
    string signedXml = signed.Xml;
    Console.WriteLine($"Invoice hash: {signed.InvoiceHash}");
    Console.WriteLine($"QR payload: {signed.QrCode[..32]}...");

    // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR and hash chain.
    using var report = Xml.ValidateZatca(signedXml,
        JsonSerializer.Serialize(new { previous_invoice_hash = PreviousHash }));
    for (nuint s = 0; s < report.StagesLen; s++)
    {
        using var stage = report.Stage(s);
        for (nuint f = 0; f < stage.FindingsLen; f++)
        {
            using var finding = stage.Finding(f);
            Console.WriteLine($"{finding.Severity}: {finding.Code} {finding.Message}");
        }
    }
    if (!report.IsValid)
    {
        Console.Error.WriteLine("Local ZATCA validation failed; nothing was saved");
        return 1;
    }
    Console.WriteLine("Local ZATCA validation: passed");

    File.WriteAllText("signed.xml", signedXml);
    Console.WriteLine("Saved signed.xml");
    return 0;
}
catch (FatooraException error)
{
    Console.Error.WriteLine($"{error.GetType().Name} (code {error.Code}): {error.Message}");
    return 1;
}
