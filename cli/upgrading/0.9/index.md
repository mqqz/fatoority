# Upgrade from 0.8 to 0.9

Source: https://docs.fatoority.com/cli/upgrading/0.9/

Download the 0.9 archive, or run `cargo install fatoora-cli`. All commands, options and exit codes of 0.8 are still there.
No option has a new meaning, but some files and results are different.

## What you must change

| If your script… | Do this | How you notice |
| --- | --- | --- |
| Lets another user read the key that `csr --private-key` writes | [Give that user access yourself](https://docs.fatoority.com/cli/upgrading/0.9/#private-key-files) | "Permission denied" in the other program |
| Compares the output of `sign` with a saved file | [Compare the hash instead](https://docs.fatoority.com/cli/upgrading/0.9/#signing-time) | The files differ each time |
| Creates a CSR | [Check the properties file](https://docs.fatoority.com/cli/upgrading/0.9/#csr-properties) | `csr` stops with code `1` |
| Passes `--evaluated-at` | Write `2026-03-01T09:00:00+03:00` or a `Z`. `+0300` and a leap second (`23:59:60`) are errors now. | Code `3` |
| Reads `evaluated_at` in a report, or `Evaluated at:` in the text | Expect Riyadh time, `+03:00`. It was UTC, or the offset that you passed. The moment is the same. | Silent |
| Validates invoices from other software | [Expect other results in rare cases](https://docs.fatoority.com/cli/upgrading/0.9/#validation) | Another [exit code](https://docs.fatoority.com/cli/reference/exit-codes/) |
| Compares error messages | Look at the exit code or at `--format json`. Some messages changed. | Silent |

## Before you update

**Protect the keys that you have.** 0.8 wrote private keys with the default permissions, so other users of the computer
could often read them. Close them, on Linux and macOS:

```sh
chmod 600 key.pem
```

If somebody else could have read a key that you use in production, create a new key and [renew the
credentials](https://docs.fatoority.com/cli/guides/renewal/).

**Look at your renewals.** If ZATCA answered a renewal with `HTTP 428` and `NOT_COMPLIANT`, you have temporary compliance
credentials. They cannot report or clear invoices. [The renewal](https://docs.fatoority.com/cli/guides/renewal/) has the next steps.
`cert-info --credentials` now warns you about such a response.

## Details

### Private key files

`csr --private-key` now writes a file that only its owner can read and change (mode `600`). A file that exists gets the same
permissions. If they cannot be changed, for example because the file belongs to somebody else, the command stops and the
file stays as it is. If another account runs `sign`, run both as the same user, or give access after `csr`:

```sh
fatoora csr --csr-config csr.properties --generated-csr csr.pem --private-key key.pem --pem
chgrp invoicing key.pem && chmod 640 key.pem
```

On Windows, the file has the permissions of its folder, as before. A key that you print and redirect with `>` also gets
the default permissions, so use `--private-key`.

### Signing the same file twice

A signature now states when you signed. 0.8 used the issue time of the invoice, so `sign` always gave the same file. For a
test, compare the hash, which does not depend on the signature:

```sh
fatoora generate-hash --invoice signed.xml
```

XML that already states a signing time keeps it. `prehash` gives the same bytes as in 0.8, so signing with an HSM or KMS does not change.

### CSR properties

`csr` and `prehash --csr-config` now check the formats that ZATCA asks for. ZATCA refused such a CSR, and the
one-time password (OTP) was gone:

- **VAT number**: 15 digits that start and end with 3
- **Serial number**: `1-…|2-…|3-…`, with something in each part
- **Invoice type**: a `1` as the first or second digit
- **Unit name**: the 10-digit TIN of the member, if the 11th digit of the VAT number is 1 (a VAT group)

### Validation

- **Around midnight**: `--profile zatca` now reads the dates of an invoice in Riyadh time. Without `--evaluated-at`, an invoice
  in Riyadh time had a date in the future (`BR-KSA-04`) between 00:00 and 03:00. `BR-KSA-98` can change too.
- **Dates**: `qr` no longer makes a code for an invoice with a date such as `2026-3-1`. The checks refused it already.
- **Newly refused**: a currency code with a character such as `|` or `.`, a no-break space between two elements, and the time
  `24:00:00` with a very small fraction.
- **New XML errors**: `xmlns:p=""`, a reference such as `&#xD800;`, and a processing instruction named `XML` or with a colon in its
  name. `--profile zatca` gives code `3` for them. XML also has [more limits](https://docs.fatoority.com/cli/reference/invoice-validation/#limits),
  far above an ordinary invoice.
- **Newly accepted**: a certificate or signature that is wrapped in lines, and invoices with more than 315 standard-rated
  lines, which gave code `3`.
- **Many errors**: the schema check stops after 1,000, and its last error says so.
- **QR codes**: a time without an offset is Riyadh time, like the issue time. If it is three hours off, you get `QR_TIMESTAMP`.

## New in 0.9

- `cert-info --credentials credentials.json --format pem > certificate.pem` saves the certificate from ZATCA's response, without
  `jq` and `base64`. It never prints the token or the secret. See [`cert-info`](https://docs.fatoority.com/cli/reference/commands/#cert-info).
- `cert-info --cert certificate.der --cert-format der --format pem` turns a certificate into PEM.
- `fatoora --help` describes every command.
- You can check where an archive was built: `gh attestation verify FILE --repo mqqz/fatoority`.
