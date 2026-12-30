[All types](https://docs.fatoority.com/kotlin/reference/api/)

# FatooraException

Source: https://docs.fatoority.com/kotlin/reference/api/FatooraException/

Base class of every exception the library throws for a native failure.

Failures with a known `kind` are thrown as the matching subclass, such as `InvalidInputException` or `NetworkException`; catch `FatooraException` to handle every library failure. An unknown code throws this class with a `null` `kind`. The native error is copied before it is freed, so there is nothing to close, also not for an `IssuanceValidationException`.

```kotlin
class FatooraException : RuntimeException
```

## Constructor

### `FatooraException`

```kotlin
FatooraException(code: Int, message: String, detailsJson: String = "{}")
```

## Create

### `fromCode`

```kotlin
fun fromCode(
    code: Int,
    message: String,
    detailsJson: String = "{}"
): FatooraException
```

Create the subclass that matches `code`; `FatooraException` for an unknown code.

## Properties

| Property | Description |
| --- | --- |
| `code: Int` |  |
| `message: String` |  |
| `detailsJson: String` |  |
| `kind: ErrorKind?` | The error category, or `null` when `code` is not known to this version. |
| `httpStatus: Int?` | The HTTP status of the response, or `null` when none arrived. |
| `isTransient: Boolean` | Whether the same request may succeed later without a change: a failed or broken connection, a timeout, HTTP 429 or HTTP 5xx. It does not say what happened to this request. Unless `isUnsent` is true, ZATCA may already have accepted the invoice, so send the same signed XML again. A copy that you sign again has the same hash, but it is not the document that ZATCA may have. It is false for a request with an OTP that left, for first credentials or a renewal, also after HTTP 429 or 5xx. ZATCA takes an OTP once, so get a new one before you ask again. |
| `isUnsent: Boolean` | Whether the request certainly never left: it could not be prepared, or no connection was made. An error that is not from a request, such as one from loading an invoice, is `false`. That does not mean that ZATCA received it. If `httpStatus` is `null` too, nobody knows. |
| `shouldResendToConfirm: Boolean` | Whether ZATCA may have the invoice of this request, and sending the same signed XML again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was successful but broke off, is too large, cannot be read, or does not clearly say what ZATCA decided. If it is too large, raise `maxResponseBytes` of the client first. `false` does not mean that the outcome is known, or that there is nothing to send. A request that `isUnsent` has nothing to confirm: send it later if it `isTransient`. A standard invoice that was reported with HTTP 409 may be reported already, but sending it again does not settle that. Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate for 24 hours. The library never sends anything again on its own. |
| `outcome: InvoiceOutcome?` | What ZATCA decided about the invoice, if this error is an answer of ZATCA that could be read: the same value as `ValidationResponse.outcome`. A rejection with HTTP 400 is an exception with the outcome `InvoiceOutcome.Rejected`, and one with HTTP 200 is a response with that outcome, so ask both in the same way. `InvoiceOutcome.Unknown` means that ZATCA answered and did not clearly say what it decided. `null` means that there is no answer to read: nothing arrived, it broke off, or it had another error status than 400, whatever its body says. See `shouldResendToConfirm` and `isTransient` then. |
| `retryAfter: Duration?` | How long the server asked to wait, from the `Retry-After` header, or `null`. |
