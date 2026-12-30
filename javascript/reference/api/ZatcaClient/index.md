[All types](https://docs.fatoority.com/javascript/reference/api/)

# ZatcaClient

Source: https://docs.fatoority.com/javascript/reference/api/ZatcaClient/

Sends onboarding, compliance, reporting and clearance requests to ZATCA.

## Constructor

### `ZatcaClient`

```ts
new ZatcaClient(config: Config, options?: ClientOptions)
```

## Methods

### `send`

```ts
send(
    request: InvoiceRequest | ComplianceRequest | ProductionRequest | RenewalRequest,
    options?: RequestOptions
): Promise<HttpResponse>
```

Send a prepared request once and return the response as it arrived, whatever its status is. Store it, then pass it to `decodeResponse` of the request. The other methods do both in one step. The request must be prepared by a client with the same endpoint.

Rejects with a `NetworkError` if no response arrived. Unless its `isUnsent` is true, ZATCA may have received the request. A redirect, such as HTTP 303, is not followed. It is a response like any other, except in a browser, which hides its status: there it is a `NetworkError` that is not transient.

### `requestComplianceCsid`

```ts
requestComplianceCsid(
    csr: Csr,
    otp: string,
    options?: RequestOptions
): Promise<ComplianceCsid>
```

### `requestProductionCsid`

```ts
requestProductionCsid(
    credentials: ComplianceCsid,
    options?: RequestOptions
): Promise<ProductionCsid>
```

### `renewCsid`

```ts
renewCsid(
    credentials: ProductionCsid,
    csr: Csr,
    otp: string,
    acceptLanguage?: string | null,
    options?: RequestOptions
): Promise<RenewalOutcome>
```

ZATCA normally returns compliance credentials, so check the outcome's `kind`.

`acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value is an `InvalidInputError`.

### `checkInvoiceCompliance`

```ts
checkInvoiceCompliance(
    invoice: SignedInvoice,
    credentials: ComplianceCsid,
    options?: RequestOptions
): Promise<ValidationResponse>
```

### `reportSimplifiedInvoice`

```ts
reportSimplifiedInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage?: string | null,
    options?: RequestOptions
): Promise<ValidationResponse>
```

Report a simplified invoice.

`acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value is an `InvalidInputError`.

### `clearStandardInvoice`

```ts
clearStandardInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage?: string | null,
    options?: RequestOptions
): Promise<ValidationResponse>
```

Clear a standard invoice, credit note or debit note.

Throws a `ClearanceDisabledError` if ZATCA says that clearance is disabled. Then pass the same invoice to `reportStandardInvoice`. Only the English message is recognised, so leave `acceptLanguage` out, or `en`.

### `reportStandardInvoice`

```ts
reportStandardInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage?: string | null,
    options?: RequestOptions
): Promise<ValidationResponse>
```

Report a standard invoice, credit note or debit note while ZATCA has disabled clearance. The response has no cleared invoice.

Use it only after the clearance of this invoice threw a `ClearanceDisabledError`, and pass the same signed invoice. HTTP 409 is an `ApiError` here: ZATCA describes it as a duplicate only for simplified invoices. The invoice may already be reported, so read the message.

`acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value is an `InvalidInputError`.

### `prepareRequestComplianceCsid`

```ts
prepareRequestComplianceCsid(csr: Csr, otp: string): ComplianceRequest
```

Prepare `requestComplianceCsid` for `send` or your own HTTP code.

### `prepareRequestProductionCsid`

```ts
prepareRequestProductionCsid(credentials: ComplianceCsid): ProductionRequest
```

Prepare `requestProductionCsid` for `send` or your own HTTP code.

### `prepareRenewCsid`

```ts
prepareRenewCsid(
    credentials: ProductionCsid,
    csr: Csr,
    otp: string,
    acceptLanguage?: string | null
): RenewalRequest
```

Prepare `renewCsid` for `send` or your own HTTP code.

### `prepareCheckInvoiceCompliance`

```ts
prepareCheckInvoiceCompliance(
    invoice: SignedInvoice,
    credentials: ComplianceCsid
): InvoiceRequest
```

Prepare `checkInvoiceCompliance` for `send` or your own HTTP code.

### `prepareReportSimplifiedInvoice`

```ts
prepareReportSimplifiedInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage?: string | null
): InvoiceRequest
```

Prepare `reportSimplifiedInvoice` for `send` or your own HTTP code.

### `prepareClearStandardInvoice`

```ts
prepareClearStandardInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage?: string | null
): InvoiceRequest
```

Prepare `clearStandardInvoice` for `send` or your own HTTP code. Leave `acceptLanguage` out, or `en`: a `ClearanceDisabledError` is only recognised in English.

### `prepareReportStandardInvoice`

```ts
prepareReportStandardInvoice(
    invoice: SignedInvoice,
    credentials: ProductionCsid,
    acceptLanguage?: string | null
): InvoiceRequest
```

Prepare `reportStandardInvoice` for `send` or your own HTTP code. Use it only after the clearance of this invoice threw a `ClearanceDisabledError`.
