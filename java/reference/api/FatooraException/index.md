[All types](https://docs.fatoority.com/java/reference/api/)

# FatooraException

Source: https://docs.fatoority.com/java/reference/api/FatooraException/

Base class of every exception the library throws for a native failure.

Failures with a known `kind` are thrown as the matching subclass, such as `InvalidInputException` or `NetworkException`; catch `FatooraException` to handle every library failure. An unknown code throws this class with a `null` `kind`. The native error is copied before it is freed, so there is nothing to close, also not for an `IssuanceValidationException`.

```java
class FatooraException extends RuntimeException
```

## Constructor

### `FatooraException`

```java
new FatooraException(int code, String message)
new FatooraException(int code, String message, String detailsJson)
```

## Create

### `fromCode`

```java
static FatooraException fromCode(int code, String message)
static FatooraException fromCode(int code, String message, String detailsJson)
```

Create the subclass that matches `code`; `FatooraException` for an unknown code.

## Methods

### `getCode`

```java
int getCode()
```

### `getMessage`

```java
String getMessage()
```

### `getDetailsJson`

```java
String getDetailsJson()
```

### `getKind`

```java
ErrorKind getKind()
```

The error category, or `null` when `code` is not known to this version.

### `getHttpStatus`

```java
int getHttpStatus()
```

The HTTP status of the response, or `null` when none arrived.

### `isTransient`

```java
boolean isTransient()
```

Whether the same request may succeed later without a change: a failed or broken connection, a timeout, HTTP 429 or HTTP 5xx.

It does not say what happened to this request. Unless `isUnsent` is true, ZATCA may already have accepted the invoice, so send the same signed XML again. A copy that you sign again has the same hash, but it is not the document that ZATCA may have.

It is false for a request with an OTP that left, for first credentials or a renewal, also after HTTP 429 or 5xx. ZATCA takes an OTP once, so get a new one before you ask again.

### `isUnsent`

```java
boolean isUnsent()
```

Whether the request certainly never left: it could not be prepared, or no connection was made. An error that is not from a request, such as one from loading an invoice, is `false`. That does not mean that ZATCA received it. If `httpStatus` is `null` too, nobody knows.

### `getShouldResendToConfirm`

```java
boolean getShouldResendToConfirm()
```

Whether ZATCA may have the invoice of this request, and sending the same signed XML again is the way to find out: no answer arrived, it was HTTP 429 or 5xx, or it was successful but broke off, is too large, cannot be read, or does not clearly say what ZATCA decided. If it is too large, raise `maxResponseBytes` of the client first.

`false` does not mean that the outcome is known, or that there is nothing to send. A request that `isUnsent` has nothing to confirm: send it later if it `isTransient`. A standard invoice that was reported with HTTP 409 may be reported already, but sending it again does not settle that.

Only ask about the error of a report or a clearance. ZATCA only recognises a duplicate for 24 hours. The library never sends anything again on its own.

### `getOutcome`

```java
InvoiceOutcome getOutcome()
```

What ZATCA decided about the invoice, if this error is an answer of ZATCA that could be read: the same value as `ValidationResponse.outcome`.

A rejection with HTTP 400 is an exception with the outcome `InvoiceOutcome.Rejected`, and one with HTTP 200 is a response with that outcome, so ask both in the same way. `InvoiceOutcome.Unknown` means that ZATCA answered and did not clearly say what it decided.

`null` means that there is no answer to read: nothing arrived, it broke off, or it had another error status than 400, whatever its body says. See `shouldResendToConfirm` and `isTransient` then.

### `getRetryAfter`

```java
Duration getRetryAfter()
```

How long the server asked to wait, from the `Retry-After` header, or `null`.
