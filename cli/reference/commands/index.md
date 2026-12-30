# Commands

Source: https://docs.fatoority.com/cli/reference/commands/

Run `fatoora <command> --help` for the same list in your terminal. Commands that
write a file replace it if it already exists.

## validate

Checks an invoice.

```sh
fatoora validate --invoice invoice.xml
```

| Option | Meaning |
| --- | --- |
| `--invoice <file>` | The invoice to check. Required. |
| `--profile xsd` | Check the structure only. This is the default. |
| `--profile zatca` | Also run ZATCA's business rules and check the signature, QR code and hash chain. |
| `--previous-invoice-hash <hash>` | The hash of the invoice before this one. Without it the ZATCA check is incomplete. |
| `--format text`, `--format json` | The output format. The default is `text`. |
| `--evaluated-at <time>` | Check as if it were this time, such as `2026-01-31T12:00:00+03:00`. The default is now. |

See [validate an invoice](https://docs.fatoority.com/cli/guides/validation/) and [the exit codes](https://docs.fatoority.com/cli/reference/exit-codes/).

## sign

Signs an invoice, and adds its hash and QR code.

```sh
fatoora sign --invoice invoice.xml --cert certificate.pem --key private-key.pem --signed-invoice signed.xml
```

| Option | Meaning |
| --- | --- |
| `--invoice <file>` | The unsigned invoice. Required. |
| `--cert <file>` | The certificate. Required. |
| `--key <file>` | The private key. |
| `--cert-format`, `--key-format` | `pem` (default) or `der`. |
| `--signature <file>` | A signature from your HSM or KMS, instead of `--key`. |
| `--signature-format` | `der` or `raw`. Required with `--signature`. |
| `--signed-invoice <file>` | Where to save the result. Without it, the XML is printed. |

## csr

Creates a CSR, and a private key unless you bring your own.

```sh
fatoora csr --csr-config csr.properties --generated-csr csr.pem --private-key key.pem --pem
```

| Option | Meaning |
| --- | --- |
| `--csr-config <file>` | The [properties file](https://docs.fatoority.com/cli/guides/csr/#describe-your-own-device). Required. |
| `--generated-csr <file>` | Where to save the CSR. Without it, the CSR is printed. |
| `--private-key <file>` | Where to save the new private key. Without it, the key is printed. Only you can read the file, except on Windows, where it has the permissions of its folder. |
| `--pem` | Write PEM text. Without it, the output is base64 DER. |
| `--env` | `non-production` (default), `simulation` or `production`. |
| `--public-key <file>` | The public key in your HSM or KMS, instead of a new key. |
| `--public-key-format` | `pem` (default) or `der`. |
| `--signature <file>`, `--signature-format` | The signature from your HSM or KMS, as in `sign`. |

## prehash

Prints the 32 bytes your HSM or KMS must sign. See [sign with an HSM or KMS](https://docs.fatoority.com/cli/guides/external-signing/).

```sh
fatoora prehash --invoice invoice.xml --cert certificate.pem --format raw > invoice.prehash
```

| Option | Meaning |
| --- | --- |
| `--invoice <file>` with `--cert <file>` | For an invoice. |
| `--csr-config <file>` with `--public-key <file>` | For a CSR. Use the same `--env` as in `csr`. |
| `--format` | `base64` (default), `hex` or `raw`. |

## cert-info

Shows who a certificate belongs to, when it expires, its VAT number and the invoice types it allows.

```sh
fatoora cert-info --cert certificate.pem
```

It does not check whether ZATCA trusts the certificate. The certificate can also come from ZATCA's response to a
[request for credentials](https://docs.fatoority.com/cli/guides/api/#get-credentials). This saves it for `sign`:

```sh
fatoora cert-info --credentials credentials.json --format pem > certificate.pem
```

| Option | Meaning |
| --- | --- |
| `--cert <file>` | The certificate. |
| `--credentials <file>` | In place of `--cert`: ZATCA's JSON response, with the certificate in its `binarySecurityToken`. The response to a renewal works too, but with two tokens it is an error. |
| `--cert-format` | `pem` (default) or `der`, for `--cert`. |
| `--format` | `text` (default), `json`, or `pem` for the certificate itself. |

If the response to a renewal has `"dispositionMessage": "NOT_COMPLIANT"`, its certificate belongs to temporary
compliance credentials, and the command warns you. Only sign your sample invoices with it. To sign real ones, get the
production credentials first.

The command never prints the token or the secret, not in an error either. So its errors leave out paths and wrong
values. Protect `credentials.json` like a password. The certificate is not secret.

## qr-read

Prints the QR code text from a signed invoice.

```sh
fatoora qr-read --invoice signed.xml
```

## qr

Prints the QR code text for an invoice. For an unsigned invoice it creates a basic
code without the signature fields. For a signed one it prints the existing code.

```sh
fatoora qr --invoice invoice.xml
```

Add `--fail-on-signed` to refuse signed invoices.

## generate-hash

Prints the hash of an invoice, signed or not. The next invoice needs it as its previous hash.

It is not a checksum of the file, so `sha256sum` gives a different value. Signing an invoice does not
[change its hash](https://docs.fatoority.com/cli/reference/invoice-hash/#the-invoice-hash). The command does not check the signature or
the hash inside the invoice; `validate --profile zatca` does.

```sh
fatoora generate-hash --invoice signed.xml
```

## invoice-request

Writes the JSON body that ZATCA's API expects: the invoice hash, the UUID and the exact signed XML in
Base64. It is the same for reporting, clearance and the compliance check. The JSON has no credentials, but it does have
the whole invoice. Nothing is sent. See [report and clear invoices](https://docs.fatoority.com/cli/guides/api/).

```sh
fatoora invoice-request --invoice signed.xml --api-request request.json
```

Without `--api-request`, the JSON is printed.
