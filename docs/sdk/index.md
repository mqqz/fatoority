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

    You need Python 3.10 to 3.13.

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
    cargo add fatoora-core --features chrono,uuid
    cargo add chrono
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

1. **Build.** You gave the seller and the items. fatoority calculated the VAT and wrote the XML.
2. **Sign.** It added the signature, the hash and the QR code.
3. **Validate.** It checked the result against all of ZATCA's business rules, on your computer.

Nothing was sent to ZATCA.

## Next

- [Understand how e-invoicing works](concepts/e-invoicing.md), in five minutes
- [Send your first invoice to the ZATCA sandbox](guides/sandbox-walkthrough.md)
- [Add discounts, credit notes and other VAT rates](guides/invoice-recipes.md)

=== "Python"

    - [Use it in FastAPI or Django](guides/fastapi-django.md)

=== "JavaScript"

    - [Use it in NestJS](guides/nestjs.md)

=== "C#"

    - [Use it in ASP.NET Core](guides/aspnet-core.md)

=== "Kotlin, Java"

    - [Use it in an Android app](guides/android.md)

=== "Dart"

    - [Use it in a Flutter app](guides/flutter.md)

=== "Other languages"

    - [What the package contains](reference/package.md)

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually, but ZATCA has the final word.
See [what local validation proves](concepts/validation.md).
