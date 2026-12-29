---
title: "{{ lang.title }}"
description: "{{ lang.description }}"
---

# {{ lang.title }}

`fatoora` checks, signs and inspects Saudi e-invoices from your terminal. It works
on files, needs no ZATCA account, and works offline.

To create invoices from your own data, use one of [the language SDKs](/). The
command line works on XML you already have.

## Set up a project

=== "Linux"

    ```sh
    curl -LO https://github.com/mqqz/fatoority/releases/download/v{{ version }}/fatoora-cli-x86_64-unknown-linux-gnu.tar.gz
    mkdir fatoora-cli && tar -xzf fatoora-cli-x86_64-unknown-linux-gnu.tar.gz -C fatoora-cli
    export PATH="$PWD/fatoora-cli:$PATH"
    ```

=== "macOS (Apple Silicon)"

    ```sh
    curl -LO https://github.com/mqqz/fatoority/releases/download/v{{ version }}/fatoora-cli-aarch64-apple-darwin.tar.gz
    mkdir fatoora-cli && tar -xzf fatoora-cli-aarch64-apple-darwin.tar.gz -C fatoora-cli
    export PATH="$PWD/fatoora-cli:$PATH"
    ```

=== "Windows"

    Download [the Windows archive](https://github.com/mqqz/fatoority/releases/download/v{{ version }}/fatoora-cli-x86_64-pc-windows-msvc.zip),
    extract it, and add its folder to your `PATH`. If Windows says that `VCRUNTIME140.dll` is
    missing, install the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) for x64.

=== "Cargo"

    ```sh
    cargo install fatoora-cli
    ```

Check that it works:

```sh
fatoora --version
```

Download three practice files. The certificate and key are public, so use them only for testing:

{{ files("invoice.xml", "certificate.pem", "private-key.pem") }}

## Your first signed invoice

Check the invoice. It prints `OK`:

```sh
fatoora validate --invoice invoice.xml
```

Sign it:

```sh
fatoora sign --invoice invoice.xml --cert certificate.pem --key private-key.pem \
  --signed-invoice signed.xml
```

Read its QR code:

```sh
fatoora qr-read --invoice signed.xml
```

`signed.xml` now has the signature, the hash and the QR code. Nothing was sent to ZATCA.

## Next

- [Understand how e-invoicing works](concepts/e-invoicing.md), in five minutes
- [Run ZATCA's business rules](guides/validation.md)
- [Create a CSR for your device](guides/csr.md)
- [Send an invoice to ZATCA](guides/api.md)
- [All commands](reference/commands.md)

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. The command line never sends anything. To send an invoice, it
prepares the request and you send it with `curl`. See [the ZATCA API](guides/api.md).

**Can I use it in scripts and CI?** Yes. `fatoora validate --profile zatca` has
[different exit codes](reference/exit-codes.md) for valid, not valid and incomplete.

**Which systems does it run on?** Linux on x86-64, macOS on Apple silicon, and Windows.

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](reference/xml-and-schemas.md#licenses).
