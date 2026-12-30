[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ValidationResponse

Source: https://docs.fatoority.com/kotlin/reference/api/ValidationResponse/

ZATCA's answer to a compliance, reporting or clearance request.

```kotlin
class ValidationResponse : AutoCloseable
```

## Create

### `decodeResponse`

```kotlin
fun decodeResponse(
    operation: InvoiceOperation,
    response: ZatcaHttpResponse
): ValidationResponse
```

Decode the response to `operation`, for example one stored before a restart, with `ZatcaHttpResponse.create`.

The result is the same as from the client or the prepared request. A status or operation inside the body is ignored. An incomplete response is never accepted and never a duplicate.

Throws `NetworkException` if the body matters and is not complete. For other statuses, such   as HTTP 503, the exception is that of the status.

## Properties

| Property | Description |
| --- | --- |
| `httpStatus: Int?` |  |
| `outcome: InvoiceOutcome` |  |
| `shouldResendToConfirm: Boolean` | Whether ZATCA may have the reported or cleared invoice, and sending the same signed XML again is the way to find out: the outcome is unknown. If the second answer is the same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. False for a compliance check, which neither reports nor clears the invoice. The library never sends anything again on its own. |
| `clearedInvoiceXml: String?` | The decoded cleared invoice, or null when the response has none. Fails when the content is not base64-encoded UTF-8 text without NUL, or when the body of a duplicate cannot be read. |
| `clearedInvoiceBase64: String?` |  |
| `reportingStatus: ReportingStatus?` | The parsed `reportingStatus`, or null when the response has none. |
| `reportingStatusRaw: String?` | The `reportingStatus` exactly as ZATCA sent it, or null when absent. |
| `clearanceStatus: ClearanceStatus?` | The parsed `clearanceStatus`, or null when the response has none. |
| `clearanceStatusRaw: String?` | The `clearanceStatus` exactly as ZATCA sent it, or null when absent. |
| `qrSellerStatus: String?` |  |
| `qrBuyerStatus: String?` |  |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `ensureAccepted`

```kotlin
fun ensureAccepted()
```

### `matchClearedInvoice`

```kotlin
fun matchClearedInvoice(submitted: SignedInvoice): ClearedInvoice?
```

Get the cleared invoice, after checking that ZATCA accepted it and that it is the submitted one.

Null means that ZATCA accepted the invoice and did not return it. Look for the cleared invoice in an earlier response, and do not give the buyer the XML that you submitted.

Fails unless ZATCA accepted the clearance request, and the returned invoice has the same UUID and invoice hash, a new signature, and a QR code that belongs to both. A duplicate works too, and fails if its body cannot be read. An error of the details type `api_cleared_invoice` does not mean that ZATCA rejected the invoice.

### `validationResults`

```kotlin
fun validationResults(): ValidationResults
```
