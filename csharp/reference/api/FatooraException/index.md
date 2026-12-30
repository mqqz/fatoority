[All types](https://docs.fatoority.com/csharp/reference/api/)

# FatooraException

Source: https://docs.fatoority.com/csharp/reference/api/FatooraException/

Base class of every exception the Fatoora bindings throw for a library failure. Catch a subclass such as `InvalidInputException` to handle one `ErrorKind`; an unknown code throws this class with a `null` `Kind`.

The native error is copied when the exception is created, so there is nothing to dispose, also not for an `IssuanceValidationException`.

```csharp
public class FatooraException : Exception
```

## Constructor

### `FatooraException`

```csharp
FatooraException(string message, int code, string detailsJson = "{}")
```

## Create

### `FromCode`

```csharp
static FatooraException FromCode(
    int code,
    string message,
    string detailsJson = "{}"
)
```

Create the subclass that matches `code`; `FatooraException` for an unknown code.

## Properties

| Property | Description |
| --- | --- |
| `int Code { get; }` | Numeric error code. |
| `ErrorKind? Kind { get; }` | The error category, or `null` for a code this version does not know. |
| `string DetailsJson { get; }` | Structured error details as a JSON object. |
| `int? HttpStatus { get; }` | The HTTP status of the response, or `null` when none arrived. |
| `bool IsTransient { get; }` | Whether the same request may succeed later without a change: a failed or broken connection, a timeout, HTTP 429 or HTTP 5xx. It does not say what happened to this request. Unless `IsUnsent` is true, ZATCA may already have accepted the invoice, so send the same signed XML again. A copy that you sign again has the same hash, but it is not the document that ZATCA may have. It is false for a request with an OTP that left, for first credentials or a renewal, also after HTTP 429 or 5xx. ZATCA takes an OTP once, so get a new one before you ask again. |
| `bool IsUnsent { get; }` | Whether the request certainly never left: it could not be prepared, or no connection was made. An error that is not from a request, such as one from loading an invoice, is `false`. That does not mean that ZATCA received it. If `HttpStatus` is `null` too, nobody knows. |
| `bool ShouldResendToConfirm { get; }` | Whether ZATCA may have the invoice of this request, and sending the same signed XML again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was successful but broke off, is too large, cannot be read, or does not clearly say what ZATCA decided. If it is too large, raise `ZatcaClientOptions.MaxResponseBytes` first. `false` does not mean that the outcome is known, or that there is nothing to send. A request with `IsUnsent` has nothing to confirm: send it later if `IsTransient` is true. A standard invoice that was reported with HTTP 409 may be reported already, but sending it again does not settle that. Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate for 24 hours. The library never sends anything again on its own. |
| `InvoiceOutcome? Outcome { get; }` | What ZATCA decided about the invoice, if this error is an answer of ZATCA that could be read: the same value as `ValidationResponse.Outcome`. A rejection with HTTP 400 is an exception with the outcome `InvoiceOutcome.Rejected`, and one with HTTP 200 is a response with that outcome, so ask both in the same way. `InvoiceOutcome.Unknown` means that ZATCA answered and did not clearly say what it decided. `null` means that there is no answer to read: nothing arrived, it broke off, or it had another error status than 400, whatever its body says. See `ShouldResendToConfirm` and `IsTransient` then. |
| `TimeSpan? RetryAfter { get; }` | How long the server asked to wait, from the `Retry-After` header, or `null`. |
