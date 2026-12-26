// A NestJS provider that issues signed ZATCA simplified invoices.
import { Injectable, OnModuleInit, UnprocessableEntityException } from '@nestjs/common';
import { readFileSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import type { InvoiceSigner } from 'fatoority';

export interface SaleLine { description: string; quantity: string; unitPrice: string }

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
      readFileSync('certificate.pem', 'utf8'), readFileSync('private-key.pem', 'utf8'),
    );
  }

  // The counter and previous hash form a chain per device. Keep them in your
  // database and update them in the same transaction that stores the invoice.
  private counter = 0n;
  private previousHash = 'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==';

  issue(invoiceId: string, lines: SaleLine[]) {
    const {
      Address, FatooraError, InvoiceBuilder, InvoiceSubType, InvoiceTypeKind, PaymentMeans,
      VatCategory, Xml,
    } = this.sdk;
    try {
      const builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
      builder.setId(invoiceId);
      builder.setUuid(randomUUID());
      builder.setIssueDatetime(new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'));
      builder.setCurrency('SAR');
      builder.setInvoiceCounter(this.counter + 1n);
      builder.setPreviousInvoiceHash(this.previousHash);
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
      const signed = this.signer.sign(builder.build());
      const xml = signed.xml;
      const report = Xml.validateZatca(xml, { previousInvoiceHash: this.previousHash });
      if (!report.isValid) {
        const errors = report.stages.flatMap(stage => stage.findings)
          .filter(finding => finding.severity === 'Error')
          .map(finding => `${finding.code}: ${finding.message}`);
        throw new UnprocessableEntityException(errors);
      }
      this.counter += 1n;
      this.previousHash = signed.invoiceHash;
      return {
        invoiceHash: signed.invoiceHash,
        qrCode: signed.qrCode, // Render this base64 text as the receipt's QR code.
        payable: signed.totals().payableAmount,
        xml,                   // Report this to ZATCA within 24 hours.
      };
    } catch (error) {
      if (error instanceof FatooraError) {
        throw new UnprocessableEntityException({ code: error.code, message: error.message, details: error.details });
      }
      throw error;
    }
  }
}
