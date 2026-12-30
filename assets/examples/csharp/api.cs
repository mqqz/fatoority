using Fatoora;

// Use credentials issued for this same environment.
const ZatcaEnvironment environment = ZatcaEnvironment.NonProduction;
string token = Environment.GetEnvironmentVariable("ZATCA_TOKEN")
    ?? throw new InvalidOperationException("Set ZATCA_TOKEN first");
string secret = Environment.GetEnvironmentVariable("ZATCA_SECRET")
    ?? throw new InvalidOperationException("Set ZATCA_SECRET first");
using var config = Config.Create(environment);
using var client = ZatcaClient.Create(config);
using var credentials =
    ProductionCsid.Create(environment, null, token, secret);
using var invoice = SignedInvoice.FromXml(File.ReadAllText("signed.xml"));
using var response =
    client.ReportSimplifiedInvoice(invoice, credentials, "en");
response.EnsureAccepted();
Console.WriteLine("Invoice reporting accepted");
