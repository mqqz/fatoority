using Fatoora;

string xml = File.ReadAllText("invoice.xml");
if (args.Contains("--zatca"))
{
    using var report = Xml.ValidateZatca(xml, new ZatcaValidationOptions
    {
        PreviousInvoiceHash = File.ReadAllText("previous-hash.txt").Trim(),
    });
    Console.WriteLine(report.ToJson());
    Environment.ExitCode = report.IsValid ? 0 : 1;
}
else
{
    Xml.Validate(xml);
    Console.WriteLine("XSD valid");
}
