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
