import type { InvoiceOutcome, ZatcaFinding, ZatcaValidationReport } from './index.mjs';

/** Category of a library failure, mirroring Rust `ErrorKind`; each value is its own name. */
export declare const ErrorKind: Readonly<{
  InvalidInput: 'InvalidInput';
  Validation: 'Validation';
  Parse: 'Parse';
  Xml: 'Xml';
  Crypto: 'Crypto';
  Io: 'Io';
  Network: 'Network';
  Unauthorized: 'Unauthorized';
  Internal: 'Internal';
  Api: 'Api';
}>;
/** Category of a library failure, such as `'InvalidInput'`. */
export type ErrorKind = (typeof ErrorKind)[keyof typeof ErrorKind];

export interface FatooraErrorOptions {
  code?: number | null;
  details?: Record<string, unknown>;
  cause?: unknown;
}

/**
 * Base class of every error the package throws for a library failure.
 * For failures reported by Rust, `cause` is the generated `BindingError`.
 */
export declare class FatooraError extends Error {
  constructor(message: string, options?: FatooraErrorOptions);
  /** Numeric error code, or `null` when the failure did not come from the library. */
  readonly code: number | null;
  /** `ErrorKind` of `code`, or `null` when this version does not recognize it. */
  readonly kind: ErrorKind | null;
  /** Structured details, such as validation findings or an HTTP response body. */
  readonly details: Record<string, unknown>;
  /** The HTTP status of the response, or `null` when none arrived. */
  get httpStatus(): number | null;
  /**
   * Whether the same request may succeed later without a change: a failed or broken
   * connection, a timeout, HTTP 429 or HTTP 5xx.
   *
   * It does not say what happened to this request. Unless `isUnsent` is true, ZATCA may
   * already have accepted the invoice, so send the same signed XML again. A copy that you
   * sign again has the same hash, but it is not the document that ZATCA may have.
   *
   * It is false if a request with an OTP, for first credentials or a renewal, got no
   * complete answer (the details type `api_credentials_response_lost`). ZATCA takes an OTP
   * once, so get a new one.
   */
  get isTransient(): boolean;
  /**
   * Whether the request certainly never left, because it could not be prepared or was
   * cancelled before it was sent. An error that is not from a request, such as one from
   * loading an invoice, is `false`.
   *
   * `false` does not mean that ZATCA received it. If `httpStatus` is `null` too, nobody
   * knows. `fetch` does not say whether a failed request had a connection, so such a
   * failure is `false` here.
   */
  get isUnsent(): boolean;
  /**
   * Whether ZATCA may have the invoice of this request, and sending the same signed XML
   * again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was
   * successful but broke off, is too large, cannot be read, or does not clearly say what
   * ZATCA decided. If it is too large, raise `maxResponseBytes` first.
   *
   * `false` does not mean that the outcome is known, or that there is nothing to send. An
   * `isUnsent` request has nothing to confirm: send it later if it `isTransient`. A standard
   * invoice that was reported with HTTP 409 may be reported already, but sending it again
   * does not settle that. Nor does it after a redirect whose status a browser does not show.
   *
   * Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate
   * for 24 hours. The library never sends anything again on its own.
   */
  get shouldResendToConfirm(): boolean;
  /**
   * What ZATCA decided about the invoice, if this error is an answer of ZATCA that could be
   * read: the same value as `ValidationResponse.outcome`.
   *
   * A rejection with HTTP 400 is an error with the outcome `Rejected`, and one with HTTP 200
   * is a response with that outcome, so ask both in the same way. `Unknown` means that ZATCA
   * answered and did not clearly say what it decided.
   *
   * `null` means that there is no answer to read: nothing arrived, it broke off, or it had
   * another error status than 400, whatever its body says. See `shouldResendToConfirm` and `isTransient`
   * then.
   */
  get outcome(): InvoiceOutcome | null;
  /** How long the server asked to wait, from the `Retry-After` header, in milliseconds, or `null`. */
  get retryAfterMs(): number | null;
  /** Create the subclass that matches `code`; `FatooraError` for an unrecognized code. */
  static fromCode(code: number | null, message: string, options?: Omit<FatooraErrorOptions, 'code'>): FatooraError;
}
/** Code 1: a caller-supplied value is malformed, out of range or does not fit the client. */
export declare class InvalidInputError extends FatooraError { readonly code: 1; readonly kind: 'InvalidInput'; }
/** Code 2: input is well-formed but fails invoice, CSR or schema rules. */
export declare class ValidationError extends FatooraError { readonly code: 2; readonly kind: 'Validation'; }
/** Thrown by `SignedInvoice.validateForIssuance` when a check found an error. */
export declare class IssuanceValidationError extends ValidationError {
  constructor(message: string, options: FatooraErrorOptions & Pick<IssuanceValidationError, 'findings' | 'report'>);
  /** Every finding, errors and warnings: those of the report, then those of the checks that it does not cover. */
  readonly findings: readonly ZatcaFinding[];
  /** The report of the ZATCA profile. It can be valid, if only one of the other checks found an error. */
  readonly report: ZatcaValidationReport;
}
/** Code 3: structured input, such as a ZATCA API response body, could not be parsed. */
export declare class ParseError extends FatooraError { readonly code: 3; readonly kind: 'Parse'; }
/**
 * The cleared invoice in a response is missing, unreadable or not the submitted one, or its
 * signature could not be verified.
 *
 * It does not mean that ZATCA rejected the invoice, so do not issue the invoice again.
 * `ClearedInvoice.verifySignature` sends nothing, so its error has no `httpStatus`.
 */
export declare class ClearedInvoiceError extends ParseError {
  /** What is wrong. New reasons can appear in any version. */
  readonly reason: 'not_clearance' | 'missing' | 'invalid_base64' | 'invalid_text' | 'invalid_xml' | 'field_mismatch'
    | 'invoice_hash_mismatch' | 'missing_signature' | 'invalid_signature' | 'unsupported_signature'
    | 'missing_qr_code' | 'invalid_qr_code';
  /** The field that differs, such as `'seller'`, if `reason` is `'field_mismatch'`, otherwise `null`. */
  readonly field: string | null;
}
/** Code 4: XML could not be serialized, parsed or processed. */
export declare class XmlError extends FatooraError { readonly code: 4; readonly kind: 'Xml'; }
/** Code 5: key handling, signing, hashing or certificate processing failed. */
export declare class CryptoError extends FatooraError { readonly code: 5; readonly kind: 'Crypto'; }
/** Code 6: an I/O operation failed. */
export declare class IoError extends FatooraError { readonly code: 6; readonly kind: 'Io'; }
/**
 * Code 7: the HTTP request or response transport failed. When `fetch` or the
 * response-body read fails, `cause` is the host error and `details` follows the
 * library schema (`network`, or `api_response_read` with `http_status`).
 */
export declare class NetworkError extends FatooraError { readonly code: 7; readonly kind: 'Network'; }
/** Code 8: the ZATCA API rejected the supplied credentials. */
export declare class UnauthorizedError extends FatooraError { readonly code: 8; readonly kind: 'Unauthorized'; }
/** Code 9: an internal invariant error. */
export declare class InternalError extends FatooraError { readonly code: 9; readonly kind: 'Internal'; }
/** Code 10: the ZATCA API returned an error or non-accepted response. */
export declare class ApiError extends FatooraError { readonly code: 10; readonly kind: 'Api'; }
/**
 * ZATCA answered a clearance request with HTTP 303 and its message that clearance is disabled.
 *
 * The invoice is neither cleared nor reported. Pass the same signed invoice to
 * `ZatcaClient.reportStandardInvoice`; the client never does that on its own. Any other HTTP
 * 303 is an `ApiError`. Only the English message is recognised, so do not ask for Arabic
 * messages when you clear. A browser hides HTTP 303, so there you get a `NetworkError` instead.
 */
export declare class ClearanceDisabledError extends ApiError {}
