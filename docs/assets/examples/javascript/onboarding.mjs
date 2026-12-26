import { ClearanceMode } from 'fatoority';

// --8<-- [start:onboard]
export async function onboard(client, csr, otp, samples) {
  const compliance = await client.requestComplianceCsid(csr, otp);
  for (const invoice of samples) {
    const response = await client.checkInvoiceCompliance(invoice, compliance);
    response.ensureAccepted();
  }
  return client.requestProductionCsid(compliance);
}
// --8<-- [end:onboard]

// --8<-- [start:clear]
// Returns the cleared XML, which is the invoice to give the buyer.
export async function clear(client, invoice, credentials) {
  const response = await client.clearStandardInvoice(invoice, credentials, ClearanceMode.Enabled, 'en');
  response.ensureAccepted();
  return response.clearedInvoiceXml ?? invoice.xml;
}
// --8<-- [end:clear]
