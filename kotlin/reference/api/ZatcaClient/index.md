[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ZatcaClient

Source: https://docs.fatoority.com/kotlin/reference/api/ZatcaClient/

Sends onboarding, compliance, reporting and clearance requests to ZATCA.

```kotlin
class ZatcaClient : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(config: Config): ZatcaClient
```

### `withTimeout`

```kotlin
fun withTimeout(config: Config, timeout: Duration): ZatcaClient
```

Create a client whose requests fail with a network error once they take longer than `timeout`, from connecting until the response body is read. The timeout is rounded up to whole milliseconds.

Throws `IllegalArgumentException` if `timeout` is zero, negative, or longer   than 4294967.295 seconds (`UInt.MAX_VALUE` milliseconds).

### `withTimeout`

```kotlin
fun withTimeout(config: Config, timeout: kotlin.time.Duration): ZatcaClient
```

`withTimeout` taking a `kotlin.time.Duration`.

### `create`

```kotlin
fun create(
    config: Config,
    timeout: kotlin.time.Duration? = null,
    connectTimeout: kotlin.time.Duration? = null,
    maxResponseBytes: Long? = null,
    endpoint: String? = null,
    proxy: String? = null,
    useProxy: Boolean = true,
    disableSandboxClearance: Boolean = false
): ZatcaClient
```

Create a client with your own settings. Name the ones you need; the others keep
their defaults.

- `timeout`: Limits each whole request, from connecting until the response is
  read. After a timeout ZATCA may still have processed it. The default is 60 seconds.
- `connectTimeout`: Limits making a connection, with the DNS lookup and the TLS
  handshake. It counts towards `timeout`. The default is 10 seconds.
- `maxResponseBytes`: Limits the size of a response. Reading stops at the limit, and
  the request throws a `NetworkException`. The default is 16 MiB.
- `endpoint`: Sends the requests, with the credentials and invoices in them, to
  another address: a test server, or a gateway that you are allowed to use. A
  production client only takes an `https` address, or `http` to this machine.
- `proxy`: Sends every request through this HTTP proxy, whatever the proxy settings
  of the system are. The URL can have a user name and password. A production client
  does not take a proxy together with an `http` endpoint.
- `useProxy`: Set this to `false` to always connect directly: neither `proxy` nor
  the proxy of the system is used.
- `disableSandboxClearance`: Makes the sandbox answer every clearance as if ZATCA had
  disabled clearance, to try what your application does then. It changes nothing at ZATCA.

Throws `IllegalArgumentException` if a timeout is zero, negative, or longer than
  4294967.295 seconds, or `maxResponseBytes` is not from 1 to 4294967295. Timeouts are
  rounded up to whole milliseconds.

Throws `InvalidInputException` if the endpoint or the proxy cannot be used, or
  `disableSandboxClearance` is set for simulation or production.

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `requestComplianceCsid`

```kotlin
fun requestComplianceCsid(csr: Csr, otp: String): ComplianceCsid
```

### `requestProductionCsid`

```kotlin
fun requestProductionCsid(credentials: ComplianceCsid): ProductionCsid
```

### `renewCsid`

```kotlin
fun renewCsid(
    credentials: ProductionCsid,
    csr: Csr,
    otp: String,
    acceptLanguage: String? = null
): RenewalOutcome
```

Renew production credentials with a new CSR and one-time password.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `checkInvoiceCompliance`

```kotlin
fun checkInvoiceCompliance(
    invoice: SignedInvoice,
    credentials: ComplianceCsid
): ValidationResponse
```

### `reportSimplifiedInvoice`

```kotlin
fun reportSimplifiedInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): ValidationResponse
```

Report a simplified invoice.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `clearStandardInvoice`

```kotlin
fun clearStandardInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): ValidationResponse
```

Clear a standard invoice, credit note or debit note.

Only the English message that clearance is disabled is recognised, so leave `acceptLanguage` null, or `en`.

Throws `ClearanceDisabledException` if ZATCA says that clearance is disabled. Then pass the   same invoice to `reportStandardInvoice`.

### `reportStandardInvoice`

```kotlin
fun reportStandardInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): ValidationResponse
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

```kotlin
fun send(request: InvoiceRequest): ZatcaHttpResponse
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `InvoiceRequest.decodeResponse`.

Throws `NetworkException` if no response arrived. If `FatooraException.isUnsent` is false,   ZATCA may have received the request.

### `send`

```kotlin
fun send(request: ComplianceRequest): ZatcaHttpResponse
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `ComplianceRequest.decodeResponse`.

Throws `NetworkException` if no response arrived. If `FatooraException.isUnsent` is false,   ZATCA may have received the request.

### `send`

```kotlin
fun send(request: ProductionRequest): ZatcaHttpResponse
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `ProductionRequest.decodeResponse`.

Throws `NetworkException` if no response arrived. If `FatooraException.isUnsent` is false,   ZATCA may have received the request.

### `send`

```kotlin
fun send(request: RenewalRequest): ZatcaHttpResponse
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `RenewalRequest.decodeResponse`.

Throws `NetworkException` if no response arrived. If `FatooraException.isUnsent` is false,   ZATCA may have received the request.

### `prepareRequestComplianceCsid`

```kotlin
fun prepareRequestComplianceCsid(csr: Csr, otp: String): ComplianceRequest
```

Prepare `requestComplianceCsid` for `send` or your own HTTP code.

### `prepareRequestProductionCsid`

```kotlin
fun prepareRequestProductionCsid(credentials: ComplianceCsid): ProductionRequest
```

Prepare `requestProductionCsid` for `send` or your own HTTP code.

### `prepareRenewCsid`

```kotlin
fun prepareRenewCsid(
    credentials: ProductionCsid,
    csr: Csr,
    otp: String,
    acceptLanguage: String? = null
): RenewalRequest
```

Prepare `renewCsid` for `send` or your own HTTP code.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `prepareCheckInvoiceCompliance`

```kotlin
fun prepareCheckInvoiceCompliance(
    invoice: SignedInvoice,
    credentials: ComplianceCsid
): InvoiceRequest
```

Prepare `checkInvoiceCompliance` for `send` or your own HTTP code.

### `prepareReportSimplifiedInvoice`

```kotlin
fun prepareReportSimplifiedInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): InvoiceRequest
```

Prepare `reportSimplifiedInvoice` for `send` or your own HTTP code.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `prepareClearStandardInvoice`

```kotlin
fun prepareClearStandardInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): InvoiceRequest
```

Prepare `clearStandardInvoice` for `send` or your own HTTP code. Leave `acceptLanguage` null, or `en`: a `ClearanceDisabledException` is only recognised in English.

### `prepareReportStandardInvoice`

```kotlin
fun prepareReportStandardInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): InvoiceRequest
```

Prepare `reportStandardInvoice` for `send` or your own HTTP code. Use it only after the
clearance of this invoice threw a `ClearanceDisabledException`.

- `acceptLanguage`: The language of ZATCA's messages: `en`, also for null, or `ar`, with
  or without a region.

Throws `InvalidInputException` if `acceptLanguage` is another language.

### `sendAsync`

```kotlin
suspend fun sendAsync(request: InvoiceRequest): ZatcaHttpResponse
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `sendAsync`

```kotlin
suspend fun sendAsync(request: ComplianceRequest): ZatcaHttpResponse
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `sendAsync`

```kotlin
suspend fun sendAsync(request: ProductionRequest): ZatcaHttpResponse
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `sendAsync`

```kotlin
suspend fun sendAsync(request: RenewalRequest): ZatcaHttpResponse
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `requestComplianceCsidAsync`

```kotlin
suspend fun requestComplianceCsidAsync(csr: Csr, otp: String): ComplianceCsid
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `requestProductionCsidAsync`

```kotlin
suspend fun requestProductionCsidAsync(credentials: ComplianceCsid): ProductionCsid
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `renewCsidAsync`

```kotlin
suspend fun renewCsidAsync(
    credentials: ProductionCsid,
    csr: Csr,
    otp: String,
    acceptLanguage: String? = null
): RenewalOutcome
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `checkInvoiceComplianceAsync`

```kotlin
suspend fun checkInvoiceComplianceAsync(
    invoice: SignedInvoice,
    credentials: ComplianceCsid
): ValidationResponse
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `reportSimplifiedInvoiceAsync`

```kotlin
suspend fun reportSimplifiedInvoiceAsync(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): ValidationResponse
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `clearStandardInvoiceAsync`

```kotlin
suspend fun clearStandardInvoiceAsync(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): ValidationResponse
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.

### `reportStandardInvoiceAsync`

```kotlin
suspend fun reportStandardInvoiceAsync(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage: String? = null
): ValidationResponse
```

Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.
