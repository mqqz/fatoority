import { ClearanceDisabledError, ClearanceMode, InvoiceSigner } from 'fatoority';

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
// Null means that ZATCA accepted the invoice, but did not return it. Look for the cleared
// invoice in an earlier response. Do not give the buyer the XML you sent.
// Any other problem throws.
export async function clear(client, invoice, credentials) {
  const response = await client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, 'en');
  response.ensureAccepted();
  if (response.clearedInvoiceBase64 === null) return null;
  return response.matchClearedInvoice(invoice).xml;
}
// --8<-- [end:clear]

// --8<-- [start:clear-or-report]
// Clears a standard invoice, or reports the same one if ZATCA says that clearance is disabled.
export async function clearOrReport(client, invoice, credentials) {
  let response;
  try {
    response = await client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled);
  } catch (error) {
    if (!(error instanceof ClearanceDisabledError)) throw error;
    response = await client.reportStandardInvoice(invoice, credentials);
  }
  response.ensureAccepted();
  return response;
}
// --8<-- [end:clear-or-report]
