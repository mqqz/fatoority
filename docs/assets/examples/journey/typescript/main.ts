import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
import {
  Address, ChainPosition, ClearanceMode, Config, Environment, FatooraError, InvoiceBuilder,
  InvoiceSigner, InvoiceSubType, InvoiceTypeKind, IssuanceValidationError, PaymentMeans,
  ProductionCsid, VatCategory, ZatcaClient, type SignedInvoice, type ValidationResponse,
  type ValidationMessage,
} from 'fatoority';

const ENVIRONMENT = Environment.NonProduction; // Integration Sandbox only.
interface Input {
  invoice_id: string;
  last_invoice: { counter: string; hash: string } | null;
  seller: { name: string; vat_id: string; crn: string; city: string; street: string;
    building_number: string; postal_code: string; additional_number: string; district: string };
}
function required(name: string): string {
  const value = process.env[name]?.trim();
  if (!value) throw new Error(`Set ${name} first`);
  return value;
}
function saveJson(path: string, value: unknown): void {
  writeFileSync(path, JSON.stringify(value, null, 2) + '\n');
}
function messages(count: number, get: (index: number) => ValidationMessage) {
  return Array.from({ length: count }, (_, index) => {
    const item = get(index);
    return { code: item.code, message: item.message };
  });
}
export function handleResponse(response: ValidationResponse, output: string): void {
  const results = response.validationResults();
  const summary = {
    http_status: response.httpStatus, outcome: response.outcome.value,
    reporting_status: response.reportingStatusRaw,
    validation_status: results.statusRaw,
    info: messages(results.infoLen, i => results.infoMessage(i)),
    warnings: messages(results.warningLen, i => results.warningMessage(i)),
    errors: messages(results.errorLen, i => results.errorMessage(i)),
  };
  saveJson(`${output}/response.json`, summary);
  console.log(JSON.stringify(summary, null, 2));
  response.ensureAccepted(); // A successful HTTP status alone is insufficient; throws ApiError.
  console.log('Sandbox reporting accepted. Keep any warnings in response.json.');
}

/** Check the invoice strictly and keep the report, or every finding if a check fails. */
function validate(signed: SignedInvoice, position: ChainPosition, output: string): void {
  try {
    const validated = signed.validateForIssuance(position);
    saveJson(`${output}/validation.json`, validated.report());
    for (const warning of validated.warnings()) console.log(`Warning ${warning.code}: ${warning.message}`);
  } catch (error) {
    if (error instanceof IssuanceValidationError) {
      saveJson(`${output}/validation.json`, error.details);
      for (const finding of error.findings) console.log(`${finding.severity} ${finding.code}: ${finding.message}`);
    }
    throw error;
  }
}

export async function run(inputPath: string, submit: boolean, transport?: typeof fetch): Promise<void> {
  const certificate = readFileSync(required('ZATCA_CERT_PATH'), 'utf8');
  const key = readFileSync(required('ZATCA_KEY_PATH'), 'utf8');
  const token = submit ? required('ZATCA_TOKEN') : '';
  const secret = submit ? required('ZATCA_SECRET') : '';
  const data: Input = JSON.parse(readFileSync(inputPath, 'utf8'));
  const seller = data.seller;
  const uuid = randomUUID();
  const output = `runs/${uuid}`;
  mkdirSync('runs', { recursive: true });
  mkdirSync(output); // A new directory preserves earlier attempts.
  console.log(`Artifacts: ${output}`);
  const state: Record<string, unknown> = {
    uuid, invoice_id: data.invoice_id, stage: 'create', submitted: false,
  };
  saveJson(`${output}/state.json`, state);
  try {
    const last = data.last_invoice; // null: there is none.
    if (last === undefined) throw new Error('Missing input field: last_invoice');
    const position = last === null ? ChainPosition.first() : ChainPosition.after(BigInt(last.counter), last.hash);
    state.invoice_counter = String(position.invoiceCounter);
    const builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified, null, null, null, null);
    builder.setId(data.invoice_id);
    builder.setUuid(uuid);
    builder.setIssueDatetime(new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'));
    builder.setCurrency('SAR');
    builder.setChainPosition(position);
    builder.addPaymentMeans(PaymentMeans.create('10', null));
    builder.setVatCategory(VatCategory.Standard);
    const address = Address.create('SA', seller.city, seller.street, seller.building_number,
      seller.postal_code, null, seller.additional_number, seller.district);
    builder.setSeller(seller.name, address, seller.vat_id, seller.crn, 'CRN');
    builder.addLineItem('دفتر', '2', 'PCE', '50', '15', VatCategory.Standard);
    const invoice = builder.build();
    writeFileSync(`${output}/invoice.xml`, invoice.xml);
    console.log('Created: SAR 100 net + SAR 15 VAT = SAR 115 payable');
    state.stage = 'sign';
    const signed = InvoiceSigner.fromPem(certificate, key).sign(invoice);
    writeFileSync(`${output}/signed.xml`, signed.xml);
    state.invoice_hash = signed.invoiceHash;
    state.stage = 'validate';
    validate(signed, position, output);
    console.log('Local validation passed; inspect validation.json for warnings');
    if (!submit) {
      state.stage = 'local_only';
      console.log('Local run complete. No reporting request sent. Use --submit with sandbox credentials.');
      return;
    }
    state.stage = 'report';
    state.submitted = true; // Attempted; a failed connection can leave the outcome unknown.
    saveJson(`${output}/state.json`, state);
    const client = new ZatcaClient(Config.create(ENVIRONMENT), transport ? { fetch: transport } : {});
    const credentials = ProductionCsid.create(ENVIRONMENT, null, token, secret);
    const response = await client.reportSimplifiedInvoice(signed, credentials, ClearanceMode.Disabled, 'en');
    handleResponse(response, output);
    state.stage = 'accepted';
  } catch (error) {
    state.error_type = error instanceof Error ? error.name : 'UnknownError';
    if (error instanceof FatooraError) {
      saveJson(`${output}/error.json`, { code: error.code, kind: error.kind, message: error.message, details: error.details });
    }
    throw error;
  } finally {
    saveJson(`${output}/state.json`, state);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const args = process.argv.slice(2);
  let input = 'input.json';
  let submit = false;
  let valid = true;
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--submit') submit = true;
    else if (args[i] === '--input' && args[i + 1]) input = args[++i];
    else valid = false;
  }
  if (!valid) {
    console.error('Usage: npm start -- [--input input.json] [--submit]');
    process.exitCode = 1;
  } else {
    run(input, submit).catch(error => {
      console.error(`Stopped: ${error instanceof Error ? error.message : String(error)}`);
      console.error('No automatic retry. Inspect saved artifacts before another run.');
      process.exitCode = 1;
    });
  }
}
