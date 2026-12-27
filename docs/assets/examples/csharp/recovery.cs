using Fatoora;
using System.Text;

if (File.Exists("response.txt"))
{
    using var response = Load();
    Console.WriteLine($"Outcome: {response.Outcome}");
    using var results = response.ValidationResults();
    for (nuint i = 0; i < results.WarningLen; i++)
    {
        using var message = results.WarningMessage(i);
        Console.WriteLine($"Warning: {message.Code}");
    }
}
else
{
    // `client.Send(request)` gives you ZATCA's answer. We made this one up.
    byte[] body = Encoding.UTF8.GetBytes(
        "{\"validationResults\": {\"status\": \"WARNING\", \"warningMessages\": [{\"code\": \"BR-KSA-98\"}]}, " +
        "\"reportingStatus\": \"REPORTED\"}");
    using var answer = ZatcaHttpResponse.Create(200, new Dictionary<string, IEnumerable<string>>(), body);
    Store(InvoiceOperation.Reporting, answer);
    Console.WriteLine("Stored the answer. Run this again to read it.");
}

// --8<-- [start:store]
// Keeps an answer. A database row with three columns works as well.
static void Store(InvoiceOperation operation, ZatcaHttpResponse response)
{
    if (!response.IsComplete) return; // It broke off, so it proves nothing. Send the same signed XML again.
    using var body = response.Body();
    File.WriteAllBytes("response.body", body.ToArray());
    File.WriteAllText("response.txt", $"{operation} {response.Status}");
}

// Reads the answer again. This needs no client, invoice or credentials.
static ValidationResponse Load()
{
    string[] details = File.ReadAllText("response.txt").Split(' ');
    return ValidationResponse.DecodeResponse(
        Enum.Parse<InvoiceOperation>(details[0]), ushort.Parse(details[1]), File.ReadAllBytes("response.body"));
}
// --8<-- [end:store]
