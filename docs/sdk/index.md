---
title: "{{ lang.title }}"
description: "{{ lang.description }}"
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

# {{ lang.title }}

Create, sign and validate a Saudi e-invoice (ZATCA Phase 2, Fatoora) in a few
minutes. This runs on your computer. You need no ZATCA account and no internet
connection after the install.

## Set up a project

=== "Python"

    You need Python 3.10 to 3.14. Python 3.14 needs fatoority 0.9.

    ```sh
    python -m venv .venv
    source .venv/bin/activate        # Windows: .venv\Scripts\activate
    pip install fatoority
    ```

    The package is `fatoority`; you import it as `fatoora`.

=== "JavaScript"

    You need Node.js 22.18 or later. On an older Node.js 22, run the first example
    with `npx tsx quickstart.ts`.

    ```sh
    mkdir zatca-demo && cd zatca-demo
    npm init -y
    npm pkg set type=module
    npm install fatoority
    ```

=== "C#"

    You need the .NET 8 SDK or later.

    ```sh
    dotnet new console -n ZatcaDemo
    cd ZatcaDemo
    dotnet add package Fatoority
    ```

    The package is `Fatoority`; the namespace is `Fatoora`.

=== "Kotlin"

    You need JDK 17 or later and Gradle 8. For an Android app, follow
    [the Android guide](guides/android.md) instead.

    ```sh
    mkdir -p zatca-demo/src/main/kotlin && cd zatca-demo
    curl -O https://docs.fatoority.com/assets/examples/kotlin/build.gradle.kts
    curl -O https://docs.fatoority.com/assets/examples/kotlin/settings.gradle.kts
    ```

    To add it to a project you already have:

    ```kotlin
    implementation("com.fatoority:fatoority:{{ version }}")
    ```

    You import it as `com.fatoora`.

=== "Java"

    You need JDK 17 or later and Maven. For an Android app, follow
    [the Android guide](guides/android.md) instead.

    ```sh
    mkdir -p zatca-demo/src/main/java && cd zatca-demo
    curl -O https://docs.fatoority.com/assets/examples/java/pom.xml
    ```

    To add it to a project you already have:

    ```xml
    <dependency>
      <groupId>com.fatoority</groupId>
      <artifactId>fatoority</artifactId>
      <version>{{ version }}</version>
    </dependency>
    ```

    The library itself runs on Java 8 and later. You import it as `com.fatoora`.

=== "Dart"

    You need Dart 3.10 or later. For an app, follow
    [the Flutter guide](guides/flutter.md) instead.

    ```sh
    dart create zatca_demo && cd zatca_demo
    dart pub add fatoority uuid
    ```

=== "Rust"

    ```sh
    cargo new zatca-demo && cd zatca-demo
    cargo add fatoora-core --features uuid
    cargo add uuid --features v4
    ```

=== "C"

    Download the `fatoora-ffi-*` archive for your platform from
    [GitHub Releases](https://github.com/mqqz/fatoority/releases/tag/v{{ version }}) and
    extract it. On Linux:

    ```sh
    curl -LO https://github.com/mqqz/fatoority/releases/download/v{{ version }}/fatoora-ffi-x86_64-unknown-linux-gnu.tar.gz
    mkdir zatca-demo && tar -xzf fatoora-ffi-x86_64-unknown-linux-gnu.tar.gz -C zatca-demo
    cd zatca-demo
    ```

    For C++, see [the C++ headers](reference/cpp.md).

Then download a practice certificate and key. They are public, so use them only
for testing:

{{ files("certificate.pem", "private-key.pem") }}

## Your first invoice

This sells two notebooks at SAR 50 each, plus 15% VAT.

{{ quickstart() }}

`signed.xml` is a complete Phase 2 invoice, with its signature, hash and QR code.
Your hash will be different, because every invoice has its own ID and time.

## What happened

1. You gave the seller and the items, and fatoority calculated the VAT and wrote the XML.
2. Signing added the signature, the hash and the QR code.
3. The strict check ran all of ZATCA's business rules on your computer. It also compared the
   invoice with the certificate and with its place in the chain.

Nothing was sent to ZATCA. [How e-invoicing works](concepts/e-invoicing.md) explains the
signature, the chain and the two kinds of invoice in five minutes.

## Add it to your application

=== "Python"

    There are complete examples for [FastAPI and Django](guides/fastapi-django.md). In any
    other framework the code is the same.

=== "JavaScript"

    There are complete examples for [NestJS and Express](guides/nestjs.md). In Fastify or any
    other server the code is the same.

=== "C#"

    There is a complete example for [ASP.NET Core](guides/aspnet-core.md). In a worker service
    or a desktop app the code is the same.

=== "Kotlin, Java"

    There are complete examples for [Spring Boot](guides/spring-boot.md) and
    [Android](guides/android.md). Android has its own package.

=== "Dart"

    There is a complete checkout screen for [Flutter](guides/flutter.md).

=== "Rust"

    There is a complete example for [Axum](guides/axum.md), which also fits Actix Web and Rocket.

=== "C"

    There is a complete [CMake project](guides/cmake.md) for C and C++ applications.

Wherever it runs, four things matter:

- Load the certificate and key once, when the application starts, and reuse the signer.
- Keep the counter and the last hash in your database, because every invoice contains the hash
  of the one before it. Lock the device while you issue an invoice, and save everything in one
  transaction.
- Store the signed XML exactly as you got it. Even formatting it breaks the signature.
- ZATCA must clear a standard (B2B) invoice before you give it to the buyer. You can hand over a
  simplified (B2C) invoice right away, and report it within 24 hours.

## Common errors

{{ common_errors() }}

[Fix common errors](guides/troubleshooting.md) has the errors from building, validating and
sending. For a ZATCA code such as `BR-KSA-98`, see
[ZATCA errors explained](https://fatoority.com/errors/).

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually. The library checks the schema and all 257
business rules of ZATCA's SDK, but ZATCA has the final word. See
[what local validation proves](concepts/validation.md).

**Which invoices can it create?** Standard (B2B) and simplified (B2C) tax invoices, credit notes,
debit notes and prepayments.

=== "Python"

    **Does it run in Docker?** Yes, on a Debian or Ubuntu image for x86-64, such as
    `python:3.13-slim`. Alpine is not supported.

    **Does it work with `asyncio`?** Yes. `AsyncZatcaClient` sends the requests. See
    [the asynchronous client](reference/package.md#asynchronous-client).

=== "JavaScript"

    **Does it run in the browser?** Yes, for creating and validating invoices. Keep signing keys
    and ZATCA credentials on your server. See [browsers](reference/package.md#browsers).

    **Does it run on Deno, Bun or serverless platforms?** We have not tested them. They need
    WebAssembly, Web Crypto, `FinalizationRegistry` and top-level await. Node.js 22 and modern
    browsers are tested.

    **Why are amounts strings?** A JavaScript `number` cannot hold most decimal amounts exactly.
    See [amounts and rounding](reference/numbers.md).

=== "C#"

    **Does it support .NET Framework?** No. You need .NET 8 or later.

    **Does it run in Docker?** Yes, on a Debian image for x86-64, such as
    `mcr.microsoft.com/dotnet/aspnet:8.0`. Alpine is not supported.

    **How fast is it?** In [our benchmarks](/benchmarks/), validation was over 200 times as fast
    as ZATCA's own .NET SDK, and signing 11 to 15 times.

=== "Kotlin, Java"

    **Which Java versions work?** Java 8 and later on servers and desktops, and Android 8.0
    (API 26) and later.

    **Does it run in Docker?** Yes, on an x86-64 image with glibc, such as Debian or Ubuntu. Alpine
    is not supported.

    **How fast is it?** In [our benchmarks](/benchmarks/), validation was over 85 times as fast
    as ZATCA's own Java SDK, and signing 3 to 4 times.

=== "Dart"

    **Which platforms work?** Android, iOS, macOS, Windows and Linux. Flutter Web does not. See
    [the package reference](reference/package.md).

    **Do I need a server?** No. The app can create, sign and report invoices by itself.

    **Has it been tested on real devices?** So far on emulators and simulators only. Please
    [tell us]({{ repo }}/issues) how it works on yours.

=== "Rust"

    **Do I need Tokio?** Only for API requests. Building, signing and validating are not `async`.

    **Does it compile to WebAssembly?** Yes, with some limits. See
    [the package reference](reference/package.md).

=== "C"

    **Can I use it from C++?** Yes. There are [C++ headers](reference/cpp.md) that free objects
    for you.

    **Can I call it from another language?** Yes, from any language that can call a C library.

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](reference/xml-and-schemas.md#licenses).

## Next

<div class="fy-next" markdown>

- [Send your first sandbox invoice](guides/sandbox-walkthrough.md)  
  One complete program that you run offline, then against ZATCA's test system.
- [Discounts, VAT and credit notes](guides/invoice-recipes.md)  
  Short recipes, with prepayments and other VAT rates.
- [Validate an invoice](guides/validation.md)  
  Check your own invoices, or those of another system.
- [Read the QR code](guides/qr.md)  
  Get its text and draw it on a receipt.
- [Create a CSR and private key](guides/csr.md)  
  The first step to register a device with ZATCA.
- [Report and clear invoices](guides/api.md)  
  Get credentials, send invoices and read the result.
- [Sign with an HSM or KMS](guides/external-signing.md)  
  Keep the private key out of your application.
- [Go live](guides/go-live.md)  
  Move from the sandbox to production.

</div>
