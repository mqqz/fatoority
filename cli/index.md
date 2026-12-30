# ZATCA E-Invoicing Command Line

Source: https://docs.fatoority.com/cli/

`fatoora` checks, signs and inspects Saudi e-invoices from your terminal. It reads and writes
files, and needs no ZATCA account and no internet connection.

It works on XML you already have. To create invoices from your own data, use the library for
[your language](https://docs.fatoority.com/).

## Set up a project

**Linux**

```sh
curl -LO https://github.com/mqqz/fatoority/releases/download/v0.9.0/fatoora-cli-x86_64-unknown-linux-gnu.tar.gz
mkdir fatoora-cli && tar -xzf fatoora-cli-x86_64-unknown-linux-gnu.tar.gz -C fatoora-cli
export PATH="$PWD/fatoora-cli:$PATH"
```

**macOS (Apple Silicon)**

```sh
curl -LO https://github.com/mqqz/fatoority/releases/download/v0.9.0/fatoora-cli-aarch64-apple-darwin.tar.gz
mkdir fatoora-cli && tar -xzf fatoora-cli-aarch64-apple-darwin.tar.gz -C fatoora-cli
export PATH="$PWD/fatoora-cli:$PATH"
```

**Windows**

Download [the Windows archive](https://github.com/mqqz/fatoority/releases/download/v0.9.0/fatoora-cli-x86_64-pc-windows-msvc.zip),
extract it, and add its folder to your `PATH`. If Windows says that `VCRUNTIME140.dll` is
missing, install the [Visual C++ runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) for x64.

**Cargo**

```sh
cargo install fatoora-cli
```

Check that it works:

```sh
fatoora --version
```

Download three practice files. The certificate and key are public, so use them only for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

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

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. The command line never sends anything. To send an invoice, it
prepares the request and you send it with `curl`. See [the ZATCA API](https://docs.fatoority.com/cli/guides/api/).

**Can I use it in scripts and CI?** Yes. `fatoora validate --profile zatca` has
[different exit codes](https://docs.fatoority.com/cli/reference/exit-codes/) for valid, not valid and incomplete.

**Which systems does it run on?** Linux on x86-64 with glibc 2.28 or later, as in Ubuntu 20.04,
Debian 10 and RHEL 8, macOS on Apple silicon, and Windows on x86-64. On an older Linux, install
it with `cargo install fatoora-cli`.

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](https://docs.fatoority.com/cli/reference/xml-and-schemas/#licenses).

## Next

- [How e-invoicing works](https://docs.fatoority.com/cli/concepts/e-invoicing/)  
  Devices, credentials and the invoice chain, in five minutes.
- [Validate an invoice](https://docs.fatoority.com/cli/guides/validation/)  
  Run all of ZATCA's business rules on a file.
- [Create a CSR and private key](https://docs.fatoority.com/cli/guides/csr/)  
  The first step to register a device with ZATCA.
- [Send an invoice to ZATCA](https://docs.fatoority.com/cli/guides/api/)  
  Prepare the request, and send it with `curl`.
- [Sign with an HSM or KMS](https://docs.fatoority.com/cli/guides/external-signing/)  
  Keep the private key in your key service.
- [All commands](https://docs.fatoority.com/cli/reference/commands/)  
  Every option, with examples.
