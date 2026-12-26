# Fatoority: ZATCA Phase 2 SDK for C# and .NET

Open-source .NET library for Saudi Arabian e-invoicing (Fatoora). Generate, sign,
validate and submit ZATCA invoices without installing Java or the official SDK.

- Standard and simplified tax invoices, credit notes, debit notes and prepayments
- UBL 2.1 XML generation with exact `decimal` VAT and totals
- Offline XSD and business-rule validation (all 257 rules of ZATCA SDK 238-R3.4.8)
- ECDSA signing, invoice hashes and QR code generation, with the key in memory or in an HSM or KMS
- CSR generation and device onboarding (compliance and production CSIDs)
- Clearance and reporting APIs, or prepared requests for your own `HttpClient`

The native core is written in Rust and ships inside the package. In the project's
[recorded benchmarks](https://docs.fatoority.com/benchmarks/) it ran validation at
over 200× and signing at 11–15× the speed of the official .NET SDK on the tested fixtures.
[Documentation](https://docs.fatoority.com/csharp/) ·
[Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

> Fatoority is not affiliated with or endorsed by ZATCA (Zakat, Tax and Customs Authority).

## Installation

```sh
dotnet add package Fatoority
```

The namespace is `Fatoora`. Targets .NET 8 or later on `linux-x64` (glibc 2.28+),
`win-x64` and `osx-arm64`; NuGet selects the native library for your platform.
Alpine/musl is not included.

## Quick start

Build a simplified invoice, sign it and check it against ZATCA's rules, all
offline. To try it without onboarding, use the demonstration
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples).

```csharp
using System.Globalization;
using System.Text.Json;
using Fatoora;

// Hash of the previous invoice; this is the fixed value for a device's first one.
const string previousHash = "NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==";

using var builder = InvoiceBuilder.Create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
builder.SetId("INV-1001");
builder.SetUuid(Guid.NewGuid().ToString());
builder.SetIssueDatetime(DateTime.UtcNow.ToString("yyyy-MM-dd'T'HH:mm:ss'Z'", CultureInfo.InvariantCulture));
builder.SetCurrency("SAR");
builder.SetInvoiceCounter(1);
builder.SetPreviousInvoiceHash(previousHash);
builder.SetVatCategory(VatCategory.Standard);
using var address = Address.Create("SA", "Riyadh", "King Fahd Road", "1234", "12222", null, "5678", "Olaya");
builder.SetSeller("Example Store", address, "399999999900003", "7003339333", "CRN");
using (var cash = PaymentMeans.Create("10", null))
    builder.AddPaymentMeans(cash);
builder.AddLineItem("Notebook", 2m, "PCE", 50m, 15m, VatCategory.Standard);
using var invoice = builder.Build();
using (var totals = invoice.Totals())
    Console.WriteLine($"{totals.TaxAmount} {totals.PayableAmount}"); // 15 115

// Sign with the certificate and key issued during onboarding.
using var signer = InvoiceSigner.FromPem(File.ReadAllText("certificate.pem"), File.ReadAllText("private-key.pem"));
using var signed = signer.Sign(invoice);
File.WriteAllText("signed.xml", signed.Xml);
Console.WriteLine($"{signed.EmbeddedInvoiceHash} {signed.QrCode}");

// Run ZATCA's XSD and business rules locally before submitting.
using var report = Xml.ValidateZatca(signed.Xml,
    JsonSerializer.Serialize(new { previous_invoice_hash = previousHash }));
Console.WriteLine(report.ToJson());
Console.WriteLine($"valid: {report.IsValid}");
```

## Submit to ZATCA

Report a simplified invoice (or clear a standard one with `ClearStandardInvoice`)
using the credentials from onboarding:

```csharp
using Fatoora;

const ZatcaEnvironment environment = ZatcaEnvironment.NonProduction; // or Simulation, Production
using var config = Config.Create(environment);
using var client = ZatcaClient.Create(config);
using var credentials = ProductionCsid.Create(environment, null, token, secret);
using var invoice = SignedInvoice.FromXml(File.ReadAllText("signed.xml"));
using var response = client.ReportSimplifiedInvoice(invoice, credentials, ClearanceMode.Disabled, "en");
response.EnsureAccepted(); // A successful HTTP status alone is not acceptance.
```

These calls block the calling thread. For `async`, cancellation or your own
`HttpClient`, call the matching `Prepare*` method, send the request yourself, and
pass the response status and bytes to `Decode`.

## Onboard a device

Generate the signing key and the certificate signing request that ZATCA exchanges
for a compliance CSID:

```csharp
using Fatoora;

using var properties = CsrProperties.FromStr(File.ReadAllText("csr.properties"));
using var key = SigningKey.Generate();
using var csr = properties.Build(key, ZatcaEnvironment.NonProduction);
File.WriteAllText("csr.pem", csr.ToPem());
File.WriteAllText("key.pem", key.ToPem());
```

## Guides

| Task | Guide |
| --- | --- |
| Step-by-step integration with ASP.NET Core, common errors | [Integration guide](https://docs.fatoority.com/csharp/) |
| End-to-end sandbox run in C#: create, sign, validate, report | [Sandbox walkthrough](https://docs.fatoority.com/csharp/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts, mixed VAT | [Invoice creation](https://docs.fatoority.com/csharp/guides/invoice-creation/), [recipes](https://docs.fatoority.com/csharp/guides/invoice-recipes/) |
| Sign with a PEM key, or an HSM or cloud KMS | [Signing](https://docs.fatoority.com/csharp/guides/invoice-signing/), [external signing](https://docs.fatoority.com/csharp/guides/external-signing/) |
| Read validation reports | [Validation](https://docs.fatoority.com/csharp/guides/validation/) |
| CSR, CSIDs, reporting and clearance | [CSR](https://docs.fatoority.com/csharp/guides/csr/), [API requests](https://docs.fatoority.com/csharp/guides/api/) |
| Full API and runtime contracts | [C# / .NET reference](https://docs.fatoority.com/csharp/reference/package/) |

## Good to know

- **Disposal.** Native objects implement `IDisposable`. Dispose returned values as
  well as objects you construct. `Dispose()` is idempotent; later calls throw
  `ObjectDisposedException`. An operation that consumes an invoice or builder
  leaves it disposable, but further operations on it throw `InvalidInputException`.
  Releasing native memory does not guarantee erasure of secrets or managed copies.
- **Types.** Quantities, prices, rates and amounts are `decimal` in both
  directions, converted exactly. Scalar getters are properties (`address.City`,
  `totals.PayableAmount`) and optional text is `string?`, keeping `null` distinct
  from empty; getters that return native objects (`invoice.Data()`) are methods.
  Codes are enums such as `VatCategory.Standard` and
  `ZatcaEnvironment.NonProduction` (named so it does not clash with
  `System.Environment`). Response statuses are a nullable enum, with the exact
  text in the matching `*Raw` property. `Bytes.ToArray()` copies into a new
  `byte[]`. String inputs reject invalid UTF-16 and embedded NUL.
- **Errors.** Failures throw one `FatooraException` subclass per kind
  (`InvalidInputException`, `NetworkException`, ...) with `Code`, `Kind` and
  `DetailsJson`.
- **Validation.** Passing locally does not establish certificate issuer trust or
  acceptance by the ZATCA gateway.
- **Threads.** Mutating methods reject conflicting concurrent calls.

## License

Original project code is `MIT OR Apache-2.0`. The bundled native validator also
contains ZATCA-derived rule predicates and messages under the terms recorded in
[THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md),
which the NuGet license metadata references. The package includes the upstream
notice and LGPL v3/GPL v3 texts under `licenses/zatca/`. The GPL text is
incorporated by LGPL v3; it does not separately relicense all project code.

Downstream distribution must account for applicable source and relinking
requirements. Source and build instructions are in the
[Fatoority repository](https://github.com/mqqz/fatoority), with versioned source
under the corresponding release tag. No ZATCA SDK JAR is bundled.

Building from source is covered in
[DEVELOPMENT.md](https://github.com/mqqz/fatoority/blob/main/bindings/dotnet/DEVELOPMENT.md).
