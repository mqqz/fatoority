import type { ComplianceCsid, ProductionCsid } from './raw.mjs';

/**
 * An HTTP response before it is decoded: as it arrived from `ZatcaClient.send`, or your own.
 *
 * Store its `status` and `body`, with the operation or environment of the request, to
 * decode it again later. The body can have an invoice, or the token and secret of new
 * credentials, so protect it and keep it out of your logs.
 */
export declare class HttpResponse {
  #private;
  /**
   * A response that you received with your own HTTP client or stored, or for a test. Pass it to
   * `decodeResponse` of the request or `ValidationResponse.decodeHttpResponse`. Set `isComplete`
   * to `false` if part of the body is missing, because the connection broke, for example. Set
   * `exceededLimit`, in bytes, if the body was not read to the end because it is larger: the
   * `exceededLimit` of a response that you stored. The response is not complete then. With its
   * headers, an error has
   * `retryAfterMs`, which `decode(status, body)` cannot know. `headers` can be those of
   * `fetch`, or `response.headers` of `node:http`, `node:https` and `node:http2`.
   *
   * Throws a `RangeError` if `status` is not a whole number from 0 to 65535. `decodeResponse`
   * refuses a number that is no HTTP status.
   */
  constructor(status: number, headers: Headers | Iterable<readonly [string, string]> | Readonly<Record<string, string | readonly string[] | undefined>>, body: Uint8Array, options?: { readonly isComplete?: boolean; readonly exceededLimit?: number | null });
  /** The HTTP status. */
  get status(): number;
  /** Every response header. If the gateway sends a request ID, it is here: `headers.get(name)`, in any case. */
  get headers(): Headers;
  /** The exact bytes of the body, or those that arrived if it is not complete. */
  get body(): Uint8Array;
  /**
   * Whether the whole body was read. It is not if the connection broke, the request timed
   * out or the body is larger than the limit. If you store an incomplete response, store
   * this and `exceededLimit` too.
   */
  get isComplete(): boolean;
  /**
   * The limit in bytes, if the body was not read to the end because it is larger, or `null`:
   * for a complete body and for one that broke off. The two give different errors. A body that
   * broke off can be asked for again, and one above the limit comes again until you raise the
   * limit. So store this with an incomplete response.
   */
  get exceededLimit(): number | null;
  /**
   * How long the server asks you to wait, from the `Retry-After` header, in milliseconds, or
   * `null` when it does not say.
   */
  get retryAfterMs(): number | null;
}

/**
 * What ZATCA returned for a renewal, discriminated by `kind`. Keep the current
 * production credentials until you have the new ones.
 *
 * With `ComplianceRequired`, the new certificate must pass the compliance checks
 * first: send sample invoices with `credentials`, then exchange them through
 * `requestProductionCsid`. With `Renewed`, `credentials` are ready to use.
 */
export type RenewalOutcome =
  | { readonly kind: 'ComplianceRequired'; readonly credentials: ComplianceCsid }
  | { readonly kind: 'Renewed'; readonly credentials: ProductionCsid };
