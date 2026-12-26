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
   * A complete response that you received with your own HTTP client, or for a test. Pass it to
   * `decodeResponse` of the request. With its headers, an error has
   * `retryAfterMs`, which `decode(status, body)` cannot know.
   *
   * Throws a `RangeError` if `status` is no HTTP status.
   */
  constructor(status: number, headers: Headers | Record<string, string> | Iterable<readonly [string, string]>, body: Uint8Array);
  /** The HTTP status. */
  get status(): number;
  /** Every response header. If the gateway sends a request ID, it is here: `headers.get(name)`, in any case. */
  get headers(): Headers;
  /** The exact bytes of the body, or those that arrived if it is not complete. */
  get body(): Uint8Array;
  /**
   * Whether the whole body was read. It is not if the connection broke, the request timed
   * out or the body is larger than the limit. Do not store an incomplete response as
   * ZATCA's answer.
   */
  get isComplete(): boolean;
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
