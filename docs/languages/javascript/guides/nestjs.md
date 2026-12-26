---
title: ZATCA E-Invoicing in NestJS
description: Issue signed ZATCA Phase 2 invoices from a NestJS service, and load fatoority correctly in a CommonJS project.
---

# NestJS

Issue a signed invoice from a NestJS service. The same approach works in Express
and Fastify.

## Set up TypeScript

`fatoority` is an ES module, and a new NestJS project is not. Set this in
`tsconfig.json`, so that `import()` keeps working:

```json
{
  "compilerOptions": {
    "module": "nodenext",
    "moduleResolution": "nodenext"
  }
}
```

Without it, the application stops at startup with `ERR_REQUIRE_ASYNC_MODULE`.

## Add the service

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

## Before production

- Keep the counter and the last hash in your database, and lock the device's row
  while you issue an invoice. The example keeps them in memory.
- Send invoices to ZATCA from a queue, so a slow network does not slow down the sale.
- Building, signing and validating take a few milliseconds each and block the event
  loop. The first validation takes about half a second while the rules load, so run
  one at startup. If you issue many invoices, use a worker thread.

## Next

- [Report the invoice](api.md)
- [Show the QR code](qr.md)
- [Go live](go-live.md)
