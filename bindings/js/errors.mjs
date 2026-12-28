import { finding, issuanceReport } from './report.mjs';
import { InvoiceOutcome } from './generated/InvoiceOutcome.mjs';

/** Category of a library failure, mirroring Rust `ErrorKind`; each value is its own name. */
export const ErrorKind = Object.freeze({
  InvalidInput: 'InvalidInput',
  Validation: 'Validation',
  Parse: 'Parse',
  Xml: 'Xml',
  Crypto: 'Crypto',
  Io: 'Io',
  Network: 'Network',
  Unauthorized: 'Unauthorized',
  Internal: 'Internal',
  Api: 'Api',
});

// Stable numeric codes, shared with every other binding and the C API.
const codes = new Map([
  [ErrorKind.InvalidInput, 1], [ErrorKind.Validation, 2], [ErrorKind.Parse, 3], [ErrorKind.Xml, 4],
  [ErrorKind.Crypto, 5], [ErrorKind.Io, 6], [ErrorKind.Network, 7], [ErrorKind.Unauthorized, 8],
  [ErrorKind.Internal, 9], [ErrorKind.Api, 10],
]);
const kinds = new Map([...codes].map(([kind, code]) => [code, kind]));
// Filled in below: a subclass constructed directly takes its own code.
const defaultCodes = new Map();
const classes = new Map();

/** Base class of every error the package throws for a library failure. */
export class FatooraError extends Error {
  constructor(message, { code = defaultCodes.get(new.target) ?? null, details = {}, cause } = {}) {
    super(message, cause === undefined ? undefined : { cause });
    /** Numeric error code, or `null` when the failure did not come from the library. */
    this.code = code;
    /** `ErrorKind` of `code`, or `null` when this version does not recognize it. */
    this.kind = kinds.get(code) ?? null;
    /** Structured details, such as validation findings or an HTTP response body. */
    this.details = details;
  }

  /** The HTTP status of the response, or `null` when none arrived. */
  get httpStatus() { return this.details.http_status ?? null; }
  /** Whether the same request may succeed later without a change. */
  get isTransient() { return this.details.transient === true; }
  /** Whether the request certainly never left. */
  get isUnsent() { return this.details.unsent === true; }
  /** Whether ZATCA may have the invoice, and sending the same signed XML again is the way to find out. */
  get shouldResendToConfirm() { return this.details.resend_to_confirm === true; }
  /** What ZATCA decided about the invoice, as an `InvoiceOutcome`, or `null` if this error is no answer that could be read. */
  get outcome() {
    const name = this.details.outcome;
    if (typeof name !== 'string') return null;
    try {
      return InvoiceOutcome.fromValue(name[0].toUpperCase() + name.slice(1));
    } catch {
      return null;
    }
  }
  /** How long the server asked to wait, in milliseconds, or `null`. */
  get retryAfterMs() {
    const seconds = this.details.retry_after_seconds ?? null;
    return seconds === null ? null : seconds * 1000;
  }

  /** Create the subclass that matches `code`; `FatooraError` for an unrecognized code. */
  static fromCode(code, message, { details = {}, cause } = {}) {
    let ErrorClass = classes.get(code) ?? FatooraError;
    if (code === 3 && details?.type === 'api_cleared_invoice') ErrorClass = ClearedInvoiceError;
    if (code === 10 && details?.type === 'api_clearance_disabled') ErrorClass = ClearanceDisabledError;
    return new ErrorClass(message, { code, details, cause });
  }
}

export class InvalidInputError extends FatooraError {}
export class ValidationError extends FatooraError {}
/** Thrown by `SignedInvoice.validateForIssuance`. */
export class IssuanceValidationError extends ValidationError {
  constructor(message, { findings, report, ...options }) {
    super(message, options);
    /** Every finding, errors and warnings, as from `LocallyValidatedInvoice.warnings()`. */
    this.findings = findings;
    /** The report of the whole run, as from `LocallyValidatedInvoice.report()`: store this one. */
    this.report = report;
  }
}
export class ParseError extends FatooraError {}
export class ClearedInvoiceError extends ParseError {
  /** What is wrong, such as `invalid_xml`. */
  get reason() { return this.details.reason ?? ''; }
  /** The field that differs, or `null`. */
  get field() { return this.details.field ?? null; }
}
export class XmlError extends FatooraError {}
export class CryptoError extends FatooraError {}
export class IoError extends FatooraError {}
export class NetworkError extends FatooraError {}
export class UnauthorizedError extends FatooraError {}
export class InternalError extends FatooraError {}
export class ApiError extends FatooraError {}
export class ClearanceDisabledError extends ApiError {}

for (const [kind, ErrorClass] of [
  [ErrorKind.InvalidInput, InvalidInputError], [ErrorKind.Validation, ValidationError],
  [ErrorKind.Parse, ParseError], [ErrorKind.Xml, XmlError], [ErrorKind.Crypto, CryptoError],
  [ErrorKind.Io, IoError], [ErrorKind.Network, NetworkError], [ErrorKind.Unauthorized, UnauthorizedError],
  [ErrorKind.Internal, InternalError], [ErrorKind.Api, ApiError],
]) {
  classes.set(codes.get(kind), ErrorClass);
  defaultCodes.set(ErrorClass, codes.get(kind));
  // Explicit names survive bundler minification of class identifiers.
  Object.defineProperty(ErrorClass.prototype, 'name', { value: `${kind}Error`, writable: true, configurable: true });
}
defaultCodes.set(IssuanceValidationError, codes.get(ErrorKind.Validation));
Object.defineProperty(IssuanceValidationError.prototype, 'name', { value: 'IssuanceValidationError', writable: true, configurable: true });
defaultCodes.set(ClearedInvoiceError, codes.get(ErrorKind.Parse));
Object.defineProperty(ClearedInvoiceError.prototype, 'name', { value: 'ClearedInvoiceError', writable: true, configurable: true });
defaultCodes.set(ClearanceDisabledError, codes.get(ErrorKind.Api));
Object.defineProperty(ClearanceDisabledError.prototype, 'name', { value: 'ClearanceDisabledError', writable: true, configurable: true });
Object.defineProperty(FatooraError.prototype, 'name', { value: 'FatooraError', writable: true, configurable: true });

/** Internal: convert a generated `BindingError` into its typed error, reading it eagerly. */
export function fromBindingError(binding) {
  let details = {};
  try {
    const parsed = JSON.parse(binding.detailsJson());
    if (parsed !== null && typeof parsed === 'object') details = parsed;
  } catch { /* details are best-effort */ }
  const native = binding.issuanceReport();
  if (native !== null) {
    return new IssuanceValidationError(binding.message(), {
      findings: Array.from({ length: binding.issuanceFindingsLen() }, (_, i) => finding(binding.issuanceFinding(i))),
      report: issuanceReport(native), details, cause: binding,
    });
  }
  return FatooraError.fromCode(binding.code(), binding.message(), { details, cause: binding });
}
