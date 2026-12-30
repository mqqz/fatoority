[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraRenewalRequest

Source: https://docs.fatoority.com/c/reference/api/FatooraRenewalRequest/

A prepared request to renew production credentials, to send with your own HTTP client.

```c
typedef struct FatooraRenewalRequest FatooraRenewalRequest
```

## Methods

### `fatoora_renewal_request_method`

```c
FatooraStatus fatoora_renewal_request_method(const FatooraRenewalRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_renewal_request_url`

```c
FatooraStatus fatoora_renewal_request_url(const FatooraRenewalRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_renewal_request_headers_json`

```c
FatooraStatus fatoora_renewal_request_headers_json(const FatooraRenewalRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_renewal_request_body`

```c
FatooraStatus fatoora_renewal_request_body(const FatooraRenewalRequest *self,
    FatooraBytes **out,
    FatooraError **error);
```

### `fatoora_renewal_request_env`

```c
FatooraStatus fatoora_renewal_request_env(const FatooraRenewalRequest *self,
    FatooraEnvironment *out,
    FatooraError **error);
```

The environment of this request. Store it with the response to decode that later with `RenewalOutcome`.

### `fatoora_renewal_request_decode`

```c
FatooraStatus fatoora_renewal_request_decode(const FatooraRenewalRequest *self,
    uint16_t status,
    const uint8_t *body,
    size_t body_len,
    FatooraRenewalOutcome **out,
    FatooraError **error);
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `fatoora_renewal_request_decode_response`

```c
FatooraStatus fatoora_renewal_request_decode_response(const FatooraRenewalRequest *self,
    const FatooraHttpResponse *response,
    FatooraRenewalOutcome **out,
    FatooraError **error);
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.

### `fatoora_renewal_request_free`

```c
void fatoora_renewal_request_free(FatooraRenewalRequest *self);
```

Free the handle. Accepts `NULL`.
