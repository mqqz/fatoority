// An Express service that issues signed ZATCA simplified invoices.
import express from 'express';
import { randomUUID } from 'node:crypto';
import { readFileSync } from 'node:fs';
import {
  Address, FatooraError, InvoiceBuilder, InvoiceSigner, InvoiceSubType, InvoiceTypeKind,
  PaymentMeans, VatCategory, Xml,
} from 'fatoority';

// Load the certificate and key once, not per request.
const signer = InvoiceSigner.fromPem(
  readFileSync('certificate.pem', 'utf8'), readFileSync('private-key.pem', 'utf8'),
);

// The counter and previous hash form a chain per device. Keep them in your
// database and update them in the same transaction that stores the invoice.
let counter = 0n;
let previousHash = 'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==';

function issue({ invoiceId, lines }) {
  const builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
  builder.setId(invoiceId);
  builder.setUuid(randomUUID());
  builder.setIssueDatetime(new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'));
  builder.setCurrency('SAR');
  builder.setInvoiceCounter(counter + 1n);
  builder.setPreviousInvoiceHash(previousHash);
  builder.setVatCategory(VatCategory.Standard);
  builder.setSeller(
    'Example Store',
    Address.create('SA', 'Riyadh', 'King Fahd Road', '1234', '12222', null, '5678', 'Olaya'),
    '399999999900003', '7003339333', 'CRN',
  );
  builder.addPaymentMeans(PaymentMeans.create('10', null));
  for (const line of lines) {
    builder.addLineItem(line.description, line.quantity, 'PCE', line.unitPrice, '15', VatCategory.Standard);
  }
  const signed = signer.sign(builder.build());
  const xml = signed.xml;
  if (!Xml.validateZatca(xml, { previousInvoiceHash: previousHash }).isValid) {
    throw new Error('Local ZATCA validation failed');
  }
  counter += 1n;
  previousHash = signed.invoiceHash;
  return { invoiceHash: previousHash, qrCode: signed.qrCode, payable: signed.totals().payableAmount, xml };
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
