using Fatoora;
using System.Text;

if (File.Exists("response.txt"))
{
    using var response = Load();
    Console.WriteLine($"Outcome: {response.Outcome}");
    using var results = response.ValidationResults();
    foreach (var message in results.Warnings)
        Console.WriteLine($"Warning: {message.Code}");
}
else
{
    // `client.Send(request)` gives you ZATCA's answer. We made this one up.
    byte[] body = Encoding.UTF8.GetBytes(
        "{\"validationResults\": {\"status\": \"WARNING\", \"warningMessages\": [{\"code\": \"BR-KSA-98\"}]}, " +
        "\"reportingStatus\": \"REPORTED\"}");
    using var answer = ZatcaHttpResponse.Create(200, [], body);
    Store(InvoiceOperation.Reporting, answer);
    Console.WriteLine("Stored the answer. Run this again to read it.");
}

// --8<-- [start:store]
// Keeps an answer, also one that broke off. A database row with four columns works as well.
static void Store(InvoiceOperation operation, ZatcaHttpResponse response)
{
    using var body = response.Body();
    File.WriteAllBytes("response.body", body.ToArray());
    File.WriteAllText("response.txt", $"{operation} {response.Status} {response.IsComplete}");
}

// Reads the answer again. This needs no client, invoice or credentials. An answer that broke
// off throws an exception, and never gives the outcome of the part that arrived.
static ValidationResponse Load()
{
    string[] details = File.ReadAllText("response.txt").Split(' ');
    using var response = ZatcaHttpResponse.Create(
        ushort.Parse(details[1]), [], File.ReadAllBytes("response.body"), isComplete: bool.Parse(details[2]));
    return ValidationResponse.DecodeResponse(Enum.Parse<InvoiceOperation>(details[0]), response);
}
// --8<-- [end:store]
