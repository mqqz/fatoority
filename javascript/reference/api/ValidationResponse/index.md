[All types](https://docs.fatoority.com/javascript/reference/api/)

# ValidationResponse

Source: https://docs.fatoority.com/javascript/reference/api/ValidationResponse/

ZATCA's answer to a compliance, reporting or clearance request.

## Create

### `decodeResponse`

```ts
static decodeResponse(
    operation: InvoiceOperation,
    response: HttpResponse
): ValidationResponse
```

Decode the response to `operation`, for example one stored before a restart. The result is the same as from the client or the prepared request. A status or operation inside the body is ignored. An incomplete response is never accepted and never a duplicate: it is a network error if the body matters, and otherwise the error of its status.

## Properties

| Property | Description |
| --- | --- |
| `httpStatus: number \| null` |  |
| `outcome: InvoiceOutcome` |  |
| `shouldResendToConfirm: boolean` | Whether ZATCA may have the reported or cleared invoice, and sending the same signed XML again is the way to find out: the outcome is unknown. If the second answer is the same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. False for a compliance check, which neither reports nor clears the invoice. The library never sends anything again on its own. |
| `clearedInvoiceXml: string \| null` | The decoded cleared invoice, or null when the response has none. Fails when the content is not base64-encoded UTF-8 text without NUL, or when the body of a duplicate cannot be read. |
| `clearedInvoiceBase64: string \| null` |  |
| `reportingStatus: ReportingStatus \| null` | The parsed `reportingStatus`, or null when the response has none. |
| `reportingStatusRaw: string \| null` | The `reportingStatus` exactly as ZATCA sent it, or null when absent. |
| `clearanceStatus: ClearanceStatus \| null` | The parsed `clearanceStatus`, or null when the response has none. |
| `clearanceStatusRaw: string \| null` | The `clearanceStatus` exactly as ZATCA sent it, or null when absent. |
| `qrSellerStatus: string \| null` |  |
| `qrBuyerStatus: string \| null` |  |

## Methods

### `ensureAccepted`

```ts
ensureAccepted(): void
```

### `matchClearedInvoice`

```ts
matchClearedInvoice(submitted: SignedInvoice): ClearedInvoice | null
```

Get the cleared invoice, after checking that ZATCA accepted it and that it is the submitted one.

Null means that ZATCA accepted the invoice and did not return it. Look for the cleared invoice in an earlier response, and do not give the buyer the XML that you submitted.

Fails unless ZATCA accepted the clearance request, and the returned invoice has the same UUID and invoice hash, a new signature, and a QR code that belongs to both. A duplicate works too, and fails if its body cannot be read. An error of the details type `api_cleared_invoice` does not mean that ZATCA rejected the invoice.

### `validationResults`

```ts
validationResults(): ValidationResults
```
