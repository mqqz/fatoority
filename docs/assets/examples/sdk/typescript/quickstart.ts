// Build, sign and validate a ZATCA Phase 2 simplified invoice, offline.
import { readFileSync, writeFileSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import {
  Address, ChainPosition, FatooraError, InvoiceBuilder, InvoiceSigner, InvoiceSubType,
  InvoiceTypeKind, IssuanceValidationError, PaymentMeans, VatCategory,
} from 'fatoority';

function main(): void {
  // The place of this invoice in the chain of the device. After the first one, store the
  // counter and hash of each invoice, and use ChainPosition.after(counter, hash).
  const position = ChainPosition.first();

  // 1. Build the invoice. Totals and VAT are calculated for you.
  const builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
  builder.setId('INV-1001');
  builder.setUuid(randomUUID());
  builder.setIssueDatetime(new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'));
  builder.setCurrency('SAR');
  builder.setChainPosition(position);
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
  console.log('Invoice hash:', signed.invoiceHash);
  console.log('QR payload:', signed.qrCode.slice(0, 32) + '...');

  // 3. Validate locally: UBL schema, ZATCA business rules, signature, QR, hash chain and
  // certificate. It throws if a check fails.
  const validated = signed.validateForIssuance(position);
  for (const warning of validated.warnings()) console.log(`Warning: ${warning.code} ${warning.message}`);
  console.log('Local ZATCA validation: passed');

  writeFileSync('signed.xml', validated.invoice().xml);
  console.log('Saved signed.xml');
}

try {
  main();
} catch (error) {
  if (error instanceof IssuanceValidationError) {
    for (const finding of error.findings) console.error(`${finding.severity}: ${finding.code} ${finding.message}`);
    console.error('Local ZATCA validation failed; nothing was saved');
    process.exitCode = 1;
  } else if (error instanceof FatooraError) {
    console.error(`${error.name} (code ${error.code}): ${error.message}`);
    process.exitCode = 1;
  } else {
    throw error;
  }
}
