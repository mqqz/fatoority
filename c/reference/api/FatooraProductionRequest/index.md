[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraProductionRequest

Source: https://docs.fatoority.com/c/reference/api/FatooraProductionRequest/

A prepared request for production credentials, to send with your own HTTP client.

```c
typedef struct FatooraProductionRequest FatooraProductionRequest
```

## Methods

### `fatoora_production_request_method`

```c
FatooraStatus fatoora_production_request_method(const FatooraProductionRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_production_request_url`

```c
FatooraStatus fatoora_production_request_url(const FatooraProductionRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_production_request_headers_json`

```c
FatooraStatus fatoora_production_request_headers_json(const FatooraProductionRequest *self,
    char **out,
    FatooraError **error);
```

### `fatoora_production_request_body`

```c
FatooraStatus fatoora_production_request_body(const FatooraProductionRequest *self,
    FatooraBytes **out,
    FatooraError **error);
```

### `fatoora_production_request_env`

```c
FatooraStatus fatoora_production_request_env(const FatooraProductionRequest *self,
    FatooraEnvironment *out,
    FatooraError **error);
```

The environment of this request. Store it with the response to decode that later with `ProductionCsid`.

### `fatoora_production_request_decode`

```c
FatooraStatus fatoora_production_request_decode(const FatooraProductionRequest *self,
    uint16_t status,
    const uint8_t *body,
    size_t body_len,
    FatooraProductionCsid **out,
    FatooraError **error);
```

Deprecated: Decode the whole HTTP response. A status and a body do not say if a part is missing, or how long to wait.

### `fatoora_production_request_decode_response`

```c
FatooraStatus fatoora_production_request_decode_response(const FatooraProductionRequest *self,
    const FatooraHttpResponse *response,
    FatooraProductionCsid **out,
    FatooraError **error);
```

Decode a response from `ZatcaClient.send`. A body that is not complete is a network error, unless the status says enough.

### `fatoora_production_request_free`

```c
void fatoora_production_request_free(FatooraProductionRequest *self);
```

Free the handle. Accepts `NULL`.
