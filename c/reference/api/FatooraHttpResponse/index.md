[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraHttpResponse

Source: https://docs.fatoority.com/c/reference/api/FatooraHttpResponse/

ZATCA's answer as it arrived, before it is decoded.

```c
typedef struct FatooraHttpResponse FatooraHttpResponse
```

## Create

### `fatoora_http_response_new`

```c
FatooraStatus fatoora_http_response_new(uint16_t status,
    const uint8_t *body,
    size_t body_len,
    FatooraHttpResponse **out,
    FatooraError **error);
```

## Methods

### `fatoora_http_response_add_header`

```c
FatooraStatus fatoora_http_response_add_header(FatooraHttpResponse *self,
    const char *name,
    const char *value,
    FatooraError **error);
```

### `fatoora_http_response_mark_incomplete`

```c
FatooraStatus fatoora_http_response_mark_incomplete(FatooraHttpResponse *self,
    FatooraError **error);
```

### `fatoora_http_response_mark_too_large`

```c
FatooraStatus fatoora_http_response_mark_too_large(FatooraHttpResponse *self,
    uint32_t limit,
    FatooraError **error);
```

### `fatoora_http_response_status`

```c
FatooraStatus fatoora_http_response_status(const FatooraHttpResponse *self,
    uint16_t *out,
    FatooraError **error);
```

The HTTP status.

### `fatoora_http_response_headers_json`

```c
FatooraStatus fatoora_http_response_headers_json(const FatooraHttpResponse *self,
    char **out,
    FatooraError **error);
```

### `fatoora_http_response_header`

```c
FatooraStatus fatoora_http_response_header(const FatooraHttpResponse *self,
    const char *name,
    char **out,
    FatooraError **error);
```

### `fatoora_http_response_body`

```c
FatooraStatus fatoora_http_response_body(const FatooraHttpResponse *self,
    FatooraBytes **out,
    FatooraError **error);
```

The exact bytes of the body, or those that arrived if it is not complete.

### `fatoora_http_response_is_complete`

```c
FatooraStatus fatoora_http_response_is_complete(const FatooraHttpResponse *self,
    bool *out,
    FatooraError **error);
```

Whether the whole body was read. It is not if the connection broke, the request timed out or the body is larger than the limit. If you store an incomplete response, store this and `exceededLimit` too.

### `fatoora_http_response_exceeded_limit`

```c
FatooraStatus fatoora_http_response_exceeded_limit(const FatooraHttpResponse *self,
    uint32_t *out,
    bool *has_value,
    FatooraError **error);
```

The limit in bytes, if the body was not read to the end because it is larger, or `null`: for a complete body and for one that broke off. The two give different errors. A body that broke off can be asked for again, and one above the limit comes again until you raise the limit. So store this with an incomplete response.

### `fatoora_http_response_retry_after_seconds`

```c
FatooraStatus fatoora_http_response_retry_after_seconds(const FatooraHttpResponse *self,
    uint32_t *out,
    bool *has_value,
    FatooraError **error);
```

### `fatoora_http_response_free`

```c
void fatoora_http_response_free(FatooraHttpResponse *self);
```

Free the handle. Accepts `NULL`.
