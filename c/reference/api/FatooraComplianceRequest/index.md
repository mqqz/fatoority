[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraComplianceRequest

Source: https://docs.fatoority.com/c/reference/api/FatooraComplianceRequest/

A prepared request for compliance credentials, to send with your own HTTP client.

```c
typedef struct FatooraComplianceRequest FatooraComplianceRequest
```

## Methods

### `fatoora_compliance_request_method`

```c
FatooraStatus fatoora_compliance_request_method(const FatooraComplianceRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_compliance_request_url`

```c
FatooraStatus fatoora_compliance_request_url(const FatooraComplianceRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_compliance_request_headers_json`

```c
FatooraStatus fatoora_compliance_request_headers_json(const FatooraComplianceRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_compliance_request_body`

```c
FatooraStatus fatoora_compliance_request_body(const FatooraComplianceRequest *self,
    FatooraBytes **out,
    FatooraError **error);
```

### `fatoora_compliance_request_env`

```c
FatooraStatus fatoora_compliance_request_env(const FatooraComplianceRequest *self,
    FatooraEnvironment *out,
    FatooraError **error);
```

The environment of this request. Store it with the response to decode that later with `ComplianceCsid`.

### `fatoora_compliance_request_decode`

```c
FatooraStatus fatoora_compliance_request_decode(const FatooraComplianceRequest *self,
    uint16_t status,
    const uint8_t *body,
    size_t body_len,
    FatooraComplianceCsid **out,
    FatooraError **error);
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `fatoora_compliance_request_decode_response`

```c
FatooraStatus fatoora_compliance_request_decode_response(const FatooraComplianceRequest *self,
    const FatooraHttpResponse *response,
    FatooraComplianceCsid **out,
    FatooraError **error);
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.

### `fatoora_compliance_request_free`

```c
void fatoora_compliance_request_free(FatooraComplianceRequest *self);
```

Free the handle. Accepts `NULL`.
