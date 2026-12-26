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
    // This is where your HTTP client gets ZATCA's answer. We made this one up.
    byte[] body = Encoding.UTF8.GetBytes(
        "{\"validationResults\": {\"status\": \"WARNING\", \"warningMessages\": [{\"code\": \"BR-KSA-98\"}]}, " +
        "\"reportingStatus\": \"REPORTED\"}");
    Store(InvoiceOperation.Reporting, 200, body);
    Console.WriteLine("Stored the answer. Run this again to read it.");
}

// --8<-- [start:store]
// Keeps an answer. A database row with three columns works as well.
static void Store(InvoiceOperation operation, ushort status, byte[] body)
{
    File.WriteAllBytes("response.body", body);
    File.WriteAllText("response.txt", $"{operation} {status}");
}

// Reads the answer again. This needs no client, invoice or credentials.
static ValidationResponse Load()
{
    string[] details = File.ReadAllText("response.txt").Split(' ');
    return ValidationResponse.DecodeResponse(
        Enum.Parse<InvoiceOperation>(details[0]), ushort.Parse(details[1]), File.ReadAllBytes("response.body"));
}
// --8<-- [end:store]
