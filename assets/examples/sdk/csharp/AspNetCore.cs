// An ASP.NET Core minimal API that issues signed ZATCA simplified invoices.
using System.Globalization;
using System.Text.Json;
using Fatoora;

var builder = WebApplication.CreateBuilder(args);
builder.Services.AddSingleton<InvoiceIssuer>();
var app = builder.Build();

app.MapPost("/invoices", (Sale sale, InvoiceIssuer issuer) =>
{
    try
    {
        return Results.Ok(issuer.Issue(sale));
    }
    catch (FatooraException error)
    {
        return Results.UnprocessableEntity(new { code = error.Code, message = error.Message });
    }
});
app.Run();

public record SaleLine(string Description, decimal Quantity, decimal UnitPrice);
public record Sale(string InvoiceId, SaleLine[] Lines);
public record IssuedInvoice(string InvoiceHash, string QrCode, decimal Payable, string Xml);

public sealed class InvoiceIssuer : IDisposable
{
    // Load the certificate and key once, not per request.
    private readonly InvoiceSigner _signer = InvoiceSigner.FromPem(
        File.ReadAllText("certificate.pem"), File.ReadAllText("private-key.pem"));

    // The counter and previous hash form a chain per device. Keep them in your
    // database and update them in the same transaction that stores the invoice.
    private readonly object _chain = new();
    private ulong _counter;
    private string _previousHash = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

    public IssuedInvoice Issue(Sale sale)
    {
        lock (_chain)
        {
            using var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
            builder.SetId(sale.InvoiceId);
            builder.SetUuid(Guid.NewGuid().ToString());
            builder.SetIssueDatetime(DateTime.UtcNow.ToString("yyyy-MM-dd'T'HH:mm:ss'Z'", CultureInfo.InvariantCulture));
            builder.SetCurrency("SAR");
            builder.SetInvoiceCounter(_counter + 1);
            builder.SetPreviousInvoiceHash(_previousHash);
            builder.SetVatCategory(VatCategory.Standard);
            using var address = Address.Create("SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
            builder.SetSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
            using (var cash = PaymentMeans.Create("10", null))
                builder.AddPaymentMeans(cash);
            foreach (var line in sale.Lines)
                builder.AddLineItem(line.Description, line.Quantity, "PCE", line.UnitPrice, 15m, VatCategory.Standard);

            using var invoice = builder.Build();
            using var signed = _signer.Sign(invoice);
            string xml = signed.Xml;
            using var report = Xml.ValidateZatca(xml,
                JsonSerializer.Serialize(new { previous_invoice_hash = _previousHash }));
            if (!report.IsValid)
                throw new InvalidOperationException("Local ZATCA validation failed: " + report.ToJson());

            using var totals = signed.Totals();
            var issued = new IssuedInvoice(signed.InvoiceHash, signed.QrCode, totals.PayableAmount, xml);
            _counter++;
            _previousHash = issued.InvoiceHash;
            return issued;
        }
    }

    public void Dispose() => _signer.Dispose();
}
