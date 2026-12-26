---
title: "Send an Invoice to the ZATCA Sandbox{{ in_language }}"
description: A complete {{ language }} program that creates, signs, validates and reports a Saudi e-invoice to ZATCA's Integration Sandbox.
languages: [python, javascript, csharp, kotlin, java, dart, rust, c]
---

{% set folder = {"javascript": "typescript"}.get(slug, slug) %}
# Send your first sandbox invoice

You run one program that creates an invoice for SAR 115, signs it, checks it and
sends it to ZATCA's test system. First you run it offline, then for real.

## 1. Download the project

[Download the {{ "TypeScript" if slug == "javascript" else language }} project](/assets/examples/journey/{{ folder }}.zip){ .md-button }

Extract it into an empty folder, open a terminal there, and prepare it:

=== "Python"

    ```sh
    python -m venv .venv
    source .venv/bin/activate        # Windows: .venv\Scripts\activate
    pip install -r requirements.txt
    ```

=== "JavaScript"

    ```sh
    npm install
    npm run build
    ```

=== "C#"

    ```sh
    dotnet restore
    ```

=== "Kotlin"

    ```sh
    gradle build
    ```

=== "Java"

    ```sh
    mvn -q compile
    ```

=== "Dart"

    ```sh
    dart pub get
    ```

=== "Rust"

    ```sh
    cargo build
    ```

=== "C"

    This project is for Linux and macOS. Extract the `fatoora-ffi-*` archive from
    [GitHub Releases](https://github.com/mqqz/fatoority/releases/tag/v{{ version }}) into a
    folder named `fatoora` inside the project, then:

    ```sh
    make
    ```

??? example "Read the program"

    === "Python"

        ```python
        --8<-- "docs/assets/examples/journey/python/main.py"
        ```

    === "JavaScript"

        ```ts
        --8<-- "docs/assets/examples/journey/typescript/main.ts"
        ```

    === "C#"

        ```csharp
        --8<-- "docs/assets/examples/journey/csharp/Program.cs"
        ```

    === "Kotlin"

        ```kotlin
        --8<-- "docs/assets/examples/journey/kotlin/src/main/kotlin/Main.kt"
        ```

    === "Java"

        ```java
        --8<-- "docs/assets/examples/journey/java/src/main/java/Main.java"
        ```

    === "Dart"

        ```dart
        --8<-- "docs/assets/examples/journey/dart/bin/main.dart"
        ```

    === "Rust"

        ```rust
        --8<-- "docs/assets/examples/journey/rust/src/main.rs"
        ```

    === "C"

        ```c
        --8<-- "docs/assets/examples/journey/c/main.c"
        ```

## 2. Run it offline

Use the public practice certificate first. Nothing is sent.

{{ files("certificate.pem", "private-key.pem") }}

=== "Linux, macOS"

    ```sh
    export ZATCA_CERT_PATH=certificate.pem
    export ZATCA_KEY_PATH=private-key.pem
    {{ journey }}
    ```

{% if slug != "c" %}
=== "PowerShell"

    ```powershell
    $env:ZATCA_CERT_PATH = "certificate.pem"
    $env:ZATCA_KEY_PATH = "private-key.pem"
    {{ journey }}
    ```
{% endif %}


You should see:

```text
Artifacts: runs/<uuid>
Created: SAR 100 net + SAR 15 VAT = SAR 115 payable
Local validation passed; inspect validation.json for warnings
Local run complete. No reporting request sent. Use --submit with sandbox credentials.
```

The invoice is in `runs/<uuid>/signed.xml`.

## 3. Get sandbox credentials

Follow [get credentials](api.md#get-credentials) with the sandbox. You end up with:

| You need | Where it comes from |
| --- | --- |
| `private-key.pem` | The key you created with your CSR |
| `certificate.pem` | The certificate in the final answer from ZATCA |
| Token | `binarySecurityToken` in the final answer |
| Secret | `secret` in the final answer |

ZATCA's [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
(PDF) shows the portal's screens.

The token is the certificate, encoded twice. To get `certificate.pem` from it:

```sh
{ echo '-----BEGIN CERTIFICATE-----'; echo "$ZATCA_TOKEN" | base64 -d | fold -w 64; echo; echo '-----END CERTIFICATE-----'; } > certificate.pem
```

Then change the seller to the one in your CSR,
{{ "at the top of `main.c`, and run `make` again" if slug == "c" else "in `input.json`" }}.

## 4. Send it to ZATCA

Replace the two practice files with yours, and set the token and secret:

=== "Linux, macOS"

    ```sh
    export ZATCA_TOKEN='...'
    export ZATCA_SECRET='...'
    {{ journey_submit }}
    ```

{% if slug != "c" %}
=== "PowerShell"

    ```powershell
    $env:ZATCA_TOKEN = '...'
    $env:ZATCA_SECRET = '...'
    {{ journey_submit }}
    ```
{% endif %}


When ZATCA accepts the invoice, the last line is:

```text
Sandbox reporting accepted. Keep any warnings in response.json.
```

ZATCA's full answer is in `response.json`, next to the invoice. For anything else,
see [what each result means](api.md#read-the-result) and
[common errors](troubleshooting.md).

## Send another one

=== "C"

    Before the next run, change these at the top of `main.c`:

    - `INVOICE_ID`: a new number
    - `INVOICE_COUNTER`: one higher
    - `PREVIOUS_HASH`: the hash of the last invoice, from
      `fatoora_signed_invoice_invoice_hash`

=== "Other languages"

    Before the next run, change `input.json`:

    - `invoice_id`: a new number
    - `invoice_counter`: one higher
    - `previous_invoice_hash`: `invoice_hash` from the last run's `state.json`

In a real application your database does this for you.

## Next

- [Clear a standard (B2B) invoice](api.md#clear-a-standard-invoice)
- [Go live](go-live.md)
