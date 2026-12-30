# ZATCA Phase 2 C# SDK for .NET

Source: https://docs.fatoority.com/csharp/

Create, sign and validate a Saudi e-invoice (ZATCA Phase 2, Fatoora) in a few
minutes. This runs on your computer. You need no ZATCA account and no internet
connection after the install.

## Set up a project

You need the .NET 8 SDK or later.

```sh
dotnet new console -n ZatcaDemo
cd ZatcaDemo
dotnet add package Fatoority
```

The package is `Fatoority`; the namespace is `Fatoora`.

Then download a practice certificate and key. They are public, so use them only
for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Your first invoice

This sells two notebooks at SAR 50 each, plus 15% VAT.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/sdk/csharp/Program.cs):

```csharp title="Program.cs"
// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
using System.Globalization;
using Fatoora;

try
{
    // The place of this invoice in the chain of the device. After the first
    // one, store the counter and hash of each invoice, and use
    // ChainPosition.After(counter, hash).
    using var position = ChainPosition.First();

    // 1. Build the invoice. Totals and VAT are calculated for you.
    using var builder = InvoiceBuilder.Create(
        InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
    builder.SetId("INV-1001");
    builder.SetUuid(Guid.NewGuid().ToString());
    builder.SetIssueDatetime(DateTimeOffset.UtcNow);
    builder.SetCurrency("SAR");
    builder.SetChainPosition(position);
    using var address = Address.Create(
        "SA", "Riyadh", "King Fahd Road", "1234", "12222",
        additionalNumber: "5678", district: "Olaya");
    builder.SetSeller(
        "Example Store", address, "399999999900003", "7003339333", "CRN");
    using (var cash = PaymentMeans.Create("10")) // 10 = cash
        builder.AddPaymentMeans(cash);
    builder.AddLineItem(
        "Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
    using var invoice = builder.Build();
    using (var totals = invoice.Totals())
        Console.WriteLine(string.Create(CultureInfo.InvariantCulture,
            $"Net: {totals.LineExtension} SAR, " +
            $"VAT: {totals.TaxAmount} SAR, " +
            $"payable: {totals.PayableAmount} SAR"));

    // 2. Sign it. This adds the cryptographic stamp, the
    // invoice hash and the QR code.
    using var signer = InvoiceSigner.FromPem(
        File.ReadAllText("certificate.pem"),
        File.ReadAllText("private-key.pem"));
    using var signed = signer.Sign(invoice);
    Console.WriteLine($"Invoice hash: {signed.InvoiceHash}");
    Console.WriteLine($"QR payload: {signed.QrCode[..32]}...");

    // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
    // hash chain and certificate. It throws if a check fails.
    using var validated = signed.ValidateForIssuance(position);
    foreach (var warning in validated.Warnings)
        Console.WriteLine($"Warning: {warning.Code} {warning.Message}");
    Console.WriteLine("Local ZATCA validation: passed");

    using var checkedInvoice = validated.Invoice();
    File.WriteAllText("signed.xml", checkedInvoice.Xml);
    Console.WriteLine("Saved signed.xml");
    return 0;
}
catch (IssuanceValidationException error)
{
    foreach (var finding in error.Findings)
        Console.Error.WriteLine(
            $"{finding.Severity}: {finding.Code} {finding.Message}");
    Console.Error.WriteLine(
        "Local ZATCA validation failed; nothing was saved");
    return 1;
}
catch (FatooraException error)
{
    Console.Error.WriteLine(
        $"{error.GetType().Name} (code {error.Code}): {error.Message}");
    return 1;
}

```

Run it:

```sh
dotnet run
```

You should see:

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

`signed.xml` is a complete Phase 2 invoice, with its signature, hash and QR code.
Your hash will be different, because every invoice has its own ID and time.

## What happened

1. You gave the seller and the items, and fatoority calculated the VAT and wrote the XML.
2. Signing added the signature, the hash and the QR code.
3. The strict check ran all of ZATCA's business rules on your computer. It also compared the
   invoice with the certificate and with its place in the chain.

Nothing was sent to ZATCA. [How e-invoicing works](https://docs.fatoority.com/csharp/concepts/e-invoicing/) explains the
signature, the chain and the two kinds of invoice in five minutes.

## Add it to your application

There is a complete example for [ASP.NET Core](https://docs.fatoority.com/csharp/guides/aspnet-core/). In a worker service
or a desktop app the code is the same.

Wherever it runs, four things matter:

- Load the certificate and key once, when the application starts, and reuse the signer.
- Keep the counter and the last hash in your database, because every invoice contains the hash
  of the one before it. Lock the device while you issue an invoice, and save everything in one
  transaction.
- Store the signed XML exactly as you got it. Even formatting it breaks the signature.
- ZATCA must clear a standard (B2B) invoice before you give it to the buyer. You can hand over a
  simplified (B2C) invoice right away, and report it within 24 hours.

## Common errors

| You see | Do this |
| --- | --- |
| `The type or namespace name 'Fatoority' could not be found` | `using Fatoora;`. The package and the namespace have different names. |
| `'Environment' does not contain a definition for 'NonProduction'` | Use `ZatcaEnvironment`. `Environment` is a .NET class. |
| `DllNotFoundException` on another system | Run on Linux x64 (not Alpine), Windows x64 or an Apple Silicon Mac. In Docker, use a Debian image such as `mcr.microsoft.com/dotnet/aspnet:8.0`. |
| `DllNotFoundException` or `VCRUNTIME140.dll` on Windows | Install the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist). |

[Fix common errors](https://docs.fatoority.com/csharp/guides/troubleshooting/) has the errors from building, validating and
sending. For a ZATCA code such as `BR-KSA-98`, see
[ZATCA errors explained](https://fatoority.com/errors/).

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually. The library checks the schema and all 257
business rules of ZATCA's SDK, but ZATCA has the final word. See
[what local validation proves](https://docs.fatoority.com/csharp/concepts/validation/).

**Which invoices can it create?** Standard (B2B) and simplified (B2C) tax invoices, credit notes,
debit notes and prepayments.

**Does it support .NET Framework?** No. You need .NET 8 or later.

**Does it run in Docker?** Yes, on a Debian image for x86-64, such as
`mcr.microsoft.com/dotnet/aspnet:8.0`. Alpine is not supported.

**How fast is it?** In [our benchmarks](https://docs.fatoority.com/benchmarks/), validation was over 200 times as fast
as ZATCA's own .NET SDK, and signing 11 to 15 times.

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](https://docs.fatoority.com/csharp/reference/xml-and-schemas/#licenses).

## Next

- [Send your first sandbox invoice](https://docs.fatoority.com/csharp/guides/sandbox-walkthrough/)  
  One complete program that you run offline, then against ZATCA's test system.
- [Discounts, VAT and credit notes](https://docs.fatoority.com/csharp/guides/invoice-recipes/)  
  Short recipes, with prepayments and other VAT rates.
- [Validate an invoice](https://docs.fatoority.com/csharp/guides/validation/)  
  Check your own invoices, or those of another system.
- [Read the QR code](https://docs.fatoority.com/csharp/guides/qr/)  
  Get its text and draw it on a receipt.
- [Create a CSR and private key](https://docs.fatoority.com/csharp/guides/csr/)  
  The first step to register a device with ZATCA.
- [Report and clear invoices](https://docs.fatoority.com/csharp/guides/api/)  
  Get credentials, send invoices and read the result.
- [Sign with an HSM or KMS](https://docs.fatoority.com/csharp/guides/external-signing/)  
  Keep the private key out of your application.
- [Go live](https://docs.fatoority.com/csharp/guides/go-live/)  
  Move from the sandbox to production.
