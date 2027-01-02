# fatoority: ZATCA Phase 2 SDK for JavaScript and TypeScript

fatoority is an open-source JavaScript library for Saudi e-invoicing (Fatoora), for Node.js and the
browser. It builds, signs, checks and submits ZATCA invoices, and it needs neither Java nor ZATCA's
own SDK.

[Documentation](https://docs.fatoority.com/javascript/) · [Free ZATCA tools](https://fatoority.com/tools/) ·
[ZATCA errors explained](https://fatoority.com/errors/) · [Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

- Standard and simplified invoices, credit notes, debit notes and prepayments, as UBL 2.1 XML
- VAT and totals, calculated with exact decimals
- Offline UBL 2.1 validation and ZATCA SDK 238-R3.4.8 business rules (257 assertion sites, 245 distinct rule IDs)
- Signatures, invoice hashes and QR codes, with the key in memory or in an HSM or KMS
- CSRs, and the compliance and production credentials (CSIDs) of a device
- Reporting and clearance, over `fetch` or your own HTTP client

> fatoority is an independent project. It is not affiliated with or endorsed by ZATCA
> (Zakat, Tax and Customs Authority).

## Installation

```sh
npm install fatoority
```

The package has ES modules, TypeScript types and one WebAssembly file (about 1.7 MB with gzip). It
has no runtime dependencies.

| Runtime | Needs |
| --- | --- |
| Node.js | Version 22 or later |
| Browser | A modern one, with WebAssembly, Web Crypto, `FinalizationRegistry` and top-level `await` |
| TypeScript | `moduleResolution` set to `NodeNext` or `bundler` |

## Quick start

This program builds a simplified invoice, signs it and runs the strict check: the schema,
ZATCA's rules, the signature, the QR code, the certificate and the invoice's place in the chain.
Nothing is sent. You need fatoority 0.9 or later.

To try it without a ZATCA account, save
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples)
next to your program. They are public, so use them only for testing.

```js
import { readFileSync, writeFileSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import {
  Address, ChainPosition, InvoiceBuilder, InvoiceSigner, InvoiceSubType, InvoiceTypeKind,
  PaymentMeans, VatCategory,
} from 'fatoority';

// The device's first invoice. For the next one, use ChainPosition.after(counter, hash).
const position = ChainPosition.first();

const builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
builder.setId('INV-1001');
builder.setUuid(randomUUID());
builder.setIssueDatetime(new Date());
builder.setCurrency('SAR');
builder.setChainPosition(position);
builder.setSeller(
  'Example Store',
  Address.create('SA', 'Riyadh', 'King Fahd Road', '1234', '12222', null, '5678', 'Olaya'),
  '399999999900003', '7003339333', 'CRN',
);
builder.addPaymentMeans(PaymentMeans.create('10')); // 10 = cash
builder.addLineItem('Notebook', '2', 'PCE', '50', '15', VatCategory.Standard);
const invoice = builder.build();
const totals = invoice.totals();
console.log(totals.taxAmount, totals.payableAmount); // 15 115

// Sign with the certificate and key of your device.
const signer = InvoiceSigner.fromPem(
  readFileSync('certificate.pem', 'utf8'), readFileSync('private-key.pem', 'utf8'),
);
const signed = signer.sign(invoice);

// The strict check throws IssuanceValidationError on failure. Warnings allow issuance.
const validated = signed.validateForIssuance(position);
for (const warning of validated.warnings()) console.log(warning.code, warning.message);
writeFileSync('signed.xml', validated.invoice().xml);
console.log(signed.invoiceHash, signed.qrCode);
```

## Submit to ZATCA

This reports a simplified invoice. For a standard invoice, call `clearStandardInvoice`, and give the
buyer the XML that ZATCA returns.

```js
import { readFileSync } from 'node:fs';
import { Config, Environment, ProductionCsid, SignedInvoice, ZatcaClient } from 'fatoority';

const environment = Environment.NonProduction; // the sandbox; or Simulation, Production
const client = new ZatcaClient(Config.create(environment));
const credentials = ProductionCsid.create(
  environment, null, process.env.ZATCA_TOKEN, process.env.ZATCA_SECRET,
);
const invoice = SignedInvoice.fromXml(readFileSync('signed.xml', 'utf8'));
const response = await client.reportSimplifiedInvoice(invoice, credentials, 'en');
response.ensureAccepted(); // HTTP success alone is not acceptance.
```

Send from your server. The secret must not reach a browser, and ZATCA's servers may not accept
requests from a web page (CORS).

## Onboard a device

Create the private key and the certificate request (CSR) once per device. Start from the sample
[`csr.properties`](https://github.com/mqqz/fatoority/blob/main/docs/assets/examples/csr.properties):

```js
import { readFileSync } from 'node:fs';
import { CsrProperties, Environment, SigningKey } from 'fatoority';

const properties = CsrProperties.fromStr(readFileSync('csr.properties', 'utf8'));
const key = SigningKey.generate();
const csr = properties.build(key, Environment.NonProduction);
const csrPem = csr.toPem();
const keyPem = key.toPem();
```

Then send ZATCA the CSR and an OTP, the one-time password that you get in the Fatoora portal, with
`requestComplianceCsid`. Send your sample invoices with `checkInvoiceCompliance`, and get the
final credentials with `requestProductionCsid`. [API requests](https://docs.fatoority.com/javascript/guides/api/) has the code.

## Guides

| Goal | Guide |
| --- | --- |
| Use it in a web application | [NestJS and Express](https://docs.fatoority.com/javascript/guides/nestjs/) |
| Follow one invoice from start to sandbox | [Sandbox walkthrough](https://docs.fatoority.com/javascript/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts and mixed VAT | [Invoice creation](https://docs.fatoority.com/javascript/guides/invoice-creation/), [recipes](https://docs.fatoority.com/javascript/guides/invoice-recipes/) |
| Sign with a PEM key, or with an HSM or cloud KMS | [Signing](https://docs.fatoority.com/javascript/guides/invoice-signing/), [external signing](https://docs.fatoority.com/javascript/guides/external-signing/) |
| Check invoices before you send them | [Validation](https://docs.fatoority.com/javascript/guides/validation/), [what it proves](https://docs.fatoority.com/javascript/concepts/validation/) |
| Create a CSR, get credentials, report and clear | [CSR](https://docs.fatoority.com/javascript/guides/csr/), [API requests](https://docs.fatoority.com/javascript/guides/api/) |
| Move to production and renew credentials | [Go live](https://docs.fatoority.com/javascript/guides/go-live/) |
| Fix common errors | [Troubleshooting](https://docs.fatoority.com/javascript/guides/troubleshooting/) |
| Look something up | [JavaScript reference](https://docs.fatoority.com/javascript/reference/package/) |

## Good to know

| Topic | What to know |
| --- | --- |
| Amounts | Exact decimal strings such as `'15.25'`, never a `number`. Invoice counters are `bigint`. |
| Members | Simple values are properties, such as `invoice.xml`. Anything that returns another object or a list is a method, such as `invoice.totals()`. |
| Objects | JavaScript frees them for you. `build()`, `sign(invoice)` and `intoXml()` use up the object, even when they fail. Send XML or PEM text to a worker, never objects. |
| Errors | Each kind has a subclass of `FatooraError`, such as `InvalidInputError` or `NetworkError`, with `code`, `kind`, `message` and `details`. |
| Timeout | A request can take 60 seconds. Use `new ZatcaClient(config, { timeoutMs: 30_000 })` for another limit, and pass `{ signal }` as the last argument of a call to cancel it. |
| Your own `fetch` | Use `new ZatcaClient(config, { fetch })`. |
| Your own HTTP client | Call a method such as `client.prepareReportSimplifiedInvoice`, send its `method`, `url`, `headersJson` and `body()`, and pass every response to `request.decodeResponse(new HttpResponse(status, headers, bytes))`. Do not follow redirects, and do not log the headers: they hold your credentials. |
| Browsers | The package loads `fatoora_ffi.wasm` from the folder of its modules. If your bundler moves them, make it copy that file too. |
| No clear result | A timeout or server error can leave submission status unknown. The client does not retry automatically. Retry the same operation with the exact signed XML, without rebuilding or signing again. |
| Local checks | The ZATCA validation profile skips signature and QR stages for standard invoices. Local checks cannot establish certificate trust or predict acceptance. |

## Free tools and error lookup

These tools run in your browser, and nothing you paste is uploaded:

- [ZATCA XML validator](https://fatoority.com/tools/xml-validator/): UBL schema and ZATCA business rule checks
- [ZATCA QR code decoder](https://fatoority.com/tools/qr-decoder/): the seller, VAT number, totals, hash and signature
- [Invoice hash calculator](https://fatoority.com/tools/invoice-hash/): compare the hash with the one in the XML
- [All tools](https://fatoority.com/tools/): also sample invoices, an XML viewer, and CSR and certificate inspectors

Did ZATCA return an error such as `invalid-invoice-hash` or `BR-KSA-27`? Look it up in
[ZATCA errors explained](https://fatoority.com/errors/).

## Upgrading

Version 0.9 has breaking changes. Read [Upgrade from 0.8 to 0.9](https://docs.fatoority.com/javascript/upgrading/0.9/) first. Older guides: [0.8](https://docs.fatoority.com/javascript/upgrading/0.8/), [0.7](https://docs.fatoority.com/javascript/upgrading/0.7/), [0.6](https://docs.fatoority.com/javascript/upgrading/0.6/).

## License

The original code is available under `MIT OR Apache-2.0`. The WebAssembly file also contains validation rules and
messages from ZATCA's SDK, which keep their own terms, including LGPL v3. Their full text is in `licenses/zatca`. The `license` field on npm covers the original code only.
Read [THIRD_PARTY_NOTICES.md](https://github.com/mqqz/fatoority/blob/main/THIRD_PARTY_NOTICES.md) before you distribute
it: the terms on source code and relinking can apply to you. No ZATCA SDK JAR is included.

To build from source, see
[DEVELOPMENT.md](https://github.com/mqqz/fatoority/blob/main/bindings/js/DEVELOPMENT.md).
