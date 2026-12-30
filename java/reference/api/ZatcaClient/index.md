[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaClient

Source: https://docs.fatoority.com/java/reference/api/ZatcaClient/

Sends onboarding, compliance, reporting and clearance requests to ZATCA.

```java
class ZatcaClient implements AutoCloseable
```

## Create

### `create`

```java
static ZatcaClient create(Config config)
```

### `withTimeout`

```java
static ZatcaClient withTimeout(Config config, Duration timeout)
```

Create a client whose requests fail with a network error once they take longer than `timeout`, from connecting until the response body is read. The timeout is rounded up to whole milliseconds.

Throws `IllegalArgumentException` if `timeout` is zero, negative, or longer   than 4294967.295 seconds (`UInt.MAX_VALUE` milliseconds).

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `requestComplianceCsid`

```java
ComplianceCsid requestComplianceCsid(Csr csr, String otp)
```

### `requestProductionCsid`

```java
ProductionCsid requestProductionCsid(ComplianceCsid credentials)
```

### `renewCsid`

```java
RenewalOutcome renewCsid(ProductionCsid credentials, Csr csr, String otp)
RenewalOutcome renewCsid(
    ProductionCsid credentials,
    Csr csr,
    String otp,
    String acceptLanguage
)
```

Renew production credentials with a new CSR and one-time password.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `checkInvoiceCompliance`

```java
ValidationResponse checkInvoiceCompliance(
    SignedInvoice invoice,
    ComplianceCsid credentials
)
```

### `reportSimplifiedInvoice`

```java
ValidationResponse reportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials
)
ValidationResponse reportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    String acceptLanguage
)
```

Report a simplified invoice.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `clearStandardInvoice`

```java
ValidationResponse clearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials
)
ValidationResponse clearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    String acceptLanguage
)
```

Clear a standard invoice, credit note or debit note.

Only the English message that clearance is disabled is recognised, so leave `acceptLanguage` null, or `en`.

Throws `ClearanceDisabledException` if ZATCA says that clearance is disabled. Then pass the   same invoice to `reportStandardInvoice`.

### `reportStandardInvoice`

```java
ValidationResponse reportStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials
)
ValidationResponse reportStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    String acceptLanguage
)
```

Report a standard invoice, credit note or debit note while ZATCA has disabled
clearance. The response has no cleared invoice.

Use it only after `clearStandardInvoice` threw a `ClearanceDisabledException` for this
invoice, and pass the same signed invoice.

HTTP 409 is an `ApiException` here: ZATCA describes it as a duplicate only for simplified
invoices. The invoice may already be reported, so read the message.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `send`

```java
ZatcaHttpResponse send(InvoiceRequest request)
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `InvoiceRequest.decodeResponse`.

Throws `NetworkException` if no response arrived. If `FatooraException.isUnsent` is false,   ZATCA may have received the request.

### `send`

```java
ZatcaHttpResponse send(ComplianceRequest request)
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `ComplianceRequest.decodeResponse`.

Throws `NetworkException` if no response arrived. If `FatooraException.isUnsent` is false,   ZATCA may have received the request.

### `send`

```java
ZatcaHttpResponse send(ProductionRequest request)
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `ProductionRequest.decodeResponse`.

Throws `NetworkException` if no response arrived. If `FatooraException.isUnsent` is false,   ZATCA may have received the request.

### `send`

```java
ZatcaHttpResponse send(RenewalRequest request)
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `RenewalRequest.decodeResponse`.

Throws `NetworkException` if no response arrived. If `FatooraException.isUnsent` is false,   ZATCA may have received the request.

### `prepareRequestComplianceCsid`

```java
ComplianceRequest prepareRequestComplianceCsid(Csr csr, String otp)
```

Prepare `requestComplianceCsid` for `send` or your own HTTP code.

### `prepareRequestProductionCsid`

```java
ProductionRequest prepareRequestProductionCsid(ComplianceCsid credentials)
```

Prepare `requestProductionCsid` for `send` or your own HTTP code.

### `prepareRenewCsid`

```java
RenewalRequest prepareRenewCsid(ProductionCsid credentials, Csr csr, String otp)
RenewalRequest prepareRenewCsid(
    ProductionCsid credentials,
    Csr csr,
    String otp,
    String acceptLanguage
)
```

Prepare `renewCsid` for `send` or your own HTTP code.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `prepareCheckInvoiceCompliance`

```java
InvoiceRequest prepareCheckInvoiceCompliance(
    SignedInvoice invoice,
    ComplianceCsid credentials
)
```

Prepare `checkInvoiceCompliance` for `send` or your own HTTP code.

### `prepareReportSimplifiedInvoice`

```java
InvoiceRequest prepareReportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials
)
InvoiceRequest prepareReportSimplifiedInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    String acceptLanguage
)
```

Prepare `reportSimplifiedInvoice` for `send` or your own HTTP code.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `prepareClearStandardInvoice`

```java
InvoiceRequest prepareClearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials
)
InvoiceRequest prepareClearStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    String acceptLanguage
)
```

Prepare `clearStandardInvoice` for `send` or your own HTTP code. Leave `acceptLanguage` null, or `en`: a `ClearanceDisabledException` is only recognised in English.

### `prepareReportStandardInvoice`

```java
InvoiceRequest prepareReportStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials
)
InvoiceRequest prepareReportStandardInvoice(
    SignedInvoice invoice,
    ProductionCsid credentials,
    String acceptLanguage
)
```

Prepare `reportStandardInvoice` for `send` or your own HTTP code. Use it only after the
clearance of this invoice threw a `ClearanceDisabledException`.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.
