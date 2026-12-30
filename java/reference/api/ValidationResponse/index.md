[All types](https://docs.fatoority.com/java/reference/api/)

# ValidationResponse

Source: https://docs.fatoority.com/java/reference/api/ValidationResponse/

ZATCA's answer to a compliance, reporting or clearance request.

```java
class ValidationResponse implements AutoCloseable
```

## Create

### `decodeResponse`

```java
static ValidationResponse decodeResponse(
    InvoiceOperation operation,
    ZatcaHttpResponse response
)
```

Decode the response to `operation`, for example one stored before a restart, with `ZatcaHttpResponse.create`.

The result is the same as from the client or the prepared request. A status or operation inside the body is ignored. An incomplete response is never accepted and never a duplicate.

Throws `NetworkException` if the body matters and is not complete. For other statuses, such   as HTTP 503, the exception is that of the status.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getHttpStatus`

```java
int getHttpStatus()
```

### `getOutcome`

```java
InvoiceOutcome getOutcome()
```

### `shouldResendToConfirm`

```java
boolean shouldResendToConfirm()
```

Whether ZATCA may have the reported or cleared invoice, and sending the same signed XML again is the way to find out: the outcome is unknown. If the second answer is the same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. False for a compliance check, which neither reports nor clears the invoice. The library never sends anything again on its own.

### `getClearedInvoiceXml`

```java
String getClearedInvoiceXml()
```

The decoded cleared invoice, or null when the response has none. Fails when the content is not base64-encoded UTF-8 text without NUL, or when the body of a duplicate cannot be read.

### `getClearedInvoiceBase64`

```java
String getClearedInvoiceBase64()
```

### `getReportingStatus`

```java
ReportingStatus getReportingStatus()
```

The parsed `reportingStatus`, or null when the response has none.

### `getReportingStatusRaw`

```java
String getReportingStatusRaw()
```

The `reportingStatus` exactly as ZATCA sent it, or null when absent.

### `getClearanceStatus`

```java
ClearanceStatus getClearanceStatus()
```

The parsed `clearanceStatus`, or null when the response has none.

### `getClearanceStatusRaw`

```java
String getClearanceStatusRaw()
```

The `clearanceStatus` exactly as ZATCA sent it, or null when absent.

### `getQrSellerStatus`

```java
String getQrSellerStatus()
```

### `getQrBuyerStatus`

```java
String getQrBuyerStatus()
```

### `ensureAccepted`

```java
void ensureAccepted()
```

### `matchClearedInvoice`

```java
ClearedInvoice matchClearedInvoice(SignedInvoice submitted)
```

Get the cleared invoice, after checking that ZATCA accepted it and that it is the submitted one.

Null means that ZATCA accepted the invoice and did not return it. Look for the cleared invoice in an earlier response, and do not give the buyer the XML that you submitted.

Fails unless ZATCA accepted the clearance request, and the returned invoice has the same UUID and invoice hash, a new signature, and a QR code that belongs to both. A duplicate works too, and fails if its body cannot be read. An error of the details type `api_cleared_invoice` does not mean that ZATCA rejected the invoice.

### `validationResults`

```java
ValidationResults validationResults()
```
