// An ASP.NET Core minimal API that issues signed ZATCA simplified invoices.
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
        return Results.UnprocessableEntity(
            new { code = error.Code, message = error.Message });
    }
});
app.Run();

public record SaleLine(
    string Description, decimal Quantity, decimal UnitPrice);
public record Sale(string InvoiceId, SaleLine[] Lines);
public record IssuedInvoice(
    string InvoiceHash, string QrCode, decimal Payable, string Xml);

public sealed class InvoiceIssuer : IDisposable
{
    // Load the certificate and key once, not per request.
    private readonly InvoiceSigner _signer = InvoiceSigner.FromPem(
        File.ReadAllText("certificate.pem"),
        File.ReadAllText("private-key.pem"));

    // The counter and hash of the last invoice of this device. Keep
    // them in your database and update them in the same transaction
    // that stores the invoice.
    private readonly object _chain = new();
    private (ulong Counter, string Hash)? _last;

    public IssuedInvoice Issue(Sale sale)
    {
        lock (_chain)
        {
            using var position = _last is { } last
                ? ChainPosition.After(last.Counter, last.Hash)
                : ChainPosition.First();
            using var builder = InvoiceBuilder.Create(
                InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
            builder.SetId(sale.InvoiceId);
            builder.SetUuid(Guid.NewGuid().ToString());
            builder.SetIssueDatetime(DateTimeOffset.UtcNow);
            builder.SetCurrency("SAR");
            builder.SetChainPosition(position);
            using var address = Address.Create(
                "SA", "Riyadh", "King Fahd Road", "1234", "12222",
                additionalNumber: "5678", district: "Olaya");
            builder.SetSeller(
                "Example Store", address,
                "399999999900003", "7003339333", "CRN");
            using (var cash = PaymentMeans.Create("10"))
                builder.AddPaymentMeans(cash);
            foreach (var line in sale.Lines)
                builder.AddLineItem(
                    line.Description, line.Quantity, "PCE",
                    line.UnitPrice, 15m, VatCategory.Standard);

            using var invoice = builder.Build();
            using var signed = _signer.Sign(invoice);
            // An invoice that fails here was not issued, so the next
            // one can take its place.
            using var validated = signed.ValidateForIssuance(position);

            using var totals = signed.Totals();
            var issued = new IssuedInvoice(
                signed.InvoiceHash, signed.QrCode,
                totals.PayableAmount, signed.Xml);
            _last = (position.InvoiceCounter, issued.InvoiceHash);
            return issued;
        }
    }

    public void Dispose() => _signer.Dispose();
}
