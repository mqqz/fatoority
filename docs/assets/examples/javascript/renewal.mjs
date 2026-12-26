// --8<-- [start:renew]
/** Returns the new credentials. Keep using `current` until then. */
export async function renew(client, current, csr, otp, signSamples) {
  const outcome = await client.renewCsid(current, csr, otp);
  if (outcome.kind === 'Renewed') return outcome.credentials;

  const compliance = outcome.credentials;
  for (const invoice of await signSamples(compliance)) {
    const response = await client.checkInvoiceCompliance(invoice, compliance);
    response.ensureAccepted();
  }
  return client.requestProductionCsid(compliance);
}
// --8<-- [end:renew]
