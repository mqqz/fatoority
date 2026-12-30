[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraZatcaClient

Source: https://docs.fatoority.com/c/reference/api/FatooraZatcaClient/

Sends onboarding, compliance, reporting and clearance requests to ZATCA.

```c
typedef struct FatooraZatcaClient FatooraZatcaClient
```

## Create

### `fatoora_zatca_client_new`

```c
FatooraStatus fatoora_zatca_client_new(const FatooraConfig *config,
    FatooraZatcaClient **out,
    FatooraError **error);
```

### `fatoora_zatca_client_with_timeout`

```c
FatooraStatus fatoora_zatca_client_with_timeout(const FatooraConfig *config,
    uint32_t timeout_ms,
    FatooraZatcaClient **out,
    FatooraError **error);
```

## Methods

### `fatoora_zatca_client_request_compliance_csid`

```c
FatooraStatus fatoora_zatca_client_request_compliance_csid(const FatooraZatcaClient *self,
    const FatooraCsr *csr,
    const char *otp,
    FatooraComplianceCsid **out,
    FatooraError **error);
```

### `fatoora_zatca_client_request_production_csid`

```c
FatooraStatus fatoora_zatca_client_request_production_csid(const FatooraZatcaClient *self,
    const FatooraComplianceCsid *credentials,
    FatooraProductionCsid **out,
    FatooraError **error);
```

### `fatoora_zatca_client_renew_csid`

```c
FatooraStatus fatoora_zatca_client_renew_csid(const FatooraZatcaClient *self,
    const FatooraProductionCsid *credentials,
    const FatooraCsr *csr,
    const char *otp,
    const char *accept_language,
    FatooraRenewalOutcome **out,
    FatooraError **error);
```

ZATCA normally returns compliance credentials, so check the outcome's `kind`.

`acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value is an `InvalidInputError`.

### `fatoora_zatca_client_check_invoice_compliance`

```c
FatooraStatus fatoora_zatca_client_check_invoice_compliance(const FatooraZatcaClient *self,
    const FatooraSignedInvoice *invoice,
    const FatooraComplianceCsid *credentials,
    FatooraValidationResponse **out,
    FatooraError **error);
```

### `fatoora_zatca_client_report_simplified_invoice`

```c
FatooraStatus fatoora_zatca_client_report_simplified_invoice(const FatooraZatcaClient *self,
    const FatooraSignedInvoice *invoice,
    const FatooraProductionCsid *credentials,
    const char *accept_language,
    FatooraValidationResponse **out,
    FatooraError **error);
```

Report a simplified invoice.

`acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value is an `InvalidInputError`.

### `fatoora_zatca_client_clear_standard_invoice`

```c
FatooraStatus fatoora_zatca_client_clear_standard_invoice(const FatooraZatcaClient *self,
    const FatooraSignedInvoice *invoice,
    const FatooraProductionCsid *credentials,
    const char *accept_language,
    FatooraValidationResponse **out,
    FatooraError **error);
```

Clear a standard invoice, credit note or debit note.

Throws a `ClearanceDisabledError` if ZATCA says that clearance is disabled. Then pass the same invoice to `reportStandardInvoice`. Only the English message is recognised, so leave `acceptLanguage` out, or `en`.

### `fatoora_zatca_client_report_standard_invoice`

```c
FatooraStatus fatoora_zatca_client_report_standard_invoice(const FatooraZatcaClient *self,
    const FatooraSignedInvoice *invoice,
    const FatooraProductionCsid *credentials,
    const char *accept_language,
    FatooraValidationResponse **out,
    FatooraError **error);
```

Report a standard invoice, credit note or debit note while ZATCA has disabled clearance. The response has no cleared invoice.

Use it only after the clearance of this invoice threw a `ClearanceDisabledError`, and pass the same signed invoice. HTTP 409 is an `ApiError` here: ZATCA describes it as a duplicate only for simplified invoices. The invoice may already be reported, so read the message.

`acceptLanguage` is the language of ZATCA's messages: `en`, the default, or `ar`, with or without a region. Another value is an `InvalidInputError`.

### `fatoora_zatca_client_send_invoice_request`

```c
FatooraStatus fatoora_zatca_client_send_invoice_request(const FatooraZatcaClient *self,
    const FatooraInvoiceRequest *request,
    FatooraHttpResponse **out,
    FatooraError **error);
```

### `fatoora_zatca_client_send_compliance_request`

```c
FatooraStatus fatoora_zatca_client_send_compliance_request(const FatooraZatcaClient *self,
    const FatooraComplianceRequest *request,
    FatooraHttpResponse **out,
    FatooraError **error);
```

### `fatoora_zatca_client_send_production_request`

```c
FatooraStatus fatoora_zatca_client_send_production_request(const FatooraZatcaClient *self,
    const FatooraProductionRequest *request,
    FatooraHttpResponse **out,
    FatooraError **error);
```

### `fatoora_zatca_client_send_renewal_request`

```c
FatooraStatus fatoora_zatca_client_send_renewal_request(const FatooraZatcaClient *self,
    const FatooraRenewalRequest *request,
    FatooraHttpResponse **out,
    FatooraError **error);
```

### `fatoora_zatca_client_prepare_request_compliance_csid`

```c
FatooraStatus fatoora_zatca_client_prepare_request_compliance_csid(const FatooraZatcaClient *self,
    const FatooraCsr *csr,
    const char *otp,
    FatooraComplianceRequest **out,
    FatooraError **error);
```

Prepare `requestComplianceCsid` for `send` or your own HTTP code.

### `fatoora_zatca_client_prepare_request_production_csid`

```c
FatooraStatus fatoora_zatca_client_prepare_request_production_csid(const FatooraZatcaClient *self,
    const FatooraComplianceCsid *credentials,
    FatooraProductionRequest **out,
    FatooraError **error);
```

Prepare `requestProductionCsid` for `send` or your own HTTP code.

### `fatoora_zatca_client_prepare_renew_csid`

```c
FatooraStatus fatoora_zatca_client_prepare_renew_csid(const FatooraZatcaClient *self,
    const FatooraProductionCsid *credentials,
    const FatooraCsr *csr,
    const char *otp,
    const char *accept_language,
    FatooraRenewalRequest **out,
    FatooraError **error);
```

Prepare `renewCsid` for `send` or your own HTTP code.

### `fatoora_zatca_client_prepare_check_invoice_compliance`

```c
FatooraStatus fatoora_zatca_client_prepare_check_invoice_compliance(const FatooraZatcaClient *self,
    const FatooraSignedInvoice *invoice,
    const FatooraComplianceCsid *credentials,
    FatooraInvoiceRequest **out,
    FatooraError **error);
```

Prepare `checkInvoiceCompliance` for `send` or your own HTTP code.

### `fatoora_zatca_client_prepare_report_simplified_invoice`

```c
FatooraStatus fatoora_zatca_client_prepare_report_simplified_invoice(const FatooraZatcaClient *self,
    const FatooraSignedInvoice *invoice,
    const FatooraProductionCsid *credentials,
    const char *accept_language,
    FatooraInvoiceRequest **out,
    FatooraError **error);
```

Prepare `reportSimplifiedInvoice` for `send` or your own HTTP code.

### `fatoora_zatca_client_prepare_clear_standard_invoice`

```c
FatooraStatus fatoora_zatca_client_prepare_clear_standard_invoice(const FatooraZatcaClient *self,
    const FatooraSignedInvoice *invoice,
    const FatooraProductionCsid *credentials,
    const char *accept_language,
    FatooraInvoiceRequest **out,
    FatooraError **error);
```

Prepare `clearStandardInvoice` for `send` or your own HTTP code. Leave `acceptLanguage` out, or `en`: a `ClearanceDisabledError` is only recognised in English.

### `fatoora_zatca_client_prepare_report_standard_invoice`

```c
FatooraStatus fatoora_zatca_client_prepare_report_standard_invoice(const FatooraZatcaClient *self,
    const FatooraSignedInvoice *invoice,
    const FatooraProductionCsid *credentials,
    const char *accept_language,
    FatooraInvoiceRequest **out,
    FatooraError **error);
```

Prepare `reportStandardInvoice` for `send` or your own HTTP code. Use it only after the clearance of this invoice threw a `ClearanceDisabledError`.

### `fatoora_zatca_client_free`

```c
void fatoora_zatca_client_free(FatooraZatcaClient *self);
```

Free the handle. Accepts `NULL`.
