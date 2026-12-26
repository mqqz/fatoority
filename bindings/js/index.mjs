import './patch.mjs';
import {
  ClearanceMode, RenewalOutcome as NativeRenewalOutcome,
  ZatcaClientBuilder as NativeClientBuilder, Xml as NativeXml,
} from './generated/index.mjs';
import { NetworkError } from './errors.mjs';
import { httpResponse, renewalOutcome } from './http.mjs';

// Generated classes re-exported unchanged (after patch.mjs). The native
// validation report classes stay in `fatoority/raw`; `Xml`, `ZatcaClient`
// and `RenewalOutcome` are replaced below, and `ZatcaClient` takes the settings
// of `ZatcaClientBuilder`. tests/runtime.test.mjs checks this list stays complete.
export {
  Address, Adjustment, AdjustmentKind, AllowanceCharge, BindingError, Bytes, BytesList,
  Certificate, ChainPosition, ClearanceMode, ClearanceStatus, ClearedInvoice, ComplianceCsid, ComplianceRequest, Config, Csr, CsrProperties,
  Environment, FinalizedInvoice, InvoiceBuilder, InvoiceData, InvoiceFlag, InvoiceLineItem,
  InvoiceNote, InvoiceOperation, InvoiceOutcome, InvoiceRequest, InvoiceSigner, InvoiceSubType, InvoiceTotals,
  InvoiceTypeKind, LineItemBuilder, MessageType, OriginalInvoiceRef, OtherId, Party, PaymentMeans,
  PendingCsrSignature, PendingInvoiceSignature, PendingXmlSignature, ProductionCsid,
  ProductionRequest, PublicKey, RenewalRequest, ReportingStatus, Severity, SignedInvoice, SigningKey,
  TaxExemption, ValidationLayer, ValidationLocationKind, ValidationMessage,
  ValidationResponse, ValidationResults, ValidationStatus, VatBreakdown, VatCategory, VatId,
  ZatcaStage, ZatcaStageStatus,
} from './generated/index.mjs';
export { HttpResponse } from './http.mjs';
export {
  ErrorKind, FatooraError, InvalidInputError, ValidationError, ParseError, ClearedInvoiceError, XmlError, CryptoError,
  IoError, NetworkError, UnauthorizedError, InternalError, ApiError,
} from './errors.mjs';

/** Require a ClearanceMode, as every other binding does; booleans and names are rejected. */
function requireClearanceMode(value) {
  if (value instanceof ClearanceMode) return value;
  throw new TypeError('clearanceMode must be ClearanceMode.Enabled or ClearanceMode.Disabled');
}

// An explicit abort is the caller's decision; a timeout (`timeoutMs` or `AbortSignal.timeout`) is not.
function transientFailure(signal) {
  return !signal.aborted || signal.reason?.name === 'TimeoutError';
}

// The defaults of the core, for `sendPrepared`, which has no client to ask.
// tests/runtime.test.mjs checks that they agree.
const TIMEOUT_MS = 60_000;
const MAX_RESPONSE_BYTES = 16 * 1024 * 1024;

function requireTimeout(value) {
  // `setTimeout` fires at once for a longer time.
  if (Number.isInteger(value) && value > 0 && value <= 0x7fff_ffff) return value;
  throw new RangeError('timeoutMs must be an integer from 1 to 2147483647');
}

function requireLimit(value) {
  if (Number.isInteger(value) && value > 0 && value <= 0xffff_ffff) return value;
  throw new RangeError('maxResponseBytes must be an integer from 1 to 4294967295');
}

/** The parts of a body. Leaving a loop over them early, or an abort, closes the body. */
async function* parts(body, signal) {
  // A custom fetch can return a Node stream, which has no `getReader`.
  if (!body.getReader) {
    signal.addEventListener('abort', () => body.destroy?.(), { once: true });
    return yield* body;
  }
  const reader = body.getReader();
  signal.addEventListener('abort', () => reader.cancel().catch(() => {}), { once: true });
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) return;
      yield value;
    }
  } finally {
    // Nothing waits for this, and a failure does not matter.
    reader.cancel().catch(() => {});
  }
}

/** Read a body into `chunks`, or return `false` as soon as it is larger than `limit`. */
async function readBody(response, limit, signal, chunks) {
  if (!response.body?.getReader && !response.body?.[Symbol.asyncIterator]) {
    // Some fetch implementations cannot stream. Without the announced size, which is
    // the compressed one if there is an encoding, the body can only be checked afterwards.
    const { headers } = response;
    if (!headers?.get('content-encoding') && Number(headers?.get('content-length')) > limit) return false;
    const body = new Uint8Array(await response.arrayBuffer());
    if (body.length > limit) return false;
    chunks.push(body);
    return true;
  }
  // `Content-Length` is not used here: fetch opens a compressed body, and a browser
  // can hide the header that says so.
  let length = 0;
  for await (const chunk of parts(response.body, signal)) {
    length += chunk.length;
    if (length > limit) return false;
    chunks.push(chunk);
  }
  return true;
}

function join(chunks) {
  const body = new Uint8Array(chunks.reduce((length, chunk) => length + chunk.length, 0));
  let offset = 0;
  for (const chunk of chunks) {
    body.set(chunk, offset);
    offset += chunk.length;
  }
  return body;
}

/**
 * One signal for the time limit and the caller's own signal. `race` also ends the wait
 * for a custom fetch that ignores the signal. Call `clear` when the request is done.
 */
function deadline(timeoutMs, callerSignal) {
  const controller = new AbortController();
  const { signal } = controller;
  const aborted = new Promise((_, reject) => {
    signal.addEventListener('abort', () => reject(signal.reason), { once: true });
  });
  aborted.catch(() => {}); // Nothing may be waiting when it aborts.
  const abort = () => controller.abort(callerSignal.reason);
  // Before the timer starts: this throws if the caller passed something else.
  if (callerSignal?.aborted) abort();
  else callerSignal?.addEventListener('abort', abort, { once: true });
  // The error of `AbortSignal.timeout`, whose timer cannot be cleared.
  const timer = setTimeout(() => {
    controller.abort(new DOMException('The operation was aborted due to timeout', 'TimeoutError'));
  }, timeoutMs);
  return {
    signal,
    race: (work) => Promise.race([work, aborted]),
    clear() {
      clearTimeout(timer);
      callerSignal?.removeEventListener('abort', abort);
    },
  };
}

/** Send a prepared request once and return the response, whatever its status is. */
async function exchange(request, { fetch: fetchImpl = globalThis.fetch, signal: callerSignal, timeoutMs = TIMEOUT_MS, maxResponseBytes = MAX_RESPONSE_BYTES } = {}) {
  requireTimeout(timeoutMs);
  const limit = requireLimit(maxResponseBytes);
  // Complete every read of WASM memory before invoking user code or awaiting IO.
  const url = request.url;
  const init = {
    method: request.method, headers: JSON.parse(request.headersJson),
    body: request.body().toUint8Array(), redirect: 'manual',
  };
  const { signal, race, clear } = deadline(timeoutMs, callerSignal);
  let response;
  let unsent = true;
  try {
    try {
      signal.throwIfAborted();
      // From here on nobody knows: fetch does not say whether it was connected.
      unsent = false;
      response = await race(fetchImpl(url, { ...init, signal }));
    } catch (cause) {
      const message = 'ZATCA request failed';
      throw new NetworkError(message, { cause, details: { type: 'network', transient: transientFailure(signal), unsent, diagnostics: [{ message: String(cause?.message ?? cause) }] } });
    }
    const { status } = response;
    if (status === 0) {
      // Trying again gives the same answer.
      const message = 'ZATCA answered with a redirect, and a browser does not show its status';
      throw new NetworkError(message, { details: { type: 'network', transient: false, unsent: false, diagnostics: [{ message }] } });
    }
    // A custom fetch can leave out the headers.
    const headers = new Headers(response.headers ?? undefined);
    const chunks = [];
    let unread = null;
    try {
      if (!await race(readBody(response, limit, signal, chunks))) unread = { limit };
    } catch (cause) {
      const message = 'Could not read ZATCA response';
      unread = { failure: new NetworkError(message, { cause, details: { type: 'api_response_read', http_status: status, transient: transientFailure(signal), unsent: false, message: String(cause?.message ?? cause) } }) };
    }
    return httpResponse(status, headers, join(chunks), unread);
  } finally {
    clear();
  }
}

/** Send an owned prepared request using the caller's fetch implementation. */
export async function sendPrepared(request, options) {
  // Non-2xx statuses must reach Rust; HTTP success is not invoice acceptance.
  return request.decodeResponse(await exchange(request, options));
}

/** Decode the response to a renewal, for example one stored before a restart. */
export function decodeRenewalResponse(environment, status, body) {
  return renewalOutcome(NativeRenewalOutcome.decodeResponse(environment, status, body));
}

/** Async convenience API. Preparation and decoding remain in Rust. */
export class ZatcaClient {
  #native;
  #fetch;
  constructor(config, { fetch: fetchImpl = globalThis.fetch, endpoint, timeoutMs, maxResponseBytes } = {}) {
    const builder = NativeClientBuilder.create(config);
    if (endpoint !== undefined) {
      if (typeof endpoint !== 'string') throw new TypeError('endpoint must be a string');
      builder.setEndpoint(endpoint);
    }
    if (timeoutMs !== undefined) builder.setTimeout(requireTimeout(timeoutMs));
    if (maxResponseBytes !== undefined) builder.setMaxResponseBytes(requireLimit(maxResponseBytes));
    this.#native = builder.build();
    this.#fetch = fetchImpl;
  }
  async requestComplianceCsid(csr, otp, options = {}) {
    return this.#send(this.prepareRequestComplianceCsid(csr, otp), options);
  }
  async requestProductionCsid(credentials, options = {}) {
    return this.#send(this.prepareRequestProductionCsid(credentials), options);
  }
  async renewCsid(credentials, csr, otp, acceptLanguage = null, options = {}) {
    return this.#send(this.prepareRenewCsid(credentials, csr, otp, acceptLanguage), options);
  }
  async checkInvoiceCompliance(invoice, credentials, options = {}) {
    return this.#send(this.prepareCheckInvoiceCompliance(invoice, credentials), options);
  }
  async reportSimplifiedInvoice(invoice, credentials, clearanceMode, acceptLanguage = null, options = {}) {
    return this.#send(this.prepareReportSimplifiedInvoice(invoice, credentials, clearanceMode, acceptLanguage), options);
  }
  async clearStandardInvoice(invoice, credentials, clearanceMode, acceptLanguage = null, options = {}) {
    return this.#send(this.prepareClearStandardInvoice(invoice, credentials, clearanceMode, acceptLanguage), options);
  }
  prepareRequestComplianceCsid(csr, otp) {
    return this.#native.prepareRequestComplianceCsid(csr, otp);
  }
  prepareRequestProductionCsid(credentials) {
    return this.#native.prepareRequestProductionCsid(credentials);
  }
  prepareRenewCsid(credentials, csr, otp, acceptLanguage = null) {
    return this.#native.prepareRenewCsid(credentials, csr, otp, acceptLanguage);
  }
  prepareCheckInvoiceCompliance(invoice, credentials) {
    return this.#native.prepareCheckInvoiceCompliance(invoice, credentials);
  }
  prepareReportSimplifiedInvoice(invoice, credentials, clearanceMode, acceptLanguage = null) {
    return this.#native.prepareReportSimplifiedInvoice(invoice, credentials, requireClearanceMode(clearanceMode), acceptLanguage);
  }
  prepareClearStandardInvoice(invoice, credentials, clearanceMode, acceptLanguage = null) {
    return this.#native.prepareClearStandardInvoice(invoice, credentials, requireClearanceMode(clearanceMode), acceptLanguage);
  }
  async send(request, options = {}) {
    this.#native.ensureEndpoint(request.endpoint());
    const { timeoutMs, maxResponseBytes } = this.#native;
    return exchange(request, { timeoutMs, maxResponseBytes, ...options, fetch: this.#fetch });
  }
  async #send(request, options) {
    return request.decodeResponse(await this.send(request, options));
  }
}

function location(finding) {
  const kind = finding.locationKind;
  if (kind === null) return null;
  switch (kind.value) {
    case 'Field': case 'XPath': return { kind: kind.value, path: finding.locationPath };
    case 'Xml': return { kind: 'Xml', line: finding.locationLine, column: finding.locationColumn };
    default: return { kind: kind.value };
  }
}

function finding(native) {
  return {
    code: native.code, severity: native.severity.value, layer: native.layer.value,
    message: native.message, assertionSite: native.assertionSite, location: location(native),
  };
}

function stage(native) {
  const provenance = native.provenance();
  return {
    stage: native.stage.value,
    status: native.status.value,
    provenance: provenance === null ? null : { stylesheet: provenance.stylesheet, sha256: provenance.sha256 },
    evaluatedAssertions: Array.from({ length: native.evaluatedAssertionsLen }, (_, i) => native.evaluatedAssertion(i)),
    findings: Array.from({ length: native.findingsLen }, (_, i) => finding(native.finding(i))),
  };
}

/** Copy a native report into plain data once, so no WASM handle outlives the call. */
function report(native) {
  return {
    schemaVersion: native.schemaVersion,
    profile: native.profile,
    evaluatedAt: native.evaluatedAt,
    isComplete: native.isComplete,
    hasErrors: native.hasErrors,
    isValid: native.isValid,
    stages: Array.from({ length: native.stagesLen }, (_, i) => stage(native.stage(i))),
  };
}

function optionsJson(options) {
  if (options === null || options === undefined) return null;
  if (typeof options === 'string') return options;
  if (typeof options !== 'object' || Array.isArray(options)) {
    throw new TypeError('options must be an object, a JSON string or null');
  }
  const { previousInvoiceHash = null, evaluatedAt = null } = options;
  return JSON.stringify({
    previous_invoice_hash: previousInvoiceHash,
    evaluated_at: evaluatedAt instanceof Date ? evaluatedAt.toISOString() : evaluatedAt,
  });
}

/** Supply the host clock once; explicit evaluated_at remains reproducible. */
function withClock(json) {
  // Let Rust produce its error for malformed, non-object or oversized input.
  // Check the original bytes before normalization so whitespace cannot evade the limit.
  if (json === null) return JSON.stringify({ evaluated_at: new Date().toISOString() });
  if (new TextEncoder().encode(json).length > 4096) return json;
  let options;
  try { options = JSON.parse(json); }
  catch { return json; }
  if (options === null || typeof options !== 'object' || Array.isArray(options)) return json;
  options.evaluated_at ??= new Date().toISOString();
  return JSON.stringify(options);
}

export class Xml {
  constructor() { throw new TypeError('Xml has only static methods'); }
  static validate(xml) { return NativeXml.validate(xml); }
  static computeInvoiceHash(xml) { return NativeXml.computeInvoiceHash(xml); }
  static hash(xml) { return Xml.computeInvoiceHash(xml); }
  static validateZatca(xml, options = null) {
    return report(NativeXml.validateZatca(xml, withClock(optionsJson(options))));
  }
  static beginSigning(xml, certificate) { return NativeXml.beginSigning(xml, certificate); }
}
