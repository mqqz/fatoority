# ZATCA Phase 2 Node.js and TypeScript SDK

Source: https://docs.fatoority.com/javascript/

Create, sign and validate a Saudi e-invoice (ZATCA Phase 2, Fatoora) in a few
minutes. This runs on your computer. You need no ZATCA account and no internet
connection after the install.

## Set up a project

You need Node.js 22.18 or later. On an older Node.js 22, run the first example
with `npx tsx quickstart.ts`.

```sh
mkdir zatca-demo && cd zatca-demo
npm init -y
npm pkg set type=module
npm install fatoority
```

Then download a practice certificate and key. They are public, so use them only
for testing:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Your first invoice

This sells two notebooks at SAR 50 each, plus 15% VAT.

Save this file, or [download it](https://docs.fatoority.com/assets/examples/sdk/typescript/quickstart.ts):

```ts title="quickstart.ts"
// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
import { readFileSync, writeFileSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import {
  Address, ChainPosition, FatooraError, InvoiceBuilder, InvoiceSigner,
  InvoiceSubType, InvoiceTypeKind, IssuanceValidationError, PaymentMeans,
  VatCategory,
} from 'fatoority';

function main(): void {
  // The place of this invoice in the chain of the device. After the first
  // one, store the counter and hash of each invoice, and use
  // ChainPosition.after(counter, hash).
  const position = ChainPosition.first();

  // 1. Build the invoice. Totals and VAT are calculated for you.
  const builder = InvoiceBuilder.create(
    InvoiceTypeKind.Tax, InvoiceSubType.Simplified,
  );
  builder.setId('INV-1001');
  builder.setUuid(randomUUID());
  builder.setIssueDatetime(new Date());
  builder.setCurrency('SAR');
  builder.setChainPosition(position);
  builder.setSeller(
    'Example Store',
    Address.create(
      'SA', 'Riyadh', 'King Fahd Road', '1234', '12222',
      null, '5678', 'Olaya',
    ),
    '399999999900003', '7003339333', 'CRN',
  );
  builder.addPaymentMeans(PaymentMeans.create('10')); // 10 = cash
  // Amounts are exact decimal strings, never numbers.
  builder.addLineItem(
    'Notebook', '2', 'PCE', '50', '15', VatCategory.Standard,
  );
  const invoice = builder.build();
  const totals = invoice.totals();
  console.log(
    `Net: ${totals.lineExtension} SAR, VAT: ${totals.taxAmount} SAR, ` +
    `payable: ${totals.payableAmount} SAR`,
  );

  // 2. Sign it. This adds the cryptographic stamp, the
  // invoice hash and the QR code.
  const signer = InvoiceSigner.fromPem(
    readFileSync('certificate.pem', 'utf8'),
    readFileSync('private-key.pem', 'utf8'),
  );
  const signed = signer.sign(invoice);
  console.log('Invoice hash:', signed.invoiceHash);
  console.log('QR payload:', signed.qrCode.slice(0, 32) + '...');

  // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR,
  // hash chain and certificate. It throws if a check fails.
  const validated = signed.validateForIssuance(position);
  for (const warning of validated.warnings()) {
    console.log(`Warning: ${warning.code} ${warning.message}`);
  }
  console.log('Local ZATCA validation: passed');

  writeFileSync('signed.xml', validated.invoice().xml);
  console.log('Saved signed.xml');
}

try {
  main();
} catch (error) {
  if (error instanceof IssuanceValidationError) {
    for (const { severity, code, message } of error.findings) {
      console.error(`${severity}: ${code} ${message}`);
    }
    console.error('Local ZATCA validation failed; nothing was saved');
    process.exitCode = 1;
  } else if (error instanceof FatooraError) {
    console.error(`${error.name} (code ${error.code}): ${error.message}`);
    process.exitCode = 1;
  } else {
    throw error;
  }
}

```

Run it:

```sh
node quickstart.ts
```

You should see:

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: 2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

`signed.xml` is a complete Phase 2 invoice, with its signature, hash and QR code.
Your hash will be different, because every invoice has its own ID and time.

## What happened

1. You gave the seller and the items, and fatoority calculated the VAT and wrote the XML.
2. Signing added the signature, the hash and the QR code.
3. The strict check ran all of ZATCA's business rules on your computer. It also compared the
   invoice with the certificate and with its place in the chain.

Nothing was sent to ZATCA. [How e-invoicing works](https://docs.fatoority.com/javascript/concepts/e-invoicing/) explains the
signature, the chain and the two kinds of invoice in five minutes.

## Add it to your application

There are complete examples for [NestJS and Express](https://docs.fatoority.com/javascript/guides/nestjs/). In Fastify or any
other server the code is the same.

Wherever it runs, four things matter:

- Load the certificate and key once, when the application starts, and reuse the signer.
- Keep the counter and the last hash in your database, because every invoice contains the hash
  of the one before it. Lock the device while you issue an invoice, and save everything in one
  transaction.
- Store the signed XML exactly as you got it. Even formatting it breaks the signature.
- ZATCA must clear a standard (B2B) invoice before you give it to the buyer. You can hand over a
  simplified (B2C) invoice right away, and report it within 24 hours.

## Common errors

| You see | Do this |
| --- | --- |
| `Cannot use import statement outside a module` | Run `npm pkg set type=module`, or name the file `.mjs`. |
| `ERR_REQUIRE_ASYNC_MODULE` | Load the package with `await import('fatoority')`. In TypeScript, also set `"module": "nodenext"`; see [NestJS](https://docs.fatoority.com/javascript/guides/nestjs/). |
| `EBADENGINE Unsupported engine` | Upgrade to Node.js 22 or later. |
| `fatoora_ffi.wasm` gives 404 in a browser | Your bundler did not copy the file. Serve it next to the package's modules; see [the package reference](https://docs.fatoority.com/javascript/reference/package/). |

[Fix common errors](https://docs.fatoority.com/javascript/guides/troubleshooting/) has the errors from building, validating and
sending. For a ZATCA code such as `BR-KSA-98`, see
[ZATCA errors explained](https://fatoority.com/errors/).

## Questions

**Do I need Java or ZATCA's own SDK?** No. The rules and schemas are built in.

**Does it work offline?** Yes. Only getting credentials and sending invoices use the network.

**If it passes here, will ZATCA accept it?** Usually. The library checks the schema and all 257
business rules of ZATCA's SDK, but ZATCA has the final word. See
[what local validation proves](https://docs.fatoority.com/javascript/concepts/validation/).

**Which invoices can it create?** Standard (B2B) and simplified (B2C) tax invoices, credit notes,
debit notes and prepayments.

**Does it run in the browser?** Yes, for creating and validating invoices. Keep signing keys
and ZATCA credentials on your server. See [browsers](https://docs.fatoority.com/javascript/reference/package/#browsers).

**Does it run on Deno, Bun or serverless platforms?** We have not tested them. They need
WebAssembly, Web Crypto, `FinalizationRegistry` and top-level await. Node.js 22 and modern
browsers are tested.

**Why are amounts strings?** A JavaScript `number` cannot hold most decimal amounts exactly.
See [amounts and rounding](https://docs.fatoority.com/javascript/reference/numbers/).

**What does it cost?** Nothing. It is open source under the MIT or Apache 2.0 license. The ZATCA
rules inside it [keep their own terms](https://docs.fatoority.com/javascript/reference/xml-and-schemas/#licenses).

## Next

- [Send your first sandbox invoice](https://docs.fatoority.com/javascript/guides/sandbox-walkthrough/)  
  One complete program that you run offline, then against ZATCA's test system.
- [Discounts, VAT and credit notes](https://docs.fatoority.com/javascript/guides/invoice-recipes/)  
  Short recipes, with prepayments and other VAT rates.
- [Validate an invoice](https://docs.fatoority.com/javascript/guides/validation/)  
  Check your own invoices, or those of another system.
- [Read the QR code](https://docs.fatoority.com/javascript/guides/qr/)  
  Get its text and draw it on a receipt.
- [Create a CSR and private key](https://docs.fatoority.com/javascript/guides/csr/)  
  The first step to register a device with ZATCA.
- [Report and clear invoices](https://docs.fatoority.com/javascript/guides/api/)  
  Get credentials, send invoices and read the result.
- [Sign with an HSM or KMS](https://docs.fatoority.com/javascript/guides/external-signing/)  
  Keep the private key out of your application.
- [Go live](https://docs.fatoority.com/javascript/guides/go-live/)  
  Move from the sandbox to production.
