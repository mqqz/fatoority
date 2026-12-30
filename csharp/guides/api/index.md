# Report and clear invoices

Source: https://docs.fatoority.com/csharp/guides/api/

A simplified (B2C) invoice is **reported** within 24 hours. A standard (B2B)
invoice is **cleared** before the buyer gets it. Both need credentials.

You need [a project with the package installed](https://docs.fatoority.com/csharp/#set-up-a-project) and
[a signed invoice](https://docs.fatoority.com/csharp/guides/invoice-signing/) saved as `signed.xml`. It must be signed
with the certificate that belongs to your credentials.

## Get credentials

You do this once per device.

1. [Create a CSR and private key](https://docs.fatoority.com/csharp/guides/csr/).
   To read the saved files again, use
   `Csr.FromPem` and `SigningKey.FromPem`.
2. Get a one-time password (OTP) from the Fatoora portal. In the sandbox, use the
   one in the [developer portal](https://sandbox.zatca.gov.sa/IntegrationSandbox).
3. Exchange both for temporary credentials. Sign your sample invoices with the
   certificate in them, send the samples, and ask for the final credentials:

```csharp
static ProductionCsid Onboard(ZatcaClient client, Csr csr, SigningKey key, string otp, IEnumerable<FinalizedInvoice> samples)
{
    using var compliance = client.RequestComplianceCsid(csr, otp);
    using var certificate = compliance.Certificate();
    using var signer = InvoiceSigner.Create(certificate, key);
    foreach (var sample in samples)
    {
        using var invoice = signer.Sign(sample);
        using var response = client.CheckInvoiceCompliance(invoice, compliance);
        response.EnsureAccepted();
    }
    return client.RequestProductionCsid(compliance);
}
```

Send one sample of each document your CSR allows: invoice, credit note and debit
note, for simplified and for standard invoices. Keep the key and the final token and
secret in a secret store.

## Sign with your certificate

The token of your credentials holds your certificate, so you do not need to store it
separately. Real invoices need the certificate of the **final** credentials:

```csharp
// Signs real invoices with the certificate in the final credentials.
static InvoiceSigner CreateSigner(ProductionCsid credentials, SigningKey key)
{
    using var certificate = credentials.Certificate();
    Console.WriteLine($"Renew before {certificate.NotAfter}");
    return InvoiceSigner.Create(certificate, key);
}
```

A key that does not belong to the certificate is an error. If the key is in an HSM or KMS,
[use the certificate to sign there](https://docs.fatoority.com/csharp/guides/external-signing/) instead of creating a signer.

**The sandbox gives everyone the same final certificate**

The final certificate in the sandbox is ZATCA's public sample, not one for your key. Sign
with the [practice certificate and key](https://docs.fatoority.com/csharp/guides/invoice-signing/), which are that sample, and send
the invoice with the token and secret you got. In simulation and production, the
certificate belongs to your own key.

The [first sandbox invoice](https://docs.fatoority.com/csharp/guides/sandbox-walkthrough/) walks through this step by step.

## Report an invoice

Set `ZATCA_TOKEN` and `ZATCA_SECRET` to the final credentials. This sends a real
request to the sandbox.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/csharp/api.cs):

```csharp title="Program.cs"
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

```

Run it:

```sh
dotnet run
```

You should see:

```text
Invoice reporting accepted
```

The call blocks its thread. In an `async` method, use `Task.Run`, or send a
[prepared request](https://docs.fatoority.com/csharp/reference/stored-responses/#http-failures-and-custom-transport)
with your own `HttpClient`.

## Read the result

A `200` status is not enough: ZATCA can send it and still reject the invoice.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 16, "rankSpacing": 28, "padding": 10}}}%%
flowchart TD
  sent["ZATCA responded,<br>or not"] --> good("Accepted or<br>duplicate?")
  good -->|Yes| store["Store the<br>response"]
  good -->|No| refused("Rejected?")
  refused -->|Yes| new["Fix the data,<br>issue a new<br>invoice"]
  refused -->|No| open("No clear response,<br>HTTP 429 or 5xx?")
  open -->|Yes| again["Send the<br>same signed<br>XML again"]
  open -->|No| fix["Fix the cause,<br>such as the<br>credentials"]
  classDef good stroke:#1f8a64,stroke-width:2px
  classDef bad stroke:#e0443a,stroke-width:2px
  classDef wait stroke:#b07a1a,stroke-width:2px
  class store good
  class new bad
  class again,fix wait
```

| Result | What to do |
| --- | --- |
| **Accepted** | Store the response with the invoice. Look at any warnings. |
| **Duplicate** | ZATCA already has it. Treat it as sent. |
| **Rejected** | Read the messages, fix the data, and issue a **new** invoice. |
| **No response** after a timeout, or a server error | ZATCA may have the invoice. Send **the same signed XML** again later. |

**Unusual responses**

| Result | What to do |
| --- | --- |
| **Unknown** because the response has no status that you know | This is no rejection. Send **the same signed XML** again. If the response is the same, look into it. |
| HTTP 400 that does not clearly say that the invoice was rejected | Do **not** issue a new invoice. Keep the response and read its message. If it does not say what is wrong, ask ZATCA. |

The `EnsureAccepted` call in the example passes for an accepted invoice and for a duplicate. It
promises nothing else: a duplicate can have any status, and an accepted one can come without the cleared invoice.

The library sends each request once. `ShouldResendToConfirm` on the response and on the error tells you when to send
the same XML again: see [Send again safely](https://docs.fatoority.com/csharp/reference/send-again/).

**Never build or sign an invoice twice**

ZATCA recognizes a repeat by its UUID and hash. An invoice that you build again, with a new
UUID or time, is a different invoice, so the sale could be reported twice. If you only sign it
again, the hash stays the same, but the signature and the QR code change: your copy is then
not the document that ZATCA has. Store the signed XML and send that.

## Clear a standard invoice

The steps are the same, with one difference: ZATCA stamps the invoice and sends it
back. **Give the buyer that version.**

```csharp
// Returns the cleared XML, which is the invoice to give the buyer.
// Null means that ZATCA accepted the invoice, but did not return it. Look
// for the cleared invoice in an earlier response. Do not give the buyer
// the XML you sent. Any other problem throws.
static string? Clear(ZatcaClient client, SignedInvoice invoice, ProductionCsid credentials)
{
    using var response = client.ClearStandardInvoice(invoice, credentials, "en");
    using var cleared = response.MatchClearedInvoice(invoice);
    return cleared?.Xml;
}
```

The example also checks that ZATCA returned the invoice you sent, and not another one. It returns no
invoice if ZATCA accepted yours without sending it back.
[The cleared invoice](https://docs.fatoority.com/csharp/reference/cleared-invoices/) explains what is checked, what is
not, and what each error means.

Store the cleared invoice as soon as you get it. If you send the same invoice again, you get a duplicate. That response
normally has the cleared invoice too, but do not count on it: use the one you stored.
**When ZATCA has cleared an invoice, never give the buyer the XML you sent:** it does not have ZATCA's stamp.

### If ZATCA has disabled clearance

**New in 0.9** ZATCA can disable clearance for a time. It then responds to a clearance request with HTTP 303 and a message, and
standard invoices are reported instead.

The library tells you, and you decide whether to report the same signed invoice:

```csharp
// Clears a standard invoice, or reports the same one if ZATCA
// says that clearance is disabled. Check the outcome of the
// response, and dispose it.
static ValidationResponse ClearOrReport(ZatcaClient client, SignedInvoice invoice, ProductionCsid credentials)
{
    try
    {
        return client.ClearStandardInvoice(invoice, credentials, "en");
    }
    catch (ClearanceDisabledException)
    {
        return client.ReportStandardInvoice(invoice, credentials, "en");
    }
}
```

When you report an invoice, no invoice comes back, only a status. ZATCA's documents do not say what to give the buyer
then, so ask ZATCA.
[When clearance is disabled](https://docs.fatoority.com/csharp/reference/clearance-disabled/) explains when to use this, and what nobody could test in simulation or production yet.

## Next

- [Go live](https://docs.fatoority.com/csharp/guides/go-live/)
- [Renew your credentials](https://docs.fatoority.com/csharp/guides/renewal/)
- [Fix common errors](https://docs.fatoority.com/csharp/guides/troubleshooting/)
- [API client reference](https://docs.fatoority.com/csharp/reference/api-client/), with timeouts, proxies and every call
