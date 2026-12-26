# Fatoority: ZATCA Phase 2 SDK for JavaScript and TypeScript

Open-source library for Saudi Arabian e-invoicing (Fatoora) in Node.js and the
browser. Generate, sign, validate and submit ZATCA invoices without installing
Java or the official SDK.

- Standard and simplified tax invoices, credit notes, debit notes and prepayments
- UBL 2.1 XML generation with exact decimal VAT and totals
- Offline XSD and business-rule validation (all 257 rules of ZATCA SDK 238-R3.4.8)
- ECDSA signing, invoice hashes and QR code generation, with the key in memory or in an HSM or KMS
- CSR generation and device onboarding (compliance and production CSIDs)
- Clearance and reporting APIs over `fetch`, or your own HTTP transport

One WebAssembly module (about 1.5 MB gzipped), ES modules, bundled TypeScript
types and no runtime dependencies. [Documentation](https://docs.fatoority.com/javascript/) ·
[Source](https://github.com/mqqz/fatoority) ·
[Changelog](https://github.com/mqqz/fatoority/blob/main/CHANGELOG.md)

> Fatoority is not affiliated with or endorsed by ZATCA (Zakat, Tax and Customs Authority).

## Installation

```sh
npm install fatoority
```

Requires Node.js 22 or later, or a modern browser with WebAssembly, Web Crypto,
`FinalizationRegistry` and top-level await. The package is ESM only.

## Quick start

Build a simplified invoice, sign it and check it against ZATCA's rules, all
offline. To try it without onboarding, use the demonstration
[`certificate.pem` and `private-key.pem`](https://github.com/mqqz/fatoority/tree/main/docs/assets/examples).

```js
import { readFileSync, writeFileSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import {
  Address, InvoiceBuilder, InvoiceSigner, InvoiceSubType, InvoiceTypeKind,
  PaymentMeans, VatCategory, Xml,
} from 'fatoority';

// Hash of the previous invoice; this is the fixed value for a device's first one.
const previousHash = 'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==';

const builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
builder.setId('INV-1001');
builder.setUuid(randomUUID());
builder.setIssueDatetime(new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'));
builder.setCurrency('SAR');
builder.setInvoiceCounter(1n);
builder.setPreviousInvoiceHash(previousHash);
builder.setVatCategory(VatCategory.Standard);
builder.setSeller(
  'Example Store',
  Address.create('SA', 'Riyadh', 'King Fahd Road', '1234', '12222', null, '5678', 'Olaya'),
  '399999999900003', '7003339333', 'CRN',
);
builder.addPaymentMeans(PaymentMeans.create('10', null));
builder.addLineItem('Notebook', '2', 'PCE', '50', '15', VatCategory.Standard);
const invoice = builder.build();
const totals = invoice.totals();
console.log(totals.taxAmount, totals.payableAmount); // 15 115

// Sign with the certificate and key issued during onboarding.
const signer = InvoiceSigner.fromPem(
  readFileSync('certificate.pem', 'utf8'), readFileSync('private-key.pem', 'utf8'),
);
const signed = signer.sign(invoice);
writeFileSync('signed.xml', signed.xml);
console.log(signed.invoiceHash, signed.qrCode);

// Run ZATCA's XSD and business rules locally before submitting.
const report = Xml.validateZatca(signed.xml, { previousInvoiceHash: previousHash });
for (const stage of report.stages) {
  for (const finding of stage.findings) console.log(finding.severity, finding.code, finding.message);
}
console.log('valid:', report.isValid);
```

## Submit to ZATCA

Report a simplified invoice (or clear a standard one with `clearStandardInvoice`)
using the credentials from onboarding:

```js
import { ClearanceMode, Config, Environment, ProductionCsid, SignedInvoice, ZatcaClient } from 'fatoority';

const environment = Environment.NonProduction; // or Simulation, Production
const client = new ZatcaClient(Config.create(environment));
const credentials = ProductionCsid.create(
  environment, null, process.env.ZATCA_TOKEN, process.env.ZATCA_SECRET,
);
const invoice = SignedInvoice.fromXml(signedXml);
const response = await client.reportSimplifiedInvoice(
  invoice, credentials, ClearanceMode.Disabled, 'en',
);
response.ensureAccepted(); // A successful HTTP status alone is not acceptance.
```

Requests are prepared and responses decoded in WebAssembly; the client sends them
with `fetch`. Pass `new ZatcaClient(config, { fetch })` to inject your own, and an
`AbortSignal` as `{ signal }` to cancel. A request can take 60 seconds, unless you set
`timeoutMs`. Requests refuse redirects.

## Onboard a device

Generate the signing key and the certificate signing request that ZATCA exchanges
for a compliance CSID:

```js
import { CsrProperties, Environment, SigningKey } from 'fatoority';

const key = SigningKey.generate();
const csr = CsrProperties.fromStr(propertiesText).build(key, Environment.NonProduction);
const csrPem = csr.toPem();
const keyPem = key.toPem();
```

## Guides

| Task | Guide |
| --- | --- |
| Step-by-step integration with NestJS, common errors | [Integration guide](https://docs.fatoority.com/javascript/) |
| End-to-end sandbox run in TypeScript: create, sign, validate, report | [Sandbox walkthrough](https://docs.fatoority.com/javascript/guides/sandbox-walkthrough/) |
| Build invoices, credit notes, discounts, mixed VAT | [Invoice creation](https://docs.fatoority.com/javascript/guides/invoice-creation/), [recipes](https://docs.fatoority.com/javascript/guides/invoice-recipes/) |
| Sign with a PEM key, or an HSM or cloud KMS | [Signing](https://docs.fatoority.com/javascript/guides/invoice-signing/), [external signing](https://docs.fatoority.com/javascript/guides/external-signing/) |
| Read validation reports | [Validation](https://docs.fatoority.com/javascript/guides/validation/) |
| CSR, CSIDs, reporting and clearance | [CSR](https://docs.fatoority.com/javascript/guides/csr/), [API requests](https://docs.fatoority.com/javascript/guides/api/) |
| Full API, browser deployment | [JS/TS reference](https://docs.fatoority.com/javascript/reference/package/) |

## Good to know

- **Types.** Value getters are read-only properties (`invoice.xml`,
  `address.city`, `totals.taxAmount`); members that take arguments or return
  another native object (`invoice.totals()`) are methods. Decimal arguments and
  outputs are exact decimal strings, never `number`; invoice counters are
  `bigint`; binary data is a `Uint8Array`. Optional text is `string | null`,
  distinct from `''`. Enumerated codes are enum classes such as
  `VatCategory.Standard`, each with a string-literal union type such as
  `VatCategoryValue`. Response statuses are an enum or `null`, with the exact
  text in the matching `*Raw` property.
- **Errors.** Failures throw one `FatooraError` subclass per kind
  (`InvalidInputError`, `ValidationError`, `XmlError`, `CryptoError`,
  `NetworkError`, `UnauthorizedError`, `ApiError`, ...) with `code`, `kind`,
  `message` and parsed `details`. Network and cancellation failures throw
  `NetworkError` with the host error as `cause`.
- **Validation.** `Xml.validateZatca(xml, { previousInvoiceHash, evaluatedAt })`
  returns a plain typed object (`isValid`, `stages[].findings[]` with `severity`,
  `layer`, `code`, `message`, `location`). Pass `evaluatedAt` for reproducible
  results. Passing locally does not establish certificate issuer trust or
  acceptance by the ZATCA gateway.
- **Your own transport.** Import `ZatcaClient` from `fatoority/raw`, call a
  `prepare*` method, send `method`, `url`, `headersJson` and
  `body().toUint8Array()` yourself, then finish with
  `request.decode(status, bytes)`. A prepared request contains authorization
  headers and must not be logged.
- **Memory.** Native objects are released by `FinalizationRegistry`; do not share
  handles between workers. Consuming operations such as `build()`, signing and
  `intoXml()` reject reuse.
- **Browsers.** The loader resolves `fatoora_ffi.wasm` relative to the package
  modules, so deploy them together or configure your bundler to copy the file.
  Direct gateway requests depend on the gateway's CORS policy. There are no
  filesystem helpers; read files in the host and pass their contents. Keep signing
  keys and credentials where your application can protect them.

## License

This package follows the native CLI/FFI archives and Python wheels: the compiled
validator includes SDK-derived rule predicates and messages, and the upstream
notices are distributed with it. This is not an entirely MIT/Apache-2.0 artifact.

Original project code is `MIT OR Apache-2.0`. The 257 translated assertion sites
and imported messages retain the terms recorded for ZATCA SDK `238-R3.4.8`,
including LGPL v3. The included GPL v3 text is incorporated by LGPL v3; its
presence is not a separate relicensing of all project code. The SDK's CEN
stylesheet claims LGPL v3 through EUPL compatibility; the exact upstream revision
and conversion basis remain unverified, as recorded in the existing native notices.

The npm `license` field covers the original project code only. For the rest, read
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [licenses/zatca/NOTICE.md](licenses/zatca/NOTICE.md), alongside
[LGPL v3](licenses/zatca/LICENSE-LGPL-3.0.txt) and
[GPL v3](licenses/zatca/LICENSE-GPL-3.0.txt). Copying notices alone does not resolve
all distribution obligations; downstream distribution must account for the
applicable source and relinking requirements. The source and build instructions
are in the [Fatoority repository](https://github.com/mqqz/fatoority), with versioned
source under the corresponding release tag. No ZATCA SDK JAR is bundled.

Building from source is covered in
[DEVELOPMENT.md](https://github.com/mqqz/fatoority/blob/main/bindings/js/DEVELOPMENT.md).
