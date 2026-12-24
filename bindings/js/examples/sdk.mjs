// --8<-- [start:csr]
import { CsrProperties, Environment, SigningKey } from 'fatoority';

export function generateCsr(propertiesText) {
  const key = SigningKey.generate();
  const csr = CsrProperties.fromStr(propertiesText).build(key, Environment.NonProduction);
  return { csrPem: csr.toPem(), keyPem: key.toPem() };
}
// --8<-- [end:csr]

// --8<-- [start:signing]
import { InvoiceSigner } from 'fatoority';

export function signInvoice(xml, certificatePem, keyPem) {
  return InvoiceSigner.fromPem(certificatePem, keyPem).signXml(xml);
}
// --8<-- [end:signing]

// --8<-- [start:external-signing]
import * as fatoority from 'fatoority';

// `kmsSign` signs the 32-byte prehash as-is (no hashing) and resolves to a DER signature,
// for example AWS KMS `Sign` with MessageType "DIGEST" and an ECC_SECG_P256K1 key.
export async function signWithExternalKey(xml, certificatePem, kmsSign) {
  const certificate = fatoority.Certificate.fromPem(certificatePem);
  const pending = fatoority.Xml.beginSigning(xml, certificate);
  const signature = await kmsSign(pending.prehash());
  return pending.finishDer(signature);
}
// --8<-- [end:external-signing]

// --8<-- [start:validation]
import { Xml } from 'fatoority';

export function validateInvoice(xml, previousHash, evaluatedAt) {
  return Xml.validateZatca(xml, {
    previousInvoiceHash: previousHash,
    evaluatedAt, // Omit to use the JavaScript host clock.
  });
}
// The report is plain data: check report.isValid before accepting an invoice,
// and read report.stages[i].findings for severity, layer, code and location.
// --8<-- [end:validation]

// --8<-- [start:api]
import { ClearanceMode, Config as ApiConfig, ProductionCsid, Environment as ApiEnvironment, SignedInvoice, ZatcaClient } from 'fatoority';

export async function reportInvoice(signedXml, token, secret, { signal, fetch: transport = globalThis.fetch } = {}) {
  const client = new ZatcaClient(ApiConfig.create(ApiEnvironment.Production), { fetch: transport });
  const credentials = ProductionCsid.create(ApiEnvironment.Production, null, token, secret);
  const invoice = SignedInvoice.fromXml(signedXml);
  const response = await client.reportSimplifiedInvoice(invoice, credentials, ClearanceMode.Disabled, 'en', { signal });
  response.ensureAccepted();
  return response;
}
// --8<-- [end:api]
