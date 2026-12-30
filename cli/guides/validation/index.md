# Validate an invoice

Source: https://docs.fatoority.com/cli/guides/validation/

Find mistakes before ZATCA does. Every check works offline. Which one you run depends on what you want to know:

| You want to | Use |
| --- | --- |
| Send an invoice | [Two commands](https://docs.fatoority.com/cli/guides/validation/#before-you-send-an-invoice) that must both succeed |
| See what is wrong with an invoice | [The ZATCA check](https://docs.fatoority.com/cli/guides/validation/#run-the-zatca-check), which gives you a report |
| Know only that the XML has the right structure | [The schema check](https://docs.fatoority.com/cli/guides/validation/#check-only-the-schema) |

You need [the command line installed](https://docs.fatoority.com/cli/#set-up-a-project) and
a sample invoice:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/previous-hash.txt
```

## Run the ZATCA check

The ZATCA check runs the business rules and checks the signature, the QR code and the previous invoice hash.

**Linux, macOS**

```sh
fatoora validate --invoice invoice.xml --profile zatca --format json \
  --previous-invoice-hash "$(cat previous-hash.txt)"
```

**PowerShell**

```powershell
fatoora validate --invoice invoice.xml --profile zatca --format json `
  --previous-invoice-hash (Get-Content -Raw previous-hash.txt).Trim()
```

This sample is **not signed**, so the report lists signature and QR errors. That is
expected here. Run it on [an invoice you signed](https://docs.fatoority.com/cli/guides/invoice-signing/) to see it pass.

The previous hash is the hash of the invoice before this one. In your
application, take it from your own records, not from the invoice you are checking.

## Read the report

The exit code says it all: `0` valid, `2` rejected, `3` the check failed to run,
`4` incomplete. The JSON has the details.

| Result | What to do |
| --- | --- |
| Valid | Continue. Keep any warnings. |
| Not valid, with errors | Fix the invoice data. Each finding has a rule code and a message. |
| Not valid, but no errors | The check is incomplete. Usually the previous hash is missing. |

Read `is_valid`, `is_complete` and the findings in `stages`.

## Before you send an invoice

Send a signed invoice only if both of these commands end with exit code 0:

```sh
fatoora qr-read --invoice signed.xml > /dev/null &&
  fatoora validate --invoice signed.xml --profile zatca --previous-invoice-hash "$PREVIOUS_HASH" &&
  echo "Local checks passed"
```

You need the first one for a **standard** invoice: `qr-read` fails unless the signature, the stored
invoice hash and the QR code match the invoice. The ZATCA check skips them for a standard invoice,
so on its own it does not notice a change after signing.

Neither command looks at the invoice counter or at the certificate. Compare the counter with your
own records, and read the certificate's VAT number, invoice types and expiry date with
`fatoora cert-info --cert certificate.pem`.

## Check only the schema

The schema check is quick, and tells you that the XML has the structure of UBL 2.1. It does not run the
business rules, so an invoice that passes can still be rejected.

```sh
fatoora validate --invoice invoice.xml
```

It prints `OK`.

## Next

- [What local validation proves](https://docs.fatoority.com/cli/concepts/validation/), and what only ZATCA can tell
- [Send the invoice to ZATCA](https://docs.fatoority.com/cli/guides/api/)
- [Validation reference](https://docs.fatoority.com/cli/reference/invoice-validation/)
