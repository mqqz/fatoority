# fatoora-cli: ZATCA Phase 2 e-invoicing from the command line

`fatoora` is an open-source command line tool for Saudi e-invoicing (Fatoora). It checks, signs and
inspects ZATCA invoices in a terminal, a script or a CI job, and it needs neither Java nor ZATCA's
own SDK.

[Documentation](https://docs.fatoority.com/cli/) · [Free ZATCA tools](https://fatoority.com/tools/) ·
[ZATCA errors explained](https://fatoority.com/errors/) · [Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

- Checks an invoice against the UBL schema and all 257 business rules of ZATCA's SDK 238-R3.4.8, with JSON reports and exit codes
- Signs invoices with a PEM or DER key, or with a key in an HSM or cloud KMS
- Computes invoice hashes, and creates and reads QR codes
- Creates the CSR and private key of a device
- Shows what a certificate contains, and writes the request body for ZATCA's API

The tool works offline and sends nothing itself.

> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

## Installation

```sh
cargo install fatoora-cli
```

Or download the `fatoora-cli-*` archive from [GitHub Releases](https://github.com/mqqz/fatoority/releases),
extract it and add its folder to your `PATH`. The program is named `fatoora`.

| Archive | Platform |
| --- | --- |
| `x86_64-unknown-linux-gnu` | Linux on x86-64 with glibc 2.28 or later. The 0.8.0 archive needs 2.34. |
| `aarch64-apple-darwin` | macOS on Apple silicon |
| `x86_64-pc-windows-msvc` | Windows on x86-64, with the [Microsoft Visual C++ v14 x64 runtime](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist) |

## Quick start

Download `invoice.xml`, `certificate.pem`, `private-key.pem` and `previous-hash.txt` from the
[examples folder](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples). The certificate and
key are public, so use them only for testing.

```sh
# Check the invoice against the UBL schema. This prints OK.
fatoora validate --invoice invoice.xml

# Sign it
fatoora sign --invoice invoice.xml --cert certificate.pem --key private-key.pem \
  --signed-invoice signed.xml

# Run the ZATCA check, and get a JSON report
fatoora validate --invoice signed.xml --profile zatca --format json \
  --previous-invoice-hash "$(cat previous-hash.txt)"

# Read the QR code and compute the invoice hash
fatoora qr-read --invoice signed.xml
fatoora generate-hash --invoice signed.xml
```

## Commands

| Command | What it does |
| --- | --- |
| `fatoora validate` | Checks an invoice against the schema, or against all of ZATCA's rules with `--profile zatca` |
| `fatoora sign` | Signs an invoice with a certificate and key, or with a `--signature` from your HSM or KMS |
| `fatoora prehash` | Prints the 32 bytes that an HSM or KMS must sign, for an invoice or a CSR |
| `fatoora csr` | Creates a CSR and private key from `csr.properties` |
| `fatoora cert-info` | Shows the owner, issuer, expiry and ZATCA fields of a certificate, or saves the certificate in ZATCA's response with your credentials |
| `fatoora qr`, `fatoora qr-read` | Creates the text of a QR code, or reads it from a signed invoice |
| `fatoora generate-hash` | Computes the invoice hash |
| `fatoora invoice-request` | Writes the JSON body for a reporting or clearance request |

Run `fatoora <command> --help` for the options, or see
[all commands](https://docs.fatoority.com/cli/reference/commands/).

## Submit to ZATCA

`fatoora` prepares the request, and you send it with `curl` or another client. See
[API requests](https://docs.fatoority.com/cli/guides/api/) for the addresses and headers.

```sh
fatoora invoice-request --invoice signed.xml --api-request request.json
```

## Onboard a device

Create the private key and the certificate request (CSR) once per device. Start from the sample
[`csr.properties`](https://github.com/mqqz/fatoority/blob/main/docs/assets/examples/csr.properties). The CSR
is for the sandbox, unless you add `--env simulation` or `--env production`.

```sh
fatoora csr --csr-config csr.properties --generated-csr csr.pem --private-key key.pem --pem
```

ZATCA returns your certificate inside the credentials. This saves it for `sign`:

```sh
fatoora cert-info --credentials credentials.json --format pem > certificate.pem
```

### Sign with an HSM or KMS

```sh
fatoora prehash --invoice invoice.xml --cert certificate.pem --format raw > invoice.prehash
# Sign invoice.prehash with your HSM or KMS, without hashing it again, into invoice.sig
fatoora sign --invoice invoice.xml --cert certificate.pem \
  --signature invoice.sig --signature-format der --signed-invoice signed.xml
```

## Exit codes of `validate`

| Code | Schema check (default) | With `--profile zatca` |
| --- | --- | --- |
| `0` | Valid | Valid. There can still be warnings. |
| `1` | Not valid, or the file could not be read | |
| `2` | A mistake in the options. With `--format json`, also an invoice that is not valid. | Not valid, or a mistake in the options |
| `3` | With `--format json`, the check could not run | The check could not run. There can be a partial report. |
| `4` | | Incomplete, for example without the previous invoice hash |

Code `2` has two meanings. After a mistake in the options, such as a name that does not exist, there is
no report. So check for a report before a script calls an invoice rejected.

## Good to know

| Topic | What to know |
| --- | --- |
| Speed | In the project's [benchmarks](https://docs.fatoority.com/benchmarks/), hashing an invoice took about 1.5 ms, compared with about 545 ms for the command line of ZATCA's SDK. |
| Existing files | Commands that write a file replace it if it exists. |
| Local checks | They cannot tell if ZATCA trusts your certificate or will accept the invoice. The signature and QR checks do not apply to standard invoices, because ZATCA adds its own stamp when it clears them. |

The [documentation](https://docs.fatoority.com/cli/) has guides for
[validation](https://docs.fatoority.com/cli/guides/validation/),
[signing](https://docs.fatoority.com/cli/guides/invoice-signing/) and
[common errors](https://docs.fatoority.com/cli/guides/troubleshooting/). To do the same in a program,
use [fatoora-core](https://crates.io/crates/fatoora-core) in Rust or
[another language](https://docs.fatoority.com).

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): the UBL schema and all 257 business rules
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Upgrading

The [changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md) lists what changed in each version.
There are also guides for [0.8 to 0.9](https://docs.fatoority.com/cli/upgrading/0.9/) and
[0.7 to 0.8](https://docs.fatoority.com/cli/upgrading/0.8/).

## License

The tool is licensed under the [MIT License](https://github.com/mqqz/fatoority/blob/main/LICENSE-MIT)
or the [Apache License, Version 2.0](https://github.com/mqqz/fatoority/blob/main/LICENSE-APACHE), at your
option. The UBL schemas, and the validation rules and messages from ZATCA's SDK, keep their own terms,
including LGPL v3. Read [THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md)
before you distribute them.
