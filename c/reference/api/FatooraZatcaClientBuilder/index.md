[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraZatcaClientBuilder

Source: https://docs.fatoority.com/c/reference/api/FatooraZatcaClientBuilder/

Settings for a client: time limits, the endpoint, the proxy and the largest response.

```c
typedef struct FatooraZatcaClientBuilder FatooraZatcaClientBuilder
```

## Create

### `fatoora_zatca_client_builder_new`

```c
FatooraStatus fatoora_zatca_client_builder_new(const FatooraConfig *config,
    FatooraZatcaClientBuilder **out,
    FatooraError **error);
```

## Methods

### `fatoora_zatca_client_builder_set_timeout`

```c
FatooraStatus fatoora_zatca_client_builder_set_timeout(FatooraZatcaClientBuilder *self,
    uint32_t timeout_ms,
    FatooraError **error);
```

### `fatoora_zatca_client_builder_set_connect_timeout`

```c
FatooraStatus fatoora_zatca_client_builder_set_connect_timeout(FatooraZatcaClientBuilder *self,
    uint32_t timeout_ms,
    FatooraError **error);
```

### `fatoora_zatca_client_builder_set_max_response_bytes`

```c
FatooraStatus fatoora_zatca_client_builder_set_max_response_bytes(FatooraZatcaClientBuilder *self,
    uint32_t bytes,
    FatooraError **error);
```

### `fatoora_zatca_client_builder_set_endpoint`

```c
FatooraStatus fatoora_zatca_client_builder_set_endpoint(FatooraZatcaClientBuilder *self,
    const char *url,
    FatooraError **error);
```

### `fatoora_zatca_client_builder_set_proxy`

```c
FatooraStatus fatoora_zatca_client_builder_set_proxy(FatooraZatcaClientBuilder *self,
    const char *url,
    FatooraError **error);
```

### `fatoora_zatca_client_builder_disable_proxy`

```c
FatooraStatus fatoora_zatca_client_builder_disable_proxy(FatooraZatcaClientBuilder *self,
    FatooraError **error);
```

### `fatoora_zatca_client_builder_disable_sandbox_clearance`

```c
FatooraStatus fatoora_zatca_client_builder_disable_sandbox_clearance(FatooraZatcaClientBuilder *self,
    FatooraError **error);
```

### `fatoora_zatca_client_builder_build`

```c
FatooraStatus fatoora_zatca_client_builder_build(const FatooraZatcaClientBuilder *self,
    FatooraZatcaClient **out,
    FatooraError **error);
```

### `fatoora_zatca_client_builder_free`

```c
void fatoora_zatca_client_builder_free(FatooraZatcaClientBuilder *self);
```

Free the handle. Accepts `NULL`.
