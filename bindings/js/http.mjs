// Internal: the HTTP response of `ZatcaClient.send` and what `decodeResponse` makes of it.
// patch.mjs installs `decodeResponse` on the prepared requests.
import { HttpResponse as NativeResponse } from './generated/index.mjs';

// Set by the class below, which alone can read its private fields.
let construct;
let decode;

/** An HTTP response as it arrived, before it is decoded. */
export class HttpResponse {
  #status;
  #headers;
  #body;
  #unread;
  constructor(...args) {
    if (args[0] !== construct) throw new TypeError('HttpResponse has no public constructor; use ZatcaClient.send');
    [, this.#status, this.#headers, this.#body, this.#unread] = args;
  }
  get status() { return this.#status; }
  get headers() { return this.#headers; }
  get body() { return this.#body; }
  get isComplete() { return this.#unread === null; }
  get retryAfterMs() {
    const seconds = this.#native([]).retryAfterSeconds;
    return seconds === null ? null : seconds * 1000;
  }

  /** The native copy: only the library knows which statuses need no body. */
  #native(body) {
    const headers = JSON.stringify([...this.#headers]);
    if (this.#unread === null) return NativeResponse.received(this.#status, headers, body);
    const { limit } = this.#unread;
    return limit === undefined
      ? NativeResponse.interrupted(this.#status, headers, body, '')
      : NativeResponse.tooLarge(this.#status, headers, body, limit);
  }

  static {
    construct = (...args) => new HttpResponse(construct, ...args);
    decode = (response, read) => {
      if (!(response instanceof HttpResponse)) throw new TypeError('response must be an HttpResponse');
      try { return read(response.#native(response.#body)); }
      catch (error) {
        // The library's own error does not know what broke the connection.
        if (error.details?.type === 'api_response_read') throw response.#unread.failure;
        throw error;
      }
    };
  }
}

/** `unread` is `null` for a complete body, `{ limit }` for one larger than that, or `{ failure }`. */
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
