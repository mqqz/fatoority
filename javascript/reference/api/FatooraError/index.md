[All types](https://docs.fatoority.com/javascript/reference/api/)

# FatooraError

Source: https://docs.fatoority.com/javascript/reference/api/FatooraError/

Base class of every error the package throws for a library failure. For failures reported by the library, `cause` is the generated `BindingError`.

```ts
class FatooraError extends Error
```

## Constructor

### `FatooraError`

```ts
new FatooraError(message: string, options?: FatooraErrorOptions)
```

## Create

### `fromCode`

```ts
static fromCode(
    code: number | null,
    message: string,
    options?: Omit<FatooraErrorOptions, 'code'>
): FatooraError
```

Create the subclass that matches `code`; `FatooraError` for an unrecognized code.

## Properties

| Property | Description |
| --- | --- |
| `code: number \| null` | Numeric error code, or `null` when the failure did not come from the library. |
| `kind: ErrorKind \| null` | `ErrorKind` of `code`, or `null` when this version does not recognize it. |
| `details: Record<string, unknown>` | Structured details, such as validation findings or an HTTP response body. |
| `httpStatus: number \| null` | The HTTP status of the response, or `null` when none arrived. |
| `isTransient: boolean` | Whether the same request may succeed later without a change: a failed or broken connection, a timeout, HTTP 429 or HTTP 5xx. It does not say what happened to this request. Unless `isUnsent` is true, ZATCA may already have accepted the invoice, so send the same signed XML again. A copy that you sign again has the same hash, but it is not the document that ZATCA may have. It is false for a request with an OTP that left, for first credentials or a renewal, also after HTTP 429 or 5xx. ZATCA takes an OTP once, so get a new one before you ask again. |
| `isUnsent: boolean` | Whether the request certainly never left, because it could not be prepared or was cancelled before it was sent. An error that is not from a request, such as one from loading an invoice, is `false`. `false` does not mean that ZATCA received it. If `httpStatus` is `null` too, nobody knows. `fetch` does not say whether a failed request had a connection, so such a failure is `false` here. |
| `shouldResendToConfirm: boolean` | Whether ZATCA may have the invoice of this request, and sending the same signed XML again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was successful but broke off, is too large, cannot be read, or does not clearly say what ZATCA decided. If it is too large, raise `maxResponseBytes` first. `false` does not mean that the outcome is known, or that there is nothing to send. An `isUnsent` request has nothing to confirm: send it later if it `isTransient`. A standard invoice that was reported with HTTP 409 may be reported already, but sending it again does not settle that. Nor does it after a redirect whose status a browser does not show. Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate for 24 hours. The library never sends anything again on its own. |
| `outcome: InvoiceOutcome \| null` | What ZATCA decided about the invoice, if this error is an answer of ZATCA that could be read: the same value as `ValidationResponse.outcome`. A rejection with HTTP 400 is an error with the outcome `Rejected`, and one with HTTP 200 is a response with that outcome, so ask both in the same way. `Unknown` means that ZATCA answered and did not clearly say what it decided. `null` means that there is no answer to read: nothing arrived, it broke off, or it had another error status than 400, whatever its body says. See `shouldResendToConfirm` and `isTransient` then. |
| `retryAfterMs: number \| null` | How long the server asked to wait, from the `Retry-After` header, in milliseconds, or `null`. |
