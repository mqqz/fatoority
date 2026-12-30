[All types](https://docs.fatoority.com/csharp/reference/api/)

# ZatcaClient

Source: https://docs.fatoority.com/csharp/reference/api/ZatcaClient/

Sends onboarding, compliance, reporting and clearance requests to ZATCA.

```csharp
public class ZatcaClient : IDisposable
```

## Create

### `Create`

```csharp
static ZatcaClient Create(Config config)
```

### `Create`

```csharp
static ZatcaClient Create(Config config, ZatcaClientOptions options)
```

Create a client with your own settings.

Throws `ArgumentNullException`: `config` or `options` is null.

Throws `ArgumentOutOfRangeException` when a timeout or the response limit is zero, negative or too large.

Throws `InvalidInputException` when the endpoint or the proxy cannot be used, or `ZatcaClientOptions.DisableSandboxClearance` is set for simulation or production.

### `WithTimeout`

```csharp
static ZatcaClient WithTimeout(Config config, TimeSpan timeout)
```

Create a client whose requests fail with a network error once they take longer than `timeout`, from connecting until the response body is read. The timeout is rounded up to whole milliseconds.

Throws `ArgumentNullException`: `config` is null.

Throws `ArgumentOutOfRangeException`: `timeout` is zero, negative (including `System.Threading.Timeout.InfiniteTimeSpan`), or longer than 4294967.295 seconds (`uint.MaxValue` milliseconds).

## Methods

### `RequestComplianceCsid`

```csharp
ComplianceCsid RequestComplianceCsid(Csr csr, string otp)
```

### `RequestProductionCsid`

```csharp
ProductionCsid RequestProductionCsid(ComplianceCsid credentials)
```

### `RenewCsid`

```csharp
RenewalOutcome RenewCsid(
    ProductionCsid credentials,
    Csr csr,
    string otp,
    string? acceptLanguage = null
)
```

Renew production credentials with a new CSR and one-time password. `acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value throws an `InvalidInputException`.

### `CheckInvoiceCompliance`

```csharp
ValidationResponse CheckInvoiceCompliance(
    SignedInvoice invoice,
    ComplianceCsid credentials
)
```

### `ReportSimplifiedInvoice`

```csharp
ValidationResponse ReportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    string? acceptLanguage = null
)
```

Report a simplified invoice. `acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value throws an `InvalidInputException`.

### `ClearStandardInvoice`

```csharp
ValidationResponse ClearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    string? acceptLanguage = null
)
```

Clear a standard invoice, credit note or debit note. If it throws a `ClearanceDisabledException`, pass the same invoice to `ReportStandardInvoice`. Only the English message is recognised, so leave `acceptLanguage` null, or `en`.

### `ReportStandardInvoice`

```csharp
ValidationResponse ReportStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    string? acceptLanguage = null
)
```

Report a standard invoice, credit note or debit note while ZATCA has disabled clearance. Use it only after `ClearStandardInvoice` threw a `ClearanceDisabledException` for this invoice, and pass the same signed invoice. The response has no cleared invoice. HTTP 409 is an `ApiException` here, although the invoice may already be reported: read the message. `acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value throws an `InvalidInputException`.

### `PrepareRequestComplianceCsid`

```csharp
ComplianceRequest PrepareRequestComplianceCsid(Csr csr, string otp)
```

Prepare `requestComplianceCsid` for `send` or your own HTTP code.

### `PrepareRequestProductionCsid`

```csharp
ProductionRequest PrepareRequestProductionCsid(ComplianceCsid credentials)
```

Prepare `requestProductionCsid` for `send` or your own HTTP code.

### `PrepareRenewCsid`

```csharp
RenewalRequest PrepareRenewCsid(
    ProductionCsid credentials,
    Csr csr,
    string otp,
    string? acceptLanguage = null
)
```

Prepare `RenewCsid` for `Send` or your own HTTP code. `acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value throws an `InvalidInputException`.

### `PrepareCheckInvoiceCompliance`

```csharp
InvoiceRequest PrepareCheckInvoiceCompliance(
    SignedInvoice invoice,
    ComplianceCsid credentials
)
```

Prepare `checkInvoiceCompliance` for `send` or your own HTTP code.

### `PrepareReportSimplifiedInvoice`

```csharp
InvoiceRequest PrepareReportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    string? acceptLanguage = null
)
```

Prepare `ReportSimplifiedInvoice` for `Send` or your own HTTP code. `acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value throws an `InvalidInputException`.

### `PrepareClearStandardInvoice`

```csharp
InvoiceRequest PrepareClearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    string? acceptLanguage = null
)
```

Prepare `ClearStandardInvoice` for `Send` or your own HTTP code. Leave `acceptLanguage` null, or `en`: a `ClearanceDisabledException` is only recognised in English.

### `PrepareReportStandardInvoice`

```csharp
InvoiceRequest PrepareReportStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    string? acceptLanguage = null
)
```

Prepare `ReportStandardInvoice` for `Send` or your own HTTP code. Use it only after the clearance of this invoice threw a `ClearanceDisabledException`. `acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value throws an `InvalidInputException`.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.

### `Send`

```csharp
ZatcaHttpResponse Send(InvoiceRequest request)
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `DecodeResponse` of the request.

Throws `NetworkException` when no response arrived. If `FatooraException.IsUnsent` is false, ZATCA may have received the request.

### `Send`

```csharp
ZatcaHttpResponse Send(ComplianceRequest request)
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `decodeResponse` of the request. The other methods do both in one step. The request must be prepared by a client with the same endpoint.

Rejects with a `NetworkError` if no response arrived. Unless its `isUnsent` is true, ZATCA may have received the request. A redirect, such as HTTP 303, is not followed. It is a response like any other, except in a browser, which hides its status: there it is a `NetworkError` that is not transient.

### `Send`

```csharp
ZatcaHttpResponse Send(ProductionRequest request)
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `decodeResponse` of the request. The other methods do both in one step. The request must be prepared by a client with the same endpoint.

Rejects with a `NetworkError` if no response arrived. Unless its `isUnsent` is true, ZATCA may have received the request. A redirect, such as HTTP 303, is not followed. It is a response like any other, except in a browser, which hides its status: there it is a `NetworkError` that is not transient.

### `Send`

```csharp
ZatcaHttpResponse Send(RenewalRequest request)
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `decodeResponse` of the request. The other methods do both in one step. The request must be prepared by a client with the same endpoint.

Rejects with a `NetworkError` if no response arrived. Unless its `isUnsent` is true, ZATCA may have received the request. A redirect, such as HTTP 303, is not followed. It is a response like any other, except in a browser, which hides its status: there it is a `NetworkError` that is not transient.
