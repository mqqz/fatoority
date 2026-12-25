// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
import { readFileSync, writeFileSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import {
  Address, FatooraError, InvoiceBuilder, InvoiceSigner, InvoiceSubType, InvoiceTypeKind,
  PaymentMeans, VatCategory, Xml,
} from 'fatoority';

// Hash of the previous invoice from this device. A device's first invoice uses
// this fixed value; afterwards, store each invoice hash and pass it to the next.
const PREVIOUS_HASH = 'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==';

function main(): void {
  // 1. Build the invoice. Totals and VAT are calculated for you.
  const builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
  builder.setId('INV-1001');
  builder.setUuid(randomUUID());
  builder.setIssueDatetime(new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'));
  builder.setCurrency('SAR');
  builder.setInvoiceCounter(1n);
  builder.setPreviousInvoiceHash(PREVIOUS_HASH);
  builder.setVatCategory(VatCategory.Standard);
  builder.setSeller(
    'Example Store',
    Address.create('SA', 'Riyadh', 'King Fahd Road', '1234', '12222', null, '5678', 'Olaya'),
    '399999999900003', '7003339333', 'CRN',
  );
  builder.addPaymentMeans(PaymentMeans.create('10', null)); // 10 = cash
  // Amounts are exact decimal strings, never numbers.
  builder.addLineItem('Notebook', '2', 'PCE', '50', '15', VatCategory.Standard);
  const invoice = builder.build();
  const totals = invoice.totals();
  console.log(`Net: ${totals.lineExtension} SAR, VAT: ${totals.taxAmount} SAR, payable: ${totals.payableAmount} SAR`);

  // 2. Sign it. This adds the cryptographic stamp, the invoice hash and the QR code.
  const signer = InvoiceSigner.fromPem(
    readFileSync('certificate.pem', 'utf8'), readFileSync('private-key.pem', 'utf8'),
  );
  const signed = signer.sign(invoice);
  const signedXml: string = signed.xml;
  console.log('Invoice hash:', signed.invoiceHash);
  console.log('QR payload:', signed.qrCode.slice(0, 32) + '...');

  // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR and hash chain.
  const report = Xml.validateZatca(signedXml, { previousInvoiceHash: PREVIOUS_HASH });
  for (const stage of report.stages) {
    for (const finding of stage.findings) {
      console.log(`${finding.severity}: ${finding.code} ${finding.message}`);
    }
  }
  if (!report.isValid) throw new Error('Local ZATCA validation failed; nothing was saved');
  console.log('Local ZATCA validation: passed');

  writeFileSync('signed.xml', signedXml);
  console.log('Saved signed.xml');
}

try {
  main();
} catch (error) {
  if (error instanceof FatooraError) {
    console.error(`${error.name} (code ${error.code}): ${error.message}`);
    process.exitCode = 1;
  } else {
    throw error;
  }
}
