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
