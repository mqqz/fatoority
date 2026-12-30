import { readFileSync, writeFileSync } from 'node:fs';
import { InvoiceSigner } from 'fatoority';

const signer = InvoiceSigner.fromPem(
  readFileSync('certificate.pem', 'utf8'),
  readFileSync('private-key.pem', 'utf8'),
);
const signed = signer.signXml(readFileSync('invoice.xml', 'utf8'));
writeFileSync('signed.xml', signed);
console.log('Saved signed.xml');
