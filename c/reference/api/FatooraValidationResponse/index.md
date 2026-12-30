[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraValidationResponse

Source: https://docs.fatoority.com/c/reference/api/FatooraValidationResponse/

ZATCA's answer to a compliance, reporting or clearance request.

```c
typedef struct FatooraValidationResponse FatooraValidationResponse
```

## Create

### `fatoora_validation_response_decode_response`

```c
FatooraStatus fatoora_validation_response_decode_response(FatooraInvoiceOperation operation,
    const FatooraHttpResponse *response,
    FatooraValidationResponse **out,
    FatooraError **error);
```

Decode the response to `operation`, for example one stored before a restart. The result is the same as from the client or the prepared request. A status or operation inside the body is ignored. An incomplete response is never accepted and never a duplicate: it is a network error if the body matters, and otherwise the error of its status.

## Methods

### `fatoora_validation_response_http_status`

```c
FatooraStatus fatoora_validation_response_http_status(const FatooraValidationResponse *self,
    uint16_t *out,
    bool *has_value,
    FatooraError **error);
```

### `fatoora_validation_response_outcome`

```c
FatooraStatus fatoora_validation_response_outcome(const FatooraValidationResponse *self,
    FatooraInvoiceOutcome *out,
    FatooraError **error);
```

### `fatoora_validation_response_should_resend_to_confirm`

```c
FatooraStatus fatoora_validation_response_should_resend_to_confirm(const FatooraValidationResponse *self,
    bool *out,
    FatooraError **error);
```

Whether ZATCA may have the reported or cleared invoice, and sending the same signed XML again is the way to find out: the outcome is unknown. If the second answer is the same, look into it yourself. ZATCA only recognises a duplicate for 24 hours. False for a compliance check, which neither reports nor clears the invoice. The library never sends anything again on its own.

### `fatoora_validation_response_ensure_accepted`

```c
FatooraStatus fatoora_validation_response_ensure_accepted(const FatooraValidationResponse *self,
    FatooraError **error);
```

### `fatoora_validation_response_match_cleared_invoice`

```c
FatooraStatus fatoora_validation_response_match_cleared_invoice(const FatooraValidationResponse *self,
    const FatooraSignedInvoice *submitted,
    FatooraClearedInvoice **out,
    FatooraError **error);
```

Get the cleared invoice, after checking that ZATCA accepted it and that it is the submitted one.

Null means that ZATCA accepted the invoice and did not return it. Look for the cleared invoice in an earlier response, and do not give the buyer the XML that you submitted.

Fails unless ZATCA accepted the clearance request, and the returned invoice has the same UUID and invoice hash, a new signature, and a QR code that belongs to both. A duplicate works too, and fails if its body cannot be read. An error of the details type `api_cleared_invoice` does not mean that ZATCA rejected the invoice.

### `fatoora_validation_response_cleared_invoice_xml`

```c
FatooraStatus fatoora_validation_response_cleared_invoice_xml(const FatooraValidationResponse *self,
    char **out,
    FatooraError **error);
```

The decoded cleared invoice, or null when the response has none. Fails when the content is not base64-encoded UTF-8 text without NUL, or when the body of a duplicate cannot be read.

### `fatoora_validation_response_validation_results`

```c
FatooraStatus fatoora_validation_response_validation_results(const FatooraValidationResponse *self,
    FatooraValidationResults **out,
    FatooraError **error);
```

### `fatoora_validation_response_cleared_invoice_base64`

```c
FatooraStatus fatoora_validation_response_cleared_invoice_base64(const FatooraValidationResponse *self,
    char **out,
    FatooraError **error);
```

### `fatoora_validation_response_reporting_status`

```c
FatooraStatus fatoora_validation_response_reporting_status(const FatooraValidationResponse *self,
    FatooraReportingStatus *out,
    bool *has_value,
    FatooraError **error);
```

The parsed `reportingStatus`, or null when the response has none.

### `fatoora_validation_response_reporting_status_raw`

```c
FatooraStatus fatoora_validation_response_reporting_status_raw(const FatooraValidationResponse *self,
    char **out,
    FatooraError **error);
```

The `reportingStatus` exactly as ZATCA sent it, or null when absent.

### `fatoora_validation_response_clearance_status`

```c
FatooraStatus fatoora_validation_response_clearance_status(const FatooraValidationResponse *self,
    FatooraClearanceStatus *out,
    bool *has_value,
    FatooraError **error);
```

The parsed `clearanceStatus`, or null when the response has none.

### `fatoora_validation_response_clearance_status_raw`

```c
FatooraStatus fatoora_validation_response_clearance_status_raw(const FatooraValidationResponse *self,
    char **out,
    FatooraError **error);
```

The `clearanceStatus` exactly as ZATCA sent it, or null when absent.

### `fatoora_validation_response_qr_seller_status`

```c
FatooraStatus fatoora_validation_response_qr_seller_status(const FatooraValidationResponse *self,
    char **out,
    FatooraError **error);
```

### `fatoora_validation_response_qr_buyer_status`

```c
FatooraStatus fatoora_validation_response_qr_buyer_status(const FatooraValidationResponse *self,
    char **out,
    FatooraError **error);
```

### `fatoora_validation_response_free`

```c
void fatoora_validation_response_free(FatooraValidationResponse *self);
```

Free the handle. Accepts `NULL`.
