# fatoora-cli: ZATCA Phase 2 e-invoicing from the command line

`fatoora` is an open-source command-line tool for Saudi Arabian e-invoicing
(Fatoora). Validate, sign, hash and QR-encode ZATCA invoices and generate
onboarding CSRs from a terminal, script or CI job, without Java or the official SDK.

- Offline XSD and business-rule validation (all 257 rules of ZATCA SDK 238-R3.4.8), with JSON reports and exit codes
- ECDSA invoice signing with a PEM or DER key, or a prehash for an HSM or cloud KMS
- Invoice hashes and QR payloads, generated or read from signed XML
- CSR and private-key generation for device onboarding
- Certificate inspection and API request payloads

A single native binary that starts in milliseconds: in the project's
[recorded benchmark](https://docs.fatoority.com/benchmarks/), hashing an invoice
took about 3 ms against about 540 ms for the official SDK's CLI.
[CLI guide](https://docs.fatoority.com/cli/) ·
[Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

> Fatoority is not affiliated with or endorsed by ZATCA (Zakat, Tax and Customs Authority).

## Installation

```sh
cargo install fatoora-cli
```

Or download the `fatoora-cli-*` archive for Linux x86-64, macOS arm64 or Windows
x86-64 from [GitHub Releases](https://github.com/mqqz/fatoority/releases), extract
it and put `fatoora` on your `PATH`. The executable is named `fatoora`.

## Quick start

The sample files are in the
[examples folder](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples);
the certificate and key there are public demonstration fixtures.

```sh
# Check an invoice against the UBL schema; prints OK
fatoora validate --invoice invoice.xml

# Sign it
fatoora sign --invoice invoice.xml --cert certificate.pem --key private-key.pem \
  --signed-invoice signed.xml

# Run the full ZATCA profile and get a JSON report
fatoora validate --invoice signed.xml --profile zatca --format json \
  --previous-invoice-hash "$(cat previous-hash.txt)"

# Read the QR payload and the invoice hash
fatoora qr-read --invoice signed.xml
fatoora generate-hash --invoice signed.xml
```

## Commands

| Command | Purpose |
| --- | --- |
| `fatoora validate` | Validate invoice XML against the schema (default) or `--profile zatca` |
| `fatoora sign` | Sign invoice XML with a certificate and key, or with an external `--signature` |
| `fatoora prehash` | Print the 32 bytes an HSM or KMS must sign, for an invoice or a CSR |
| `fatoora csr` | Generate a CSR and private key from `csr.properties` |
| `fatoora cert-info` | Show a certificate's subject, issuer, validity and ZATCA fields, or save the certificate in ZATCA's credentials answer |
| `fatoora qr` / `qr-read` | Generate a QR payload, or read it from signed XML |
| `fatoora generate-hash` | Compute the invoice hash |
| `fatoora invoice-request` | Write the JSON payload for a reporting or clearance request |

Run `fatoora <command> --help` for options.

### Onboarding

```sh
fatoora csr --csr-config csr.properties --generated-csr csr.pem --private-key key.pem --pem
```

The template defaults to the non-production sandbox; pass `--env simulation` or
`--env production` for the others.

`sign` needs the certificate in ZATCA's answer to your request for credentials:

```sh
fatoora cert-info --credentials credentials.json --format pem > certificate.pem
```

### Signing with an HSM or KMS

```sh
fatoora prehash --invoice invoice.xml --cert certificate.pem --format raw > invoice.prehash
# sign invoice.prehash with your HSM or KMS, as-is, into invoice.sig
fatoora sign --invoice invoice.xml --cert certificate.pem \
  --signature invoice.sig --signature-format der --signed-invoice signed.xml
```

### Validation exit codes

| Mode | Exit code | Meaning |
| --- | --- | --- |
| Schema check | `0` | Schema valid |
| Schema check | `1` | Validation or execution failure |
| Schema check, `--format json` | `2` | Invoice rejected |
| Schema check, `--format json` | `3` | Execution failure |
| ZATCA profile | `0` | Valid with complete coverage; warnings can remain |
| ZATCA profile | `2` | Invoice rejected |
| ZATCA profile | `3` | Execution failure; inspect any partial report |
| ZATCA profile | `4` | Incomplete coverage, such as a missing previous invoice hash |

Passing local validation does not establish certificate issuer trust or
acceptance by the ZATCA gateway. See the
[CLI guide](https://docs.fatoority.com/cli/) for every command in detail,
and [fatoora-core](https://crates.io/crates/fatoora-core) to do the same from Rust.

## License

Licensed under either the [MIT License](https://github.com/mqqz/fatoority/blob/main/LICENSE-MIT)
or the [Apache License, Version 2.0](https://github.com/mqqz/fatoority/blob/main/LICENSE-APACHE),
at your option. Bundled schemas and ZATCA-derived validation rules keep their
upstream terms; see
[THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md).
