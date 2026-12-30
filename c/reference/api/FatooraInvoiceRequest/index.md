[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraInvoiceRequest

Source: https://docs.fatoority.com/c/reference/api/FatooraInvoiceRequest/

A prepared invoice request, to send with your own HTTP client.

```c
typedef struct FatooraInvoiceRequest FatooraInvoiceRequest
```

## Methods

### `fatoora_invoice_request_method`

```c
FatooraStatus fatoora_invoice_request_method(const FatooraInvoiceRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_request_url`

```c
FatooraStatus fatoora_invoice_request_url(const FatooraInvoiceRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_request_headers_json`

```c
FatooraStatus fatoora_invoice_request_headers_json(const FatooraInvoiceRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_invoice_request_body`

```c
FatooraStatus fatoora_invoice_request_body(const FatooraInvoiceRequest *self,
    FatooraBytes **out,
    FatooraError **error);
```

### `fatoora_invoice_request_operation`

```c
FatooraStatus fatoora_invoice_request_operation(const FatooraInvoiceRequest *self,
    FatooraInvoiceOperation *out,
    FatooraError **error);
```

The operation of this request. Store it with the response to decode that later with `ValidationResponse`.

### `fatoora_invoice_request_decode`

```c
FatooraStatus fatoora_invoice_request_decode(const FatooraInvoiceRequest *self,
    uint16_t status,
    const uint8_t *body,
    size_t body_len,
    FatooraValidationResponse **out,
    FatooraError **error);
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `fatoora_invoice_request_decode_response`

```c
FatooraStatus fatoora_invoice_request_decode_response(const FatooraInvoiceRequest *self,
    const FatooraHttpResponse *response,
    FatooraValidationResponse **out,
    FatooraError **error);
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.

### `fatoora_invoice_request_free`

```c
void fatoora_invoice_request_free(FatooraInvoiceRequest *self);
```

Free the handle. Accepts `NULL`.
