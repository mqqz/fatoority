---
title: ZATCA's Official SDK or fatoority? A Comparison
description: "How ZATCA's e-invoicing SDK and fatoority differ: languages, Java, size, speed, what each can do, what only ZATCA can do, and when to use each."
---

# fatoority or ZATCA's official SDK?

Use fatoority to build ZATCA Phase 2 e-invoicing into an application. It creates the invoice from
your data, signs it, checks it and sends it, in eight languages, and needs no Java. Use ZATCA's own
SDK when you already have the invoice XML and want the result of ZATCA's own tool, or when you need
.NET Framework or a system that fatoority does not support. You can also use both: fatoority in the
application, and ZATCA's SDK for a second check in your tests.

fatoority is an independent project. It is not affiliated with ZATCA or endorsed by it.

## Side by side

This compares the code that becomes fatoority 0.9 with ZATCA's SDK `238-R3.4.8`, which has a Java and a
.NET edition.

| | fatoority | ZATCA's SDK |
| --- | --- | --- |
| Languages | Python, JavaScript and TypeScript, C#, Java, Kotlin, Dart and Flutter, Rust, C and C++. There is also a command line. | A command line in Java, and a .NET library with a command line. The guide for Java applications starts the command line as a separate program. |
| Is Java needed? | No, unless your application uses Java or Kotlin. Then Java 8 or later is enough. | The Java edition needs Java 11 or later, but older than 15. The .NET edition includes a Java runtime for .NET (IKVM). |
| .NET versions | .NET 8 or later | .NET 8 and .NET Framework 4.8 |
| Systems | Ready-made packages for Linux on x86-64, Windows on x86-64 and macOS on Apple silicon, for Android and iOS, and for Node.js and browsers. The Dart package also has macOS on Intel. Alpine Linux is not supported. | The Java edition needs a suitable Java, and `jq` on Linux. The .NET edition also has files for ARM, for Macs with Intel and for Alpine Linux. |
| Create an invoice from your data, with VAT and totals | Yes, but not from the command line | No, it works on XML that you already have |
| Check the schema and the business rules | Yes, the same 257 rules | Yes, it is where the rules come from |
| Sign, compute the hash, make the QR code | Yes | Yes |
| Create a CSR and private key | Yes | Yes |
| Sign with a key in an HSM or cloud KMS | [Yes](/guides/external-signing/) | Its guides only describe a private key that you pass as a file or as text |
| Get credentials, report and clear invoices | Yes. The command line only prepares the request. | It writes the request as JSON, and you send it yourself |
| Size in a .NET 8 app for Linux x64 | 16 MB in 2 files (version 0.8.0) | 105 MB in 90 files |
| Time to validate one invoice in .NET | 1.3 to 1.4 ms | 266 to 279 ms |
| Time to validate one invoice in Java | 1.3 to 1.4 ms | 103 to 113 ms |
| License | MIT or Apache 2.0. ZATCA's rules and the UBL schemas inside it [keep their own terms](/python/reference/xml-and-schemas/#licenses). | It comes with the text of the GNU LGPL 3.0 |
| Support | [GitHub issues](https://github.com/mqqz/fatoority/issues), from the maintainer of the project | ZATCA, which also has a [developer community](https://zatca1.discourse.group/) |

The times are for repeated calls in a program that is already running. A program that starts, checks
one invoice and stops takes 185 ms with fatoority in .NET and 1,298 ms with ZATCA's SDK. Version 0.8.0
of fatoority is slower than the table: it needs about 6 ms for each invoice. See
[the benchmarks](benchmarks.md) for hashing, signing and the exact setup.

## What only ZATCA can do

- **Accept an invoice.** Both tools check on your computer. Only ZATCA's servers know if your
  certificate is trusted, if the seller is registered, and if the invoice is a duplicate. See
  [what local validation proves](/python/concepts/validation/).
- **Change the rules.** fatoority contains the rules of SDK `238-R3.4.8`. When ZATCA publishes new ones,
  fatoority needs a new version to follow. Until you have it, trust ZATCA's newer SDK.

## When to use ZATCA's SDK

- You need the result of ZATCA's own tool, for example in a disagreement about an invoice.
- Another system creates your XML, and you want to check a few files by hand.
- Your application runs on .NET Framework 4.8, or on a system for which fatoority has no package.
- ZATCA has published newer rules than the ones in fatoority.

## When to use fatoority

- You have orders or sales in a database, and need correct invoices from them.
- Your application is in a language that ZATCA's SDK has no library for.
- You want to report and clear invoices without writing the API client yourself.
- You check many invoices, or the size of your application matters, as on a phone.
- Your private key has to stay in an HSM or cloud KMS.

## How they were compared

**Results.** We ran ZATCA's SDK on a set of invoices and recorded its hashes, signatures, QR codes, CSRs
and validation results. The tests of fatoority compare its own results with these records. That is
evidence for the recorded invoices, and no promise for every possible one. There are a few known
differences: for example, fatoority checks the date in the QR code more strictly. See
[the comparison of results](development/sdk-parity.md) for the full list.

**Speed.** Both checked the same two signed invoices, one standard and one simplified, on one Linux
computer in December 2026. Both accepted them. Large invoices, many invoices at the same time, memory
and other systems were not measured. The [benchmarks](benchmarks.md) link to the raw results and to the
programs, so you can repeat them.

**Features.** What ZATCA's SDK can do comes from the guides inside its two downloads. If we missed
something, please [tell us](https://github.com/mqqz/fatoority/issues).

## Questions

**Is fatoority an official ZATCA SDK?** No. It is an independent open-source project, and ZATCA has not
endorsed it. ZATCA publishes its own SDK.

**Do I need ZATCA's SDK to use fatoority?** No. The rules and schemas are part of the package.

**Does ZATCA's SDK send invoices to ZATCA?** Its guides describe no command for that. It writes the
request as a JSON file, and your own code sends it.

**If both tools accept my invoice, will ZATCA accept it?** Usually, but only ZATCA decides. Test your
integration in ZATCA's sandbox and simulation environments first.

## Next

- [Choose your language](index.md#choose-your-language) and create your first invoice
- [Download ZATCA's SDK](https://sandbox.zatca.gov.sa/downloadSDK)
