# fatoority: ZATCA Phase 2 SDK for C# and .NET

fatoority is an open-source .NET library for Saudi e-invoicing (Fatoora). It builds, signs, checks
and submits ZATCA invoices, and it needs neither Java nor ZATCA's own SDK.

[Documentation](https://docs.fatoority.com/csharp/) · [Free ZATCA tools](https://fatoority.com/tools/) ·
[ZATCA errors explained](https://fatoority.com/errors/) · [Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

- Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL 2.1 XML
- VAT and totals, calculated with `decimal`
- Offline UBL 2.1 validation and ZATCA SDK 238-R3.4.8 business rules (257 assertion sites, 245 distinct rule IDs)
- Signatures, invoice hashes and QR codes, with the key in memory or in an HSM or KMS
- CSRs, and the compliance and production credentials (CSIDs) of a device
- Reporting and clearance, with the built-in client or your own `HttpClient`

> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

## Installation

```sh
dotnet add package Fatoority
```

The namespace is `Fatoora`. You need .NET 8 or later; .NET Framework is not supported. NuGet picks
the native library for your platform:

| Runtime identifier | Platform |
| --- | --- |
| `linux-x64` | Linux on x86-64 with glibc 2.28 or later. Alpine is not supported. |
| `win-x64` | Windows on x86-64 |
| `osx-arm64` | macOS on Apple silicon |

Windows also needs the
[Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist).
The native DLL imports `VCRUNTIME140.dll`, which is not in the package. Install it with your
application if a computer may not have it.

## Quick start

This program builds a simplified invoice, signs it and runs the strict check: the schema,
ZATCA's rules, the signature, the QR code, the certificate and the invoice's place in the chain.
Nothing is sent. You need fatoority 0.9 or later.

To try it without a ZATCA account, save
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples)
next to your program. They are public, so use them only for testing.

```csharp
using Fatoora;

// The device's first invoice. For the next one, use ChainPosition.After(counter, hash).
using var position = ChainPosition.First();

using var address = Address.Create("SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
using var cash = PaymentMeans.Create("10"); // 10 = cash
using var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
builder.SetId("INV-1001");
builder.SetUuid(Guid.NewGuid().ToString());
builder.SetIssueDatetime(DateTimeOffset.UtcNow);
builder.SetCurrency("SAR");
builder.SetChainPosition(position);
builder.SetSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
builder.AddPaymentMeans(cash);
builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
using var invoice = builder.Build();
using (var totals = invoice.Totals())
    Console.WriteLine($"{totals.TaxAmount} {totals.PayableAmount}"); // 15 115

// Sign with the certificate and key of your device.
using var signer = InvoiceSigner.FromPem(File.ReadAllText("certificate.pem"), File.ReadAllText("private-key.pem"));
using var signed = signer.Sign(invoice);

// The strict check throws IssuanceValidationException on failure. Warnings allow issuance.
using var validated = signed.ValidateForIssuance(position);
foreach (var warning in validated.Warnings)
    Console.WriteLine($"{warning.Code} {warning.Message}");
File.WriteAllText("signed.xml", signed.Xml);
Console.WriteLine($"{signed.InvoiceHash} {signed.QrCode}");
```

## Submit to ZATCA

This reports a simplified invoice. For a standard invoice, call `ClearStandardInvoice`, and give the
buyer the XML that ZATCA returns.

```csharp
using Fatoora;

const ZatcaEnvironment environment = ZatcaEnvironment.NonProduction; // the sandbox; or Simulation, Production
string token = Environment.GetEnvironmentVariable("ZATCA_TOKEN")!;
string secret = Environment.GetEnvironmentVariable("ZATCA_SECRET")!;

using var config = Config.Create(environment);
using var client = ZatcaClient.Create(config);
using var credentials = ProductionCsid.Create(environment, null, token, secret);
using var invoice = SignedInvoice.FromXml(File.ReadAllText("signed.xml"));
using var response = client.ReportSimplifiedInvoice(invoice, credentials, "en");
response.EnsureAccepted(); // HTTP success alone is not acceptance.
```

These calls block the thread. For `async` code, or to cancel a request, call the matching method that
starts with `Prepare`, send the request with your own `HttpClient`, and pass the status, headers and
bytes of every response to `DecodeResponse`. The [reference](https://docs.fatoority.com/csharp/reference/package/#prepared-requests)
has the code.

## Onboard a device

Create the private key and the certificate request (CSR) once per device. Start from the sample
[`csr.properties`](https://github.com/mqqz/fatoority/blob/main/docs/assets/examples/csr.properties):

```csharp
using Fatoora;

using var properties = CsrProperties.FromStr(File.ReadAllText("csr.properties"));
using var key = SigningKey.Generate();
using var csr = properties.Build(key, ZatcaEnvironment.NonProduction);
File.WriteAllText("csr.pem", csr.ToPem());
File.WriteAllText("key.pem", key.ToPem()); // Keep this file secret.
```

Then send ZATCA the CSR and an OTP, the one-time password that you get in the Fatoora portal, with
`RequestComplianceCsid`. Send your sample invoices with `CheckInvoiceCompliance`, and get the
final credentials with `RequestProductionCsid`. [API requests](https://docs.fatoority.com/csharp/guides/api/) has the code.

## Guides

| Goal | Guide |
| --- | --- |
| Use it in a web application | [ASP.NET Core](https://docs.fatoority.com/csharp/guides/aspnet-core/) |
| Follow one invoice from start to sandbox | [Sandbox walkthrough](https://docs.fatoority.com/csharp/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts and mixed VAT | [Invoice creation](https://docs.fatoority.com/csharp/guides/invoice-creation/), [recipes](https://docs.fatoority.com/csharp/guides/invoice-recipes/) |
| Sign with a PEM key, or with an HSM or cloud KMS | [Signing](https://docs.fatoority.com/csharp/guides/invoice-signing/), [external signing](https://docs.fatoority.com/csharp/guides/external-signing/) |
| Check invoices before you send them | [Validation](https://docs.fatoority.com/csharp/guides/validation/), [what it proves](https://docs.fatoority.com/csharp/concepts/validation/) |
| Create a CSR, get credentials, report and clear | [CSR](https://docs.fatoority.com/csharp/guides/csr/), [API requests](https://docs.fatoority.com/csharp/guides/api/) |
| Move to production and renew credentials | [Go live](https://docs.fatoority.com/csharp/guides/go-live/) |
| Fix common errors | [Troubleshooting](https://docs.fatoority.com/csharp/guides/troubleshooting/) |
| Look something up | [C# reference](https://docs.fatoority.com/csharp/reference/package/) |

## Good to know

| Topic | What to know |
| --- | --- |
| Amounts | `decimal` in both directions. Trailing zeros are dropped, so `1.50m` reads back as `1.5m`. |
| Names | `ZatcaEnvironment` has this name so that it does not clash with `System.Environment`. |
| Members | Simple values are properties, such as `invoice.Xml`. Anything that returns another object is a method, such as `invoice.Totals()`. |
| Objects | They hold memory outside .NET, so dispose them all with `using`, also the ones that a method returns. The items of a list are plain records and need nothing. Building uses up the builder, and signing uses up the invoice, even when they fail. |
| Threads | Several threads can sign with one `InvoiceSigner`. Give each thread its own builder and invoice. |
| Errors | Each kind has a subclass of `FatooraException`, such as `InvalidInputException` or `NetworkException`, with `Code`, `Kind` and `DetailsJson`. |
| Timeout | A request can take 60 seconds. Pass `new ZatcaClientOptions { Timeout = TimeSpan.FromSeconds(30) }` for another limit. |
| No clear result | A timeout or server error can leave submission status unknown. The client does not retry automatically. Retry the same operation with the exact signed XML, without rebuilding or signing again. |
| Local checks | The ZATCA validation profile skips signature and QR stages for standard invoices. Local checks cannot establish certificate trust or predict acceptance. |

In the project's [benchmarks](https://docs.fatoority.com/benchmarks/) of version 0.9, a warm validation took about 1.2 ms
and was over 200 times faster than ZATCA's .NET SDK. Signing was 12 to 15 times faster. The numbers
are for two invoices on one Linux computer.

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): UBL schema and ZATCA business rule checks
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Upgrading

Version 0.9 has breaking changes. Read [Upgrade from 0.8 to 0.9](https://docs.fatoority.com/csharp/upgrading/0.9/) first. Older guides: [0.8](https://docs.fatoority.com/csharp/upgrading/0.8/), [0.7](https://docs.fatoority.com/csharp/upgrading/0.7/), [0.6](https://docs.fatoority.com/csharp/upgrading/0.6/).

## License

The original code is available under `MIT OR Apache-2.0`. The native library also contains validation rules and
messages from ZATCA's SDK, which keep their own terms, including LGPL v3. Their full text is in the package under `licenses/zatca`.
Read [THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md) before you distribute
it: the terms on source code and relinking can apply to you. No ZATCA SDK JAR is included.

To build from source, see
[DEVELOPMENT.md](https://github.com/mqqz/fatoority/blob/main/bindings/dotnet/DEVELOPMENT.md).
