[All types](https://docs.fatoority.com/csharp/reference/api/)

# ValidationResponse

Source: https://docs.fatoority.com/csharp/reference/api/ValidationResponse/

ZATCA's answer to a compliance, reporting or clearance request.

```csharp
public class ValidationResponse : IDisposable
```

## Create

### `DecodeResponse`

```csharp
static ValidationResponse DecodeResponse(
    InvoiceOperation operation,
    ZatcaHttpResponse response
)
```

Decode the response to `operation`, for example one stored before a restart, with `ZatcaHttpResponse.Create`. The result is the same as from the client or the prepared request. A status or operation inside the body is ignored. An incomplete response is never accepted and never a duplicate: it is a `NetworkException` if the body matters.

## Properties

| Property | Description |
| --- | --- |
| `ushort? HttpStatus { get; }` |  |
| `InvoiceOutcome Outcome { get; }` |  |
| `bool ShouldResendToConfirm { get; }` | Whether ZATCA may have the reported or cleared invoice, and sending the same signed XML again is the way to find out: the `Outcome` is unknown. If the second answer is the same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. `false` for a compliance check, which neither reports nor clears the invoice. For a request without a response, see `FatooraException.ShouldResendToConfirm`. |
| `string? ClearedInvoiceXml { get; }` | The decoded cleared invoice, or null when the response has none. Fails when the content is not base64-encoded UTF-8 text without NUL, or when the body of a duplicate cannot be read. |
| `string? ClearedInvoiceBase64 { get; }` |  |
| `ReportingStatus? ReportingStatus { get; }` | The parsed `reportingStatus`, or null when the response has none. |
| `string? ReportingStatusRaw { get; }` | The `reportingStatus` exactly as ZATCA sent it, or null when absent. |
| `ClearanceStatus? ClearanceStatus { get; }` | The parsed `clearanceStatus`, or null when the response has none. |
| `string? ClearanceStatusRaw { get; }` | The `clearanceStatus` exactly as ZATCA sent it, or null when absent. |
| `string? QrSellerStatus { get; }` |  |
| `string? QrBuyerStatus { get; }` |  |

## Methods

### `EnsureAccepted`

```csharp
void EnsureAccepted()
```

### `MatchClearedInvoice`

```csharp
ClearedInvoice? MatchClearedInvoice(SignedInvoice submitted)
```

The cleared invoice, after checking that ZATCA accepted it and that it is the submitted one. `null` means that ZATCA accepted the invoice and did not return it. A `ClearedInvoiceException` does not mean that ZATCA rejected the invoice.

### `ValidationResults`

```csharp
ValidationResults ValidationResults()
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
