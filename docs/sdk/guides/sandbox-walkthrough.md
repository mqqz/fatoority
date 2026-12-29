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

If a check fails, for example because the VAT number is not the one in the certificate, the program
stops and prints the code of each error. `runs/<uuid>/validation.json` has
{{ "the details of the error, with every finding and the report" if slug == "c" else "the same report as for an invoice that passed, now with the `outcome` `rejected`" }}.

## 3. Get sandbox credentials

Follow [get credentials](api.md#get-credentials) with the sandbox. You end up with:

| You need | Where it comes from |
| --- | --- |
| Token | `binarySecurityToken` in the final response |
| Secret | `secret` in the final response |

ZATCA's [Developer Portal manual](https://www.zatca.gov.sa/en/E-Invoicing/SystemsDevelopers/ComplianceEnablementToolbox/Documents/Developer%20Portal%20User%20Manual.pdf)
(PDF) shows the portal's screens.

Keep the practice certificate and key. The sandbox does not issue a final certificate for your own
key: everyone gets this sample, so only its key can sign. In simulation and production you
[sign with the certificate in your credentials](api.md#use-the-certificate).

## 4. Send it to ZATCA

Set the token and secret:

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

ZATCA's full response is in `response.json`, next to the invoice. For anything else,
see [what each result means](api.md#read-the-result) and
[common errors](troubleshooting.md).

## Send another one

=== "C"

    Before the next run, change these at the top of `main.c`:

    - `INVOICE_ID`: a new number
    - `LAST_COUNTER`: the counter of the last invoice, `1` for the second run
    - `LAST_HASH`: its hash, from `fatoora_signed_invoice_invoice_hash`

=== "Other languages"

    Before the next run, change `input.json`:

    - `invoice_id`: a new number
    - `last_invoice`: the counter and hash of the last invoice, from `state.json` of the last run:

        ```json
        "last_invoice": { "counter": "1", "hash": "..." }
        ```

In a real application your database does this for you.

## What the sandbox cannot show { #sandbox-limits }

The sandbox checks the form of your requests but keeps no state about your devices or invoices, so
some of your code never runs there. Test these parts in [simulation](go-live.md) before production.

| | The sandbox | Expected in simulation and production | So you cannot test here |
| --- | --- | --- | --- |
| The same invoice twice | Accepts it again, as if it were new | Return HTTP 208 for a clearance and HTTP 409 for a report of a simplified invoice, for 24 hours | What your code does with a [duplicate](../reference/api-client.md#resubmission), and sending an invoice again after a lost response |
| The cleared invoice | Has the public sample certificate, and a signature that is not from its key | Has ZATCA's signature | [Checking the signature](../reference/api-client.md#cleared-invoice) of a cleared invoice. It always fails here. Matching it with your invoice works. |
| The production certificate | The same sample for everyone, whatever key your CSR has | A certificate for the key of your CSR | Signing with your own key and the certificate from your credentials |
| A renewal | Returns the final credentials at once | Returns HTTP 428 with compliance credentials. You run the compliance checks and then ask for the final ones. | The [steps of a renewal](../reference/api-client.md#renewal) |
| An old invoice | A simplified invoice with an issue time 30 hours ago got no warning | Warn with `BR-KSA-98` after 24 hours | That your invoices arrive in time |

The first column is what we saw in sandbox calls with synthetic data in December 2026. ZATCA can change
the sandbox, and does not document these points. The second column is from ZATCA's documents and
announcements, not from calls of our own. The announcement about duplicates only names production. The pages on
[cleared invoices](/development/cleared-invoice-evidence/), [renewals](/development/renewal-evidence/)
and [credentials](/development/binary-security-token-evidence/) have the sources.

## Next

- [Clear a standard (B2B) invoice](api.md#clear-a-standard-invoice)
- [Go live](go-live.md)
