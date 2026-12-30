import {
  Certificate, PublicKey, Xml as SigningXml, type PendingXmlSignature,
  Address, Adjustment, ApiError, ClearanceDisabledError, ChainPosition, Config, Environment, FatooraError, InvalidInputError, InvoiceBuilder,
  InvoiceSubType, InvoiceTypeKind, IssuanceValidationError, LineItemBuilder, LocallyValidatedInvoice, VatCategory, CsrProperties, PaymentMeans, ReportingStatus, Severity, NetworkError, ErrorKind,
  ZatcaClient, ComplianceCsid, SigningKey, Xml, sendPrepared, InvoiceOperation, ValidationResponse, decodeRenewalResponse,
  HttpResponse, type Csr, type EnvironmentValue, type ProductionCsid, type RenewalOutcome, type SeverityValue, type SignedInvoice,
  type IssuanceOutcomeValue, type IssuanceReport, type ZatcaFinding, type ZatcaStageReport, type ZatcaValidationReport,
} from 'fatoority';
// @ts-expect-error only in `fatoority/raw`: this module takes options instead
import type { ZatcaClientBuilder } from 'fatoority';
import { ZatcaClient as RawClient, Config as RawConfig } from 'fatoority/raw';

const config = Config.create(Environment.NonProduction);
const rawConfig: Config = RawConfig.create(Environment.NonProduction); // raw instances are root instances
const credentials = ComplianceCsid.create(Environment.NonProduction, '1', 'token', 'secret');
const client = new ZatcaClient(config, {fetch});
new ZatcaClient(config, {endpoint: 'http://localhost:8080', timeoutMs: 30_000, maxResponseBytes: 1024});
// @ts-expect-error fetch cannot limit the time to connect
new ZatcaClient(config, {connectTimeoutMs: 5_000});
const response: Promise<ProductionCsid> = client.requestProductionCsid(credentials, {signal: new AbortController().signal});
const prepared = RawClient.create(rawConfig).prepareRequestProductionCsid(credentials);
const sent: Promise<ProductionCsid> = sendPrepared(prepared);
declare const invoice: SignedInvoice, production: ProductionCsid;
const reported: Promise<ValidationResponse> = client.reportSimplifiedInvoice(invoice, production);
const cleared: Promise<ValidationResponse> = client.clearStandardInvoice(invoice, production);
const reportedStandard: Promise<ValidationResponse> = client.reportStandardInvoice(invoice, production, 'ar');
const disabledError: ApiError = new ClearanceDisabledError('disabled');
// @ts-expect-error the call decides the Clearance-Status header
client.clearStandardInvoice(invoice, production, true);
const rehearsal = new ZatcaClient(config, { disableSandboxClearance: true });
// @ts-expect-error compliance credentials cannot report invoices
client.reportSimplifiedInvoice(invoice, credentials);
// @ts-expect-error nor can production credentials check compliance
client.checkInvoiceCompliance(invoice, production);
declare const renewalCsr: Csr;
const evidence: HttpResponse = await client.send(client.prepareReportSimplifiedInvoice(invoice, production));
const [kept, wait]: [Uint8Array, number | null] = [evidence.body, evidence.retryAfterMs];
const decoded: ValidationResponse = client.prepareCheckInvoiceCompliance(invoice, credentials).decodeResponse(evidence);
const decodedRenewal: RenewalOutcome = client.prepareRenewCsid(production, renewalCsr, '123456').decodeResponse(evidence);
// Deprecated, for code of 0.8.
const renewalFromStatus: RenewalOutcome = client.prepareRenewCsid(production, renewalCsr, '123456').decode(evidence.status, evidence.body);
// @ts-expect-error for the package itself: `send` checks this
RawClient.create(rawConfig).ensureEndpoint('https://gateway.example');
const own: HttpResponse = new HttpResponse(429, new Headers(), new Uint8Array());
new HttpResponse(429, { 'Retry-After': '120' }, new Uint8Array());
// The shape of `IncomingHttpHeaders` in `node:http`, and with the status in `node:http2`.
interface IncomingHeaders { [name: string]: string | string[] | undefined; 'retry-after'?: string; 'set-cookie'?: string[] }
declare const nodeHeaders: IncomingHeaders;
declare const http2Headers: IncomingHeaders & { ':status'?: number };
new HttpResponse(429, nodeHeaders, new Uint8Array());
new HttpResponse(429, http2Headers, new Uint8Array());
const storedAnswer: ValidationResponse = ValidationResponse.decodeResponse(
  InvoiceOperation.Reporting, new HttpResponse(200, {}, new Uint8Array(), { isComplete: false }));
// @ts-expect-error SQLite has 0 and 1, which are no booleans
new HttpResponse(200, {}, new Uint8Array(), { isComplete: 0 });
// @ts-expect-error a response needs its headers and body
new HttpResponse(429);
// @ts-expect-error a status and body alone go to `decode`
client.prepareRequestProductionCsid(credentials).decodeResponse({status: 200, body: new Uint8Array()});
const renewal: RenewalOutcome = await client.renewCsid(production, renewalCsr, '123456');
const sentRenewal: Promise<RenewalOutcome> = sendPrepared(RawClient.create(rawConfig).prepareRenewCsid(production, renewalCsr, '123456', null));
// @ts-expect-error a renewal may still need compliance checks
client.reportSimplifiedInvoice(invoice, renewal.credentials);
if (renewal.kind === 'Renewed') client.reportSimplifiedInvoice(invoice, renewal.credentials);
else client.checkInvoiceCompliance(invoice, renewal.credentials);
const storedRenewal: RenewalOutcome = decodeRenewalResponse(Environment.Simulation, evidence);
const storedCredentials: ComplianceCsid = ComplianceCsid.decodeResponse(Environment.Simulation, evidence);
// @ts-expect-error a status and body do not say if the body is complete
decodeRenewalResponse(Environment.Simulation, 200, new Uint8Array());
const stored: ValidationResponse = ValidationResponse.decodeResponse(InvoiceOperation.Reporting, evidence);
// @ts-expect-error ZATCA can accept an invoice without returning it
stored.matchClearedInvoice(invoice).xml;
const clearedXml: string = stored.matchClearedInvoice(invoice)?.xml ?? '';
// @ts-expect-error the submitted invoice, not its XML
stored.matchClearedInvoice(clearedXml);
// @ts-expect-error an environment is not an operation
ValidationResponse.decodeResponse(Environment.Simulation, evidence);
// @ts-expect-error enums are not interchangeable
Config.create(VatCategory.Standard);
// @ts-expect-error a class without public members accepts only its instances
CsrProperties.fromStr('').beginSigning('public key', Environment.Production);

const builder: InvoiceBuilder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified);
builder.setIssueDatetime(new Date());
builder.setIssueDatetime('2026-01-01T09:00:00Z');
// @ts-expect-error A number is not a time.
builder.setIssueDatetime(0);
builder.addPaymentMeans(PaymentMeans.create('10', null));
builder.setSeller('Seller', Address.create('SA', 'Riyadh', 'Street', '1234', '12222', null, null, null), '301121971500003', null, null);
const position: ChainPosition = ChainPosition.after(41n, 'hash');
const nextCounter: bigint = position.invoiceCounter;
builder.setChainPosition(ChainPosition.afterInvoice(invoice));
invoice.ensureChainPosition(position);
const validated: LocallyValidatedInvoice = invoice.validateForIssuance(position, { evaluatedAt: new Date() });
client.reportSimplifiedInvoice(validated.invoice(), renewal.credentials as ProductionCsid);
const validatedReport: IssuanceReport = validated.report();
const validatedOutcome: IssuanceOutcomeValue = validatedReport.outcome;
const validatedProfile: ZatcaValidationReport = validatedReport.profileReport;
// @ts-expect-error the verdict is the outcome: validity belongs to the profile report
validatedReport.isValid;
const warningCodes: string[] = validated.warnings().map(warning => warning.code);
try { invoice.validateForIssuance(position); } catch (error) {
  if (error instanceof IssuanceValidationError) {
    const findings: readonly ZatcaFinding[] = error.findings;
    const problems: string[] = findings.filter(finding => finding.severity === 'Error').map(finding => finding.code);
    const failedReport: IssuanceReport = error.report;
    const additional: readonly ZatcaFinding[] = failedReport.additionalFindings;
  }
}
// @ts-expect-error the position is required
invoice.validateForIssuance();
// @ts-expect-error a validated invoice only comes from the check
new LocallyValidatedInvoice(validatedReport);
// @ts-expect-error counters are bigint, as in setInvoiceCounter
ChainPosition.after(41, 'hash');
const line = LineItemBuilder.create();
const rebate: Adjustment = Adjustment.percentOf('250', '10').suppliedAmount('25');
const percentage: string | null = rebate.percentage; // value getters are properties
const amount: string = rebate.value; // decimal amounts are strings
// @ts-expect-error 0.5 getter calls are a compile error
rebate.value();
const city: string = Address.create('SA', 'Riyadh', 'Street', '1234', '12222', null, null, null).city;
const district: string | null = Address.create('SA', 'Riyadh', 'Street', '1234', '12222', null, null, 'Olaya').district;
const environmentProperty: Environment = rawConfig.env;
// @ts-expect-error properties are read-only
rawConfig.env = Environment.Production;
// @ts-expect-error the 0.5 names were removed in 0.7
Adjustment.percentage('250', '10');
// @ts-expect-error the 0.5 names were removed in 0.7
rebate.withSuppliedAmount('25');
// @ts-expect-error `new_` was removed in 0.7
Config.new_(Environment.NonProduction);
line.addAllowance(rebate);
// @ts-expect-error generated constructors are not public
new Config();
// Every exported class that `new` accepts. All others say at run time which factory to use.
type Constructible<Module> = {
  [Name in keyof Module]: Module[Name] extends abstract new (...args: never) => unknown ? Name : never
}[keyof Module];
type Same<A, B> = [A, B] extends [B, A] ? true : false;
type Enums = 'AdjustmentKind' | 'ClearanceStatus' | 'Environment' | 'InvoiceFlag' | 'InvoiceOperation' | 'InvoiceOutcome'
  | 'InvoiceSubType' | 'InvoiceTypeKind' | 'IssuanceOutcome' | 'MessageType' | 'ReportingStatus' | 'Severity' | 'ValidationLayer'
  | 'ValidationLocationKind' | 'ValidationStatus' | 'VatCategory' | 'ZatcaStage' | 'ZatcaStageStatus';
type Errors = 'ApiError' | 'ClearanceDisabledError' | 'ClearedInvoiceError' | 'CryptoError' | 'FatooraError' | 'InternalError'
  | 'InvalidInputError' | 'IoError' | 'IssuanceValidationError' | 'NetworkError' | 'ParseError' | 'UnauthorizedError'
  | 'ValidationError' | 'XmlError';
const rootConstructors: Same<Constructible<typeof import('fatoority')>, Enums | Errors | 'HttpResponse' | 'ZatcaClient'> = true;
const rawConstructors: Same<Constructible<typeof import('fatoority/raw')>, Enums | 'HttpResponse'> = true;
const der: Uint8Array = SigningKey.generate().toDer().toUint8Array(); // binary data is a Uint8Array copy
SigningKey.fromDer(der);
SigningKey.fromDer([...der]);
const body: Uint8Array = prepared.body().toUint8Array();
// @ts-expect-error `asSlice()` was renamed to `toUint8Array()` in 0.7
prepared.body().asSlice();

const report: ZatcaValidationReport = Xml.validateZatca('<Invoice/>', {previousInvoiceHash: 'hash', evaluatedAt: new Date()});
const legacy: ZatcaValidationReport = Xml.validateZatca('<Invoice/>', '{"evaluated_at":"2025-01-01T00:00:00Z"}');
const valid: boolean = report.isValid;
const stages: readonly ZatcaStageReport[] = report.stages;
const errors: ZatcaFinding[] = stages.flatMap(stage => stage.findings).filter(finding => finding.severity === 'Error');
for (const finding of errors) {
  const location = finding.location;
  if (location?.kind === 'Xml') { const line: number | null = location.line; void line; }
  else if (location?.kind === 'Field' || location?.kind === 'XPath') { const path: string | null = location.path; void path; }
}
// @ts-expect-error severities are a closed union
const bogus: SeverityValue = 'Fatal';
const severity: SeverityValue = Severity.Error.value; // `.value` is the union
function vatLabel(category: VatCategory): string {
  const value = category.value;
  switch (value) {
    case 'Exempt': return 'E';
    case 'Standard': return 'S';
    case 'Zero': return 'Z';
    case 'OutOfScope': return 'O';
    default: { const unreachable: never = value; return unreachable; }
  }
}
// @ts-expect-error not a variant name
const typo: boolean = VatCategory.Zero.value === 'Zeros';
const environment: EnvironmentValue = 'Simulation';

try { Config.create(Environment.Production); }
catch (error) {
  if (error instanceof InvalidInputError) { const code: 1 = error.code; void code; }
  if (error instanceof NetworkError) { const kind: 'Network' = error.kind; const network: FatooraError = error; void [kind, network]; }
  if (error instanceof FatooraError && error.kind === ErrorKind.Network) { const kind: ErrorKind = error.kind; void kind; }
  if (error instanceof FatooraError) { const kind: ErrorKind | null = error.kind; const details: Record<string, unknown> = error.details; void [kind, details]; }
}
const crypto: FatooraError = FatooraError.fromCode(5, 'message', { details: {} });

declare const validation: ValidationResponse;
const status: ReportingStatus | null = validation.reportingStatus;
const statusText: string | null = validation.reportingStatusRaw;
const httpStatus: number | null = validation.httpStatus;
const resend: boolean = validation.shouldResendToConfirm || new FatooraError('mine').shouldResendToConfirm;
const results = validation.validationResults(); // native owners stay methods
const xml: string = invoice.xml;
const storedHash: string = invoice.invoiceHash;
const computedHash: string = invoice.computeInvoiceHash();
const xmlHash: string = SigningXml.computeInvoiceHash(xml);
void [storedHash, computedHash, xmlHash];
const counter: bigint = invoice.data().invoiceCounter;
const url: string = prepared.url;

declare const certificateDer: Uint8Array;
declare const csrProperties: import('fatoority').CsrProperties;
declare const finalizedInvoice: import('fatoority').FinalizedInvoice;
const certificate = Certificate.fromDer(certificateDer);
const vat: string | null = certificate.vatNumber;
const issuedCertificate: Certificate = credentials.certificate();
const storedCertificate: Certificate = Certificate.fromBinarySecurityToken('token');
const permitsSimplified: boolean = certificate.permitsSimplifiedInvoices;
const certificateKey: PublicKey = certificate.publicKey();
const encodedKey: [Uint8Array, string, Uint8Array] = [
  certificateKey.toSpkiDer().toUint8Array(), certificateKey.toSpkiPem(), certificateKey.toSec1().toUint8Array(),
];
const pendingXml: PendingXmlSignature = SigningXml.beginSigning('<Invoice/>', certificate);
const prehash: Uint8Array = pendingXml.prehash();
const signedXml: string = pendingXml.finishDer(prehash);
const pendingInvoice = finalizedInvoice.beginSigning(certificate);
const signedInvoice: import('fatoority').SignedInvoice = pendingInvoice.finishRaw(new Uint8Array(64));
const csr: import('fatoority').Csr = csrProperties
  .beginSigning(PublicKey.fromSec1(new Uint8Array(65)), Environment.Production)
  .finishDer([0x30]);
// The time comes from the caller, as a Date or as RFC 3339 text.
const pendingAt: import('fatoority').PendingXmlSignature =
  SigningXml.beginSigningAt('<Invoice/>', certificate, '2026-01-01T00:00:00Z');
finalizedInvoice.beginSigningAt(certificate, new Date());
// @ts-expect-error a number is no time
SigningXml.beginSigningAt('<Invoice/>', certificate, 5);

void [vatLabel, typo];
void [vat, permitsSimplified, encodedKey, signedXml, signedInvoice, csr];
void [response, sent, reported, cleared, line, legacy, valid, bogus, severity, environment, crypto,
  percentage, amount, city, district, environmentProperty, status, statusText, httpStatus, resend, results, xml, counter, url];
