---
title: ZATCA E-Invoicing in NestJS and Express
description: Issue signed ZATCA Phase 2 invoices from a Node.js server, with complete NestJS and Express examples in TypeScript and JavaScript.
---

# NestJS and Express

Issue a signed invoice from a web request. In both frameworks, one service holds the signer,
so the certificate and key load once.

## NestJS

New NestJS projects work as they are. Older ones compile to CommonJS, while `fatoority` is an ES
module. If your `package.json` does not have `"type": "module"`, check that `tsconfig.json` has
this, so that `import()` keeps working:

```json
{
  "compilerOptions": {
    "module": "nodenext",
    "moduleResolution": "nodenext"
  }
}
```

Without it, the application stops at startup with `ERR_REQUIRE_ASYNC_MODULE`.

Install the package with `npm install fatoority`, and put the
[two practice files](../index.md#set-up-a-project) in the project folder. Save this as
`src/invoice.service.ts` ([download](/assets/examples/sdk/typescript/invoice.service.ts)):

```ts
--8<-- "docs/assets/examples/sdk/typescript/invoice.service.ts"
```

Add it to the `providers` of your module, and call it from a controller:

```ts
@Post('invoices')
issue(@Body() sale: { invoiceId: string; lines: SaleLine[] }) {
  return this.invoices.issue(sale.invoiceId, sale.lines);
}
```

Start the server. It listens on port 3000:

```sh
npm run start
```

## Express

```sh
npm install fatoority express
```

Save this as `server.mjs` ([download](/assets/examples/sdk/typescript/express.mjs)):

```js
--8<-- "docs/assets/examples/sdk/typescript/express.mjs"
```

Put the [two practice files](../index.md#set-up-a-project) next to it, and start the server. It
listens on port 3000 and prints nothing:

```sh
node server.mjs
```

## Create an invoice

With the server running, open another terminal:

```sh
curl -X POST localhost:3000/invoices -H 'content-type: application/json' \
  -d '{"invoiceId": "INV-1", "lines": [{"description": "Notebook", "quantity": "2", "unitPrice": "50"}]}'
```

The response has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

## Before production

- Keep the counter and the last hash in your database, and lock the device's row
  while you issue an invoice. The example keeps them in memory, so a restart or a second process
  begins another chain.
- Load the certificate and key from a secret store, and keep them out of your repository.
- Send invoices to ZATCA from a queue, so a slow network does not slow down the sale.
- Building, signing and validating take a few milliseconds each and block the event
  loop. The first validation takes about half a second while the rules load, so run
  one at startup. If you issue many invoices, use a worker thread.

## Next

- [Report the invoice](api.md)
- [Show the QR code](qr.md)
- [Go live](go-live.md)
