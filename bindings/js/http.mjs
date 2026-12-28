// Internal: the HTTP response of `ZatcaClient.send` and what `decodeResponse` makes of it.
// patch.mjs installs `decodeResponse` on the prepared requests and on the types it returns.
import { HttpResponse as NativeResponse } from './generated/index.mjs';

// Set by the class below, which alone can read its private fields.
let construct;
let decode;

/** `Headers` also from an object of `node:http` or `node:http2`, which can have a list for a name. */
function toHeaders(headers) {
  if (typeof headers !== 'object' || headers === null || Symbol.iterator in headers) return new Headers(headers);
  const result = new Headers();
  for (const [name, value] of Object.entries(headers)) {
    // HTTP/2 has `:status` among the headers, which `Headers` does not take.
    if (value === undefined || name.startsWith(':')) continue;
    for (const item of Array.isArray(value) ? value : [value]) result.append(name, item);
  }
  return result;
}

/** An HTTP response before it is decoded: from `ZatcaClient.send`, or your own. */
export class HttpResponse {
  #status;
  #headers;
  #body;
  #unread = null;
  constructor(status, headers, body, { isComplete = true, exceededLimit = null } = {}) {
    // By tag: a `Uint8Array` of another realm is not an instance of this one's.
    if (Object.prototype.toString.call(body) !== '[object Uint8Array]') throw new TypeError('body must be a Uint8Array');
    // A database can give 0 or 1. Do not guess: a wrong answer would pass for ZATCA's.
    if (typeof isComplete !== 'boolean') throw new TypeError('isComplete must be a boolean');
    this.#status = status;
    this.#headers = toHeaders(headers);
    this.#body = body;
    // A limit above 32 bits is not one that the library gave.
    if (exceededLimit !== null && !(Number.isInteger(exceededLimit) && exceededLimit >= 0 && exceededLimit <= 0xFFFFFFFF)) {
      throw new TypeError('exceededLimit must be null or a whole number of bytes');
    }
    if (exceededLimit !== null) this.#unread = { limit: exceededLimit };
    else if (!isComplete) this.#unread = {};
    this.#native([]); // Checks the status.
  }
  get status() { return this.#status; }
  get headers() { return this.#headers; }
  get body() { return this.#body; }
  get isComplete() { return this.#unread === null; }
  get exceededLimit() { return this.#unread?.limit ?? null; }
  get retryAfterMs() {
    const seconds = this.#native([]).retryAfterSeconds;
    return seconds === null ? null : seconds * 1000;
  }

  /** The native copy: only the library knows which statuses need no body. */
  #native(body) {
    const headers = JSON.stringify([...this.#headers]);
    if (this.#unread === null) return NativeResponse.received(this.#status, headers, body);
    const { limit, failure } = this.#unread;
    return limit === undefined
      ? NativeResponse.interrupted(this.#status, headers, body, failure ? '' : 'the body is incomplete')
      : NativeResponse.tooLarge(this.#status, headers, body, limit);
  }

  static {
    construct = (status, headers, body, unread) => {
      const response = new HttpResponse(status, headers, body);
      response.#unread = unread;
      return response;
    };
    decode = (response, read) => {
      if (!(response instanceof HttpResponse)) throw new TypeError('response must be an HttpResponse');
      try { return read(response.#native(response.#body)); }
      catch (error) {
        // The library's own error does not know what broke the connection.
        const failure = response.#unread?.failure;
        if (failure && error.details?.type === 'api_response_read') {
          // But only the library knows what the status says about the invoice.
          failure.details.resend_to_confirm = error.details.resend_to_confirm;
          throw failure;
        }
        if (failure && error.details?.type === 'api_credentials_response_lost') {
          // Nor that the request had an OTP, which cannot be sent again.
          failure.details = { ...error.details, message: failure.details.message };
          throw failure;
        }
        throw error;
      }
    };
  }
}

/**
 * `unread` is `null` for a complete body, `{ limit }` for one larger than that, or `{ failure }`.
 * It is `{}` if the application says that the body is not complete.
 */
export function httpResponse(status, headers, body, unread) {
  return construct(status, headers, body, unread);
}

function replaceMethods(prototype, methods) {
  for (const [name, value] of Object.entries(methods)) {
    Object.defineProperty(prototype, name, { value, writable: true, configurable: true });
  }
}

/** Make `decodeResponse` of a generated request class take an `HttpResponse`. */
export function installDecodeResponse({ prototype }) {
  const native = prototype.decodeResponse;
  replaceMethods(prototype, { decodeResponse(response) {
    return decode(response, (value) => native.call(this, value));
  } });
}

/** The same for the static `decodeResponse(context, response)` that needs no request. */
export function installStaticDecodeResponse(type) {
  const native = type.decodeResponse;
  replaceMethods(type, { decodeResponse(context, response) {
    return decode(response, (value) => native.call(this, context, value));
  } });
}

// COMPAT(1.0): callers of 0.8 use `decode`; remove it here and in `RETURN_TYPES` of generate_js_facade.py.
/** Make both decoders of a renewal request return the union of `renewalOutcome`. */
export function installRenewalOutcome({ prototype }) {
  const { decode: fromStatus, decodeResponse: fromResponse } = prototype;
  replaceMethods(prototype, {
    decode(status, body) { return renewalOutcome(fromStatus.call(this, status, body)); },
    decodeResponse(response) { return renewalOutcome(fromResponse.call(this, response)); },
  });
}

/** The native renewal outcome as a union discriminated by `kind`. */
export function renewalOutcome(native) {
  const compliance = native.complianceCsid();
  const outcome = compliance === null
    ? { kind: 'Renewed', credentials: native.productionCsid() }
    : { kind: 'ComplianceRequired', credentials: compliance };
  // COMPAT(1.0): code for 0.8 reads the credentials from the outcome itself; remove this loop.
  // Until 0.8 a renewal returned credentials. Code that still reads them must not
  // store `undefined`: the renewal cannot be repeated with the same OTP.
  for (const name of ['env', 'requestId', 'binarySecurityToken', 'secret']) {
    Object.defineProperty(outcome, name, { get() {
      const error = new TypeError(`a renewal returns an outcome: check \`kind\`, then read \`credentials.${name}\``);
      throw Object.assign(error, { outcome });
    } });
  }
  return outcome;
}
