---
title: ZATCA Phase 2 C# SDK - .NET Integration
description: ZATCA Phase 2 e-invoicing for C# and .NET 8. Add one NuGet package, then build, sign, validate and report Saudi invoices from ASP.NET Core.
---

# ZATCA Phase 2 C# SDK: .NET integration

`Fatoority` is an open-source ZATCA Phase 2 (Fatoora) SDK for C# and .NET. It
builds the UBL XML, calculates VAT with `decimal`, signs the invoice, generates
the QR code, validates against ZATCA's rules and calls the reporting and clearance
APIs. It is a single NuGet package with its native library included.

This guide goes from `dotnet new` to a signed, validated invoice, then shows an
ASP.NET Core service and what changes for production.

## What you need

- .NET 8 SDK or later
- Windows x64, Linux x64 (glibc 2.28 or later) or macOS on Apple Silicon
- No ZATCA account for the first example: it runs offline with a demonstration certificate

## Install the C# SDK

```sh
dotnet new console -n ZatcaDemo
cd ZatcaDemo
dotnet add package Fatoority
```

The package is `Fatoority`; the namespace is `Fatoora`.

Download the demonstration certificate and key into the project folder. They are
public test files, not credentials for a real business:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Complete example: sign and validate a ZATCA invoice in C#

Replace `Program.cs` with this
([download](../assets/examples/sdk/csharp/Program.cs)). It builds a simplified tax
invoice for two notebooks at SAR 50 with 15% VAT, signs it and runs the local
ZATCA checks.

```csharp
--8<-- "docs/assets/examples/sdk/csharp/Program.cs"
```

Run it:

```sh
dotnet run
```

### Expected output

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

Your invoice hash differs on every run because the UUID and issue time change.
`signed.xml` is a complete Phase 2 invoice: UBL 2.1 XML with the XAdES signature,
the invoice hash and the QR code embedded.

## What the code does

| Step | Call | Result |
| --- | --- | --- |
| Build | `InvoiceBuilder.Create(...)`, `builder.Build()` | UBL XML with totals and VAT calculated from exact decimals |
| Sign | `signer.Sign(invoice)` | ECDSA signature, invoice hash and QR code added to the XML |
| Validate | `Xml.ValidateZatca(xml, optionsJson)` | UBL schema, all 257 ZATCA business rules, signature, QR and hash-chain checks |

Quantities, prices, rates and totals are `decimal` in both directions. Objects
that hold native memory implement `IDisposable`; `using` releases them. For credit
notes, discounts, mixed VAT rates and standard (B2B) invoices with a buyer, see
the [invoice recipes](../guides/invoice-recipes.md).

## Use it in ASP.NET Core

Create a web project with `dotnet new web`, add the package, and use this as
`Program.cs` ([download](../assets/examples/sdk/csharp/AspNetCore.cs)). One issuer
is registered as a singleton, so the certificate and key load once:

```csharp
--8<-- "docs/assets/examples/sdk/csharp/AspNetCore.cs"
```

In a real service, replace the in-memory counter and hash with a row per device
in your database, updated in the same transaction that stores the invoice, and
load the certificate and key from your secret store.

## Report the invoice to ZATCA

Simplified (B2C) invoices are reported within 24 hours of issue. Standard (B2B)
invoices are cleared before you hand them to the buyer. Both need the credentials
you receive during onboarding:

```csharp
--8<-- "docs/assets/examples/csharp/api.cs"
```

A 2xx response is not acceptance: call `response.EnsureAccepted()` or read
`response.Outcome`. For clearance, use `ClearStandardInvoice` and keep
`response.ClearedInvoiceXml`.

These methods block the calling thread. In an `async` controller, either run them
with `Task.Run`, or call the matching `Prepare*` method, send the request with
your own `HttpClient` and pass the status and body to `Decode`. That also gives
you cancellation, Polly retries and your proxy settings. See the
[API guide](../guides/api.md) and
[custom transport](../reference/api-client.md#http-failures-and-custom-transport).

## Go live

1. **Onboard each device.** Generate a key and CSR with `CsrProperties` and
   `SigningKey` ([CSR guide](../guides/csr.md)), get an OTP from the Fatoora portal,
   then exchange the CSR for a compliance CSID, pass the compliance checks and
   request a production CSID ([API guide](../guides/api.md#obtain-credentials)).
2. **Keep the chain.** Each device has its own invoice counter and previous
   invoice hash. Store both with the invoice, in one database transaction.
3. **Protect the key.** Load it from Azure Key Vault or another secret manager,
   or keep it in an HSM or cloud KMS with
   [external signing](../guides/external-signing.md).
4. **Switch environment.** Use `ZatcaEnvironment.Simulation` for end-to-end tests
   and `ZatcaEnvironment.Production` to go live. Credentials belong to one
   environment.

The [sandbox walkthrough](../guides/sandbox-walkthrough.md) has a complete C#
program that does all of this against ZATCA's Integration Sandbox.

## Common errors and fixes

| Error | Cause | Fix |
| --- | --- | --- |
| `The type or namespace name 'Fatoority' could not be found` | The namespace differs from the package name | `using Fatoora;` |
| `'Environment' does not contain a definition for 'NonProduction'` | `Environment` resolves to `System.Environment` | The SDK's enum is `ZatcaEnvironment` |
| `DllNotFoundException: Unable to load shared library ...` | No native library for this platform: Alpine/musl, Linux arm64, 32-bit or Windows arm64 | Deploy on `linux-x64` (glibc 2.28+), `win-x64` or `osx-arm64`; use a Debian-based image such as `mcr.microsoft.com/dotnet/aspnet:8.0` |
| `ValidationException: invoice validation failed; Seller: Missing` | A required field was not set before `Build()` | Read `error.DetailsJson` for each field and set it |
| `InvalidInputException: invoice has been consumed` | The unsigned invoice was used after `signer.Sign(invoice)`, or a builder after `Build()` | Read from the signed invoice, or read what you need before signing |
| `ObjectDisposedException` | An object was used after its `using` scope ended | Keep the object alive for as long as values read from it are needed, or copy the values out first |
| `InvalidInputException: invalid signing input: private key does not match signing certificate` | The key is not the one the certificate was issued for, often from a later CSR attempt | Use the key generated with the CSR that produced this certificate |
| `report.IsValid` is `false` and `report.HasErrors` is `false` | No `previous_invoice_hash` in the options, so the hash-chain stage could not run | Pass the previous invoice's hash |
| Finding `PIH_MISMATCH` | The hash in the invoice is not the one you passed to validation | Use the same stored hash for building and validating |
| Finding `SIGNATURE_DIGEST` | The XML changed after signing, often by loading it into `XmlDocument` and saving it again | Store and send `signed.Xml` byte for byte |
| Warning `BR-KSA-98` | The issue time is more than 24 hours old | A warning only; report simplified invoices within 24 hours |
| `UnauthorizedException` | Token, secret and environment do not belong together | Use credentials issued for the client's environment |
| `ApiException` from `EnsureAccepted()` | ZATCA answered but did not accept the invoice | Read `response.ValidationResults()` and fix the invoice before resending |

Every SDK error is a `FatooraException` subclass with a stable `Code`, a `Kind`
and `DetailsJson`. See [errors](../reference/errors.md).

## FAQ

**Do I need Java or the official ZATCA .NET SDK?** No. The NuGet package contains
a native library written in Rust with the schemas and rules embedded.

**How fast is it?** In the project's [recorded benchmarks](../benchmarks.md) it ran
validation at over 200 times and signing at 11 to 15 times the speed of the
official .NET SDK on the tested fixtures.

**Does it support .NET Framework?** No. The package targets .NET 8 and later.

**Does it work offline?** Building, signing, QR generation and validation need no
network. Only onboarding, reporting and clearance call ZATCA.

**Does passing local validation mean ZATCA will accept the invoice?** Not always.
The local checks cover the schema and all 257 business rules of ZATCA SDK
238-R3.4.8 and are [tested against the official SDK](../development/sdk-parity.md),
but the gateway also checks your certificate's issuer and has the final word.

## Next steps

- [C# package reference](../reference/bindings/csharp.md): platforms, disposal, types and errors
- [Invoice recipes](../guides/invoice-recipes.md): discounts, mixed VAT, credit notes, prepayments
- [Validation guide](../guides/validation.md): reading reports and incomplete results
- Other languages: [Python](python.md), [Node.js](nodejs.md), [Android](android.md), [Flutter](flutter.md)

fatoority is MIT or Apache-2.0 licensed and is not affiliated with ZATCA.
