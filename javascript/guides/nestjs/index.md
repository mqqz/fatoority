# NestJS and Express

Source: https://docs.fatoority.com/javascript/guides/nestjs/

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
[two practice files](https://docs.fatoority.com/javascript/#set-up-a-project) in the project folder. Save this as
`src/invoice.service.ts` ([download](https://docs.fatoority.com/assets/examples/sdk/typescript/invoice.service.ts)):

```ts
// A NestJS provider that issues signed ZATCA simplified invoices.
import {
  Injectable, OnModuleInit, UnprocessableEntityException,
} from '@nestjs/common';
import { readFileSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import type { InvoiceSigner } from 'fatoority';

export interface SaleLine {
  description: string;
  quantity: string;
  unitPrice: string;
}

@Injectable()
export class InvoiceService implements OnModuleInit {
  // fatoority is an ES module. A default NestJS project compiles to CommonJS,
  // so load it with import() once at startup instead of a top-level import.
  private sdk!: typeof import('fatoority');
  private signer!: InvoiceSigner;

  async onModuleInit(): Promise<void> {
    this.sdk = await import('fatoority');
    // Load the certificate and key once, not per request.
    this.signer = this.sdk.InvoiceSigner.fromPem(
      readFileSync('certificate.pem', 'utf8'),
      readFileSync('private-key.pem', 'utf8'),
    );
  }

  // The counter and hash of the last invoice of this device. Keep
  // them in your database and update them in the same transaction
  // that stores the invoice.
  private last?: { counter: bigint; hash: string };

  issue(invoiceId: string, lines: SaleLine[]) {
    const {
      Address, ChainPosition, FatooraError, InvoiceBuilder, InvoiceSubType,
      InvoiceTypeKind, IssuanceValidationError, PaymentMeans, VatCategory,
    } = this.sdk;
    try {
      const position = this.last
        ? ChainPosition.after(this.last.counter, this.last.hash)
        : ChainPosition.first();
      const builder = InvoiceBuilder.create(
        InvoiceTypeKind.Tax, InvoiceSubType.Simplified,
      );
      builder.setId(invoiceId);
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
      builder.addPaymentMeans(PaymentMeans.create('10'));
      for (const line of lines) {
        builder.addLineItem(
          line.description, line.quantity, 'PCE',
          line.unitPrice, '15', VatCategory.Standard,
        );
      }
      const signed = this.signer.sign(builder.build());
      // An invoice that fails here was not issued, so the next
      // one can take its place.
      signed.validateForIssuance(position);
      this.last = {
        counter: position.invoiceCounter,
        hash: signed.invoiceHash,
      };
      return {
        invoiceHash: signed.invoiceHash,
        qrCode: signed.qrCode, // Text to draw as the receipt's QR code.
        payable: signed.totals().payableAmount,
        xml: signed.xml, // Report this to ZATCA within 24 hours.
      };
    } catch (error) {
      if (error instanceof IssuanceValidationError) {
        throw new UnprocessableEntityException(
          error.findings.map(({ code, message }) => `${code}: ${message}`),
        );
      }
      if (error instanceof FatooraError) {
        const { code, message, details } = error;
        throw new UnprocessableEntityException({ code, message, details });
      }
      throw error;
    }
  }
}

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

Save this as `server.mjs` ([download](https://docs.fatoority.com/assets/examples/sdk/typescript/express.mjs)):

```js
// An Express service that issues signed ZATCA simplified invoices.
import express from 'express';
import { randomUUID } from 'node:crypto';
import { readFileSync } from 'node:fs';
import {
  Address, ChainPosition, FatooraError, InvoiceBuilder, InvoiceSigner,
  InvoiceSubType, InvoiceTypeKind, PaymentMeans, VatCategory,
} from 'fatoority';

// Load the certificate and key once, not per request.
const signer = InvoiceSigner.fromPem(
  readFileSync('certificate.pem', 'utf8'),
  readFileSync('private-key.pem', 'utf8'),
);

// The counter and hash of the last invoice of this device. Keep them in your
// database and update them in the same transaction that stores the invoice.
let last = null;

function issue({ invoiceId, lines }) {
  const position = last
    ? ChainPosition.after(last.counter, last.hash)
    : ChainPosition.first();
  const builder = InvoiceBuilder.create(
    InvoiceTypeKind.Tax, InvoiceSubType.Simplified,
  );
  builder.setId(invoiceId);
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
  builder.addPaymentMeans(PaymentMeans.create('10'));
  for (const line of lines) {
    builder.addLineItem(
      line.description, line.quantity, 'PCE',
      line.unitPrice, '15', VatCategory.Standard,
    );
  }
  const signed = signer.sign(builder.build());
  // An invoice that fails here was not issued, so the next
  // one can take its place.
  signed.validateForIssuance(position);
  last = { counter: position.invoiceCounter, hash: signed.invoiceHash };
  return {
    invoiceHash: signed.invoiceHash,
    qrCode: signed.qrCode, // Text to draw as the receipt's QR code.
    payable: signed.totals().payableAmount,
    xml: signed.xml, // Report this to ZATCA within 24 hours.
  };
}

const app = express();
app.use(express.json());
app.post('/invoices', (request, response) => {
  try {
    response.json(issue(request.body));
  } catch (error) {
    if (!(error instanceof FatooraError)) throw error;
    response.status(422).json({ code: error.code, message: error.message });
  }
});
app.listen(3000);

```

Put the [two practice files](https://docs.fatoority.com/javascript/#set-up-a-project) next to it, and start the server. It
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

- [Report the invoice](https://docs.fatoority.com/javascript/guides/api/)
- [Show the QR code](https://docs.fatoority.com/javascript/guides/qr/)
- [Go live](https://docs.fatoority.com/javascript/guides/go-live/)
