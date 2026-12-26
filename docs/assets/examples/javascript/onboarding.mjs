import { ClearanceMode, InvoiceSigner } from 'fatoority';

// --8<-- [start:onboard]
export async function onboard(client, csr, key, otp, samples) {
  const compliance = await client.requestComplianceCsid(csr, otp);
  const signer = InvoiceSigner.create(compliance.certificate(), key);
  for (const sample of samples) {
    const response = await client.checkInvoiceCompliance(signer.sign(sample), compliance);
    response.ensureAccepted();
  }
  return client.requestProductionCsid(compliance);
}
// --8<-- [end:onboard]

// --8<-- [start:signer]
// Signs real invoices with the certificate in the final credentials.
export function createSigner(credentials, key) {
  const certificate = credentials.certificate();
  console.log(`Renew before ${certificate.notAfter}`);
  return InvoiceSigner.create(certificate, key);
}
// --8<-- [end:signer]

// --8<-- [start:clear]
// Returns the cleared XML, which is the invoice to give the buyer.
// Throws if ZATCA did not accept the invoice, or did not return it.
export async function clear(client, invoice, credentials) {
  const response = await client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, 'en');
  return response.matchClearedInvoice(invoice).xml;
}
// --8<-- [end:clear]
