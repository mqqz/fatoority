---
title: ZATCA Phase 2 Node.js SDK - TypeScript Examples
description: ZATCA Phase 2 e-invoicing for Node.js, TypeScript and NestJS. npm install, then build, sign, validate and report Saudi invoices.
---

# ZATCA Phase 2 Node.js SDK: TypeScript examples

`fatoority` is an open-source ZATCA Phase 2 (Fatoora) SDK for Node.js and
TypeScript. It builds the UBL XML, calculates VAT, signs the invoice, generates
the QR code, validates against ZATCA's rules and calls the reporting and clearance
APIs. It is one npm package with a WebAssembly core, bundled TypeScript types and
no runtime dependencies or native build step.

This guide goes from an empty folder to a signed, validated invoice, then shows
a NestJS service and what changes for production.

## What you need

- Node.js 22 or later
- An ES module project (`"type": "module"`), or `import()` from CommonJS
- No ZATCA account for the first example: it runs offline with a demonstration certificate

## Install the Node.js SDK

```sh
mkdir zatca-demo && cd zatca-demo
npm init -y
npm pkg set type=module
npm install fatoority
```

Download the demonstration certificate and key into the project folder. They are
public test files, not credentials for a real business:

```sh
curl -O https://docs.fatoority.com/assets/examples/certificate.pem
curl -O https://docs.fatoority.com/assets/examples/private-key.pem
```

## Complete example: sign and validate a ZATCA invoice in TypeScript

Save this as `quickstart.ts`
([download](../assets/examples/sdk/typescript/quickstart.ts)). It builds a
simplified tax invoice for two notebooks at SAR 50 with 15% VAT, signs it and runs
the local ZATCA checks. The same code is valid JavaScript if you remove the two
type annotations and save it as `quickstart.mjs`.

```ts
--8<-- "docs/assets/examples/sdk/typescript/quickstart.ts"
```

Run it. Node.js 22.18 and later execute TypeScript directly; on earlier 22.x
releases use `npx tsx quickstart.ts`:

```sh
node quickstart.ts
```

### Expected output

```text
Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR
Invoice hash: xeWgLalUQY+XRtdYRoxRJQL/qsDmkoJf0QjXP2LKfgI=
QR payload: AQ1FeGFtcGxlIFN0b3JlAg8zOTk5OTk5...
Local ZATCA validation: passed
Saved signed.xml
```

Your invoice hash differs on every run because the UUID and issue time change.
`signed.xml` is a complete Phase 2 invoice: UBL 2.1 XML with the XAdES signature,
the invoice hash and the QR code embedded.

## What the code does

| Step | Call | Result |
| --- | --- | --- |
| Build | `InvoiceBuilder.create(...)`, `builder.build()` | UBL XML with totals and VAT calculated from exact decimals |
| Sign | `signer.sign(invoice)` | ECDSA signature, invoice hash and QR code added to the XML |
| Validate | `Xml.validateZatca(xml, { previousInvoiceHash })` | UBL schema, all 257 ZATCA business rules, signature, QR and hash-chain checks |

Amounts go in and come out as decimal strings such as `'50'` or `'0.15'`, so no
value passes through a floating-point `number`. Invoice counters are `bigint`. The
validation report is a plain object you can return from an API or
`JSON.stringify`. For credit notes, discounts, mixed VAT rates and standard (B2B)
invoices with a buyer, see the [invoice recipes](../guides/invoice-recipes.md).

## Use it in NestJS

A default NestJS project compiles to CommonJS, and `fatoority` is an ES module
with top-level await, so `require()` cannot load it. Load it once with `import()`
in `onModuleInit` ([download](../assets/examples/sdk/typescript/invoice.service.ts)):

```ts
--8<-- "docs/assets/examples/sdk/typescript/invoice.service.ts"
```

Set `"module": "nodenext"` and `"moduleResolution": "nodenext"` in
`tsconfig.json`. With `"module": "commonjs"`, TypeScript rewrites `import()` to
`require()` and startup fails with `ERR_REQUIRE_ASYNC_MODULE`. The same pattern
works in any CommonJS Express or Fastify application.

Then call it from a controller:

```ts
@Post('invoices')
issue(@Body() sale: { invoiceId: string; lines: SaleLine[] }) {
  return this.invoices.issue(sale.invoiceId, sale.lines);
}
```

These calls are synchronous. On a desktop CPU, building and signing one invoice
took about 5 ms and validating it about 4 ms (about 32 ms in versions up to
0.8.0); the first validation in a process took about 0.4 s while the rules load. Under heavy load, move the work to a worker
thread; each worker loads its own copy of the module and its own signer.

## Report the invoice to ZATCA

Simplified (B2C) invoices are reported within 24 hours of issue. Standard (B2B)
invoices are cleared before you hand them to the buyer. Both need the credentials
you receive during onboarding:

```js
--8<-- "docs/assets/examples/javascript/api.mjs"
```

The client sends with `fetch`. Pass `{ signal: AbortSignal.timeout(30_000) }` as
the last argument to bound a call, or `new ZatcaClient(config, { fetch })` to use
your own. A 2xx response is not acceptance: call `response.ensureAccepted()` or
read `response.outcome`. For clearance, use `clearStandardInvoice` and keep
`response.clearedInvoiceXml`. See the [API guide](../guides/api.md).

## Go live

1. **Onboard each device.** Generate a key and CSR with `CsrProperties` and
   `SigningKey` ([CSR guide](../guides/csr.md)), get an OTP from the Fatoora portal,
   then exchange the CSR for a compliance CSID, pass the compliance checks and
   request a production CSID ([API guide](../guides/api.md#obtain-credentials)).
2. **Keep the chain.** Each device has its own invoice counter and previous
   invoice hash. Store both with the invoice, in one database transaction.
3. **Protect the key.** Load it from a secret manager, or keep it in an HSM or
   cloud KMS with [external signing](../guides/external-signing.md).
4. **Switch environment.** Use `Environment.Simulation` for end-to-end tests and
   `Environment.Production` to go live. Credentials belong to one environment.

The [sandbox walkthrough](../guides/sandbox-walkthrough.md) has a complete
TypeScript program that does all of this against ZATCA's Integration Sandbox.

## Common errors and fixes

| Error | Cause | Fix |
| --- | --- | --- |
| `SyntaxError: Cannot use import statement outside a module` | The project is CommonJS; `npm init -y` writes `"type": "commonjs"` | `npm pkg set type=module`, or name the file `.mjs` / `.mts` |
| `Error [ERR_REQUIRE_ASYNC_MODULE]: require() cannot be used on an ESM graph with top-level await` | `require('fatoority')`, directly or because TypeScript compiled `import` to `require` | Use `await import('fatoority')` and `"module": "nodenext"`, as in the NestJS example |
| `npm warn EBADENGINE Unsupported engine` at install | Node.js older than 22 | Upgrade Node.js |
| `ValidationError: invoice validation failed; Seller: Missing` | A required field was not set before `build()` | Read `error.details.issues` for each field and set it |
| `InvalidInputError: invoice has been consumed` (or `builder has been consumed`) | The unsigned invoice was used after `signer.sign(invoice)`, or a builder after `build()` | Read from the signed invoice, or read what you need before signing |
| `InvalidInputError: invalid signing input: private key does not match signing certificate` | The key is not the one the certificate was issued for, often from a later CSR attempt | Use the key generated with the CSR that produced this certificate |
| `TypeError: The "src" argument must be of type string. Received type number` | A `number` such as `2.5` was passed for a quantity, price or rate | Pass a decimal string: `'2.5'` |
| `report.isValid` is `false` with no error findings | No `previousInvoiceHash` was passed, so the hash-chain stage could not run | Pass the previous invoice's hash |
| Finding `PIH_MISMATCH` | The hash in the invoice is not the one you passed to validation | Use the same stored hash for building and validating |
| Finding `SIGNATURE_DIGEST` | The XML changed after signing, often by pretty-printing or re-encoding | Store and send `signed.xml` byte for byte |
| Warning `BR-KSA-98` | The issue time is more than 24 hours old | A warning only; report simplified invoices within 24 hours |
| `fatoora_ffi.wasm` returns 404 in a browser build | The bundler did not copy the WebAssembly file | Serve it beside the package modules; see the [reference](../reference/bindings/javascript.md) |
| `UnauthorizedError` | Token, secret and environment do not belong together | Use credentials issued for the client's environment |
| `ApiError` from `ensureAccepted()` | ZATCA answered but did not accept the invoice | Read `response.validationResults()` and fix the invoice before resending |

Every SDK error is a `FatooraError` subclass with a stable `code`, a `kind` and
parsed `details`. See [errors](../reference/errors.md).

## FAQ

**Do I need Java or the official ZATCA SDK?** No. The package contains a
WebAssembly module with the schemas and rules embedded.

**Does it run in the browser, Deno, Bun or on serverless?** It needs WebAssembly,
Web Crypto, `FinalizationRegistry` and top-level await. Node.js 22+ and modern
browsers are tested. Keep signing keys on a server you control.

**Does it work offline?** Building, signing, QR generation and validation need no
network. Only onboarding, reporting and clearance call ZATCA.

**Does passing local validation mean ZATCA will accept the invoice?** Not always.
The local checks cover the schema and all 257 business rules of ZATCA SDK
238-R3.4.8 and are [tested against the official SDK](../development/sdk-parity.md),
but the gateway also checks your certificate's issuer and has the final word.

## Next steps

- [JavaScript and TypeScript reference](../reference/bindings/javascript.md): types, errors, browser deployment
- [Invoice recipes](../guides/invoice-recipes.md): discounts, mixed VAT, credit notes, prepayments
- [Validation guide](../guides/validation.md): reading reports and incomplete results
- Other languages: [Python](python.md), [C#](csharp.md), [Android](android.md), [Flutter](flutter.md)

fatoority is MIT or Apache-2.0 licensed and is not affiliated with ZATCA.
