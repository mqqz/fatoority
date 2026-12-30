# Validate an invoice

Source: https://docs.fatoority.com/javascript/guides/validation/

Find mistakes before ZATCA does. Every check works offline. Which one you run depends on what you want to know:

| You want to | Use |
| --- | --- |
| Send an invoice | [The strict check](https://docs.fatoority.com/javascript/guides/validation/#before-you-send-an-invoice), which fails unless the invoice passes |
| See what is wrong with an invoice | [The ZATCA check](https://docs.fatoority.com/javascript/guides/validation/#run-the-zatca-check), which gives you a report |
| Know only that the XML has the right structure | [The schema check](https://docs.fatoority.com/javascript/guides/validation/#check-only-the-schema) |

You need [a project with the package installed](https://docs.fatoority.com/javascript/#set-up-a-project) and
a sample invoice:

```sh
curl -O https://docs.fatoority.com/assets/examples/signed.xml
curl -O https://docs.fatoority.com/assets/examples/invoice.xml
curl -O https://docs.fatoority.com/assets/examples/previous-hash.txt
```

## Run the ZATCA check

The ZATCA check runs the business rules and checks the signature, the QR code and the previous invoice hash.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/javascript/validation.mjs):

```js title="validation.mjs"
import { readFileSync } from 'node:fs';
import { Xml } from 'fatoority';

const xml = readFileSync('invoice.xml', 'utf8');
if (process.argv.includes('--zatca')) {
  const report = Xml.validateZatca(xml, {
    previousInvoiceHash: readFileSync('previous-hash.txt', 'utf8').trim(),
  });
  console.log(JSON.stringify(report, null, 2));
  process.exitCode = report.isValid ? 0 : 1;
} else {
  Xml.validate(xml);
  console.log('XSD valid');
}

```

Run it:

```sh
node validation.mjs --zatca
```

This sample is **not signed**, so the report lists signature and QR errors. That is
expected here. Run it on [an invoice you signed](https://docs.fatoority.com/javascript/guides/invoice-signing/) to see it pass.

The previous hash is the hash of the invoice before this one. In your
application, take it from your own records, not from the invoice you are checking.

## Read the report

| Result | What to do |
| --- | --- |
| Valid | Continue. Keep any warnings. |
| Not valid, with errors | Fix the invoice data. Each finding has a rule code and a message. |
| Not valid, but no errors | The check is incomplete. Usually the previous hash is missing. |

Check `ZatcaValidationReport.isValid` first,
then go through the findings of each stage.

## Before you send an invoice

**New in 0.9** The report is for finding mistakes, and it is easy to forget to read it. As the last step
before you store and send a signed invoice, use the strict check instead. It takes the signed invoice and its
[place in the chain](https://docs.fatoority.com/javascript/reference/invoice-model/#chain-position), and fails unless the invoice passes:

```javascript
try {
  const validated = signed.validateForIssuance(position);
  for (const warning of validated.warnings()) console.log(warning.code, warning.message);
  const invoice = validated.invoice(); // store its xml, then send it
} catch (error) {
  if (!(error instanceof IssuanceValidationError)) throw error;
  for (const finding of error.findings) console.error(finding.code, finding.message);
}
```

Besides the ZATCA check, it compares the invoice counter and the certificate with the invoice.
To keep a record of the check, store the [issuance report](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance-report).
The result and the error both have it.
See the [strict check](https://docs.fatoority.com/javascript/reference/invoice-validation/#issuance) for the details.

## Check only the schema

The schema check is quick, and tells you that the XML has the structure of UBL 2.1. It does not run the
business rules, so an invoice that passes can still be rejected.

Run the same program without `--zatca`:

```sh
node validation.mjs
```

It prints `XSD valid`.

## Next

- [What local validation proves](https://docs.fatoority.com/javascript/concepts/validation/), and what only ZATCA can tell
- [Send the invoice to ZATCA](https://docs.fatoority.com/javascript/guides/api/)
- [Validation reference](https://docs.fatoority.com/javascript/reference/invoice-validation/)
