[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraProductionCsid

Source: https://docs.fatoority.com/c/reference/api/FatooraProductionCsid/

Production-type credentials, used for reporting and clearance.

```c
typedef struct FatooraProductionCsid FatooraProductionCsid
```

## Create

### `fatoora_production_csid_new`

```c
FatooraStatus fatoora_production_csid_new(FatooraEnvironment environment,
    const char *request_id,
    const char *token,
    const char *secret,
    FatooraProductionCsid **out,
    FatooraError **error);
```

### `fatoora_production_csid_decode_response`

```c
FatooraStatus fatoora_production_csid_decode_response(FatooraEnvironment environment,
    const FatooraHttpResponse *response,
    FatooraProductionCsid **out,
    FatooraError **error);
```

Decode the response to a first production credential request, for example one stored before a restart. Decode a renewal with `RenewalOutcome` instead. `environment` is the one the request went to: the response does not say it. An error status is read from the status alone if the body is not complete. The body has the token and secret, so protect it like the credentials.

## Methods

### `fatoora_production_csid_env`

```c
FatooraStatus fatoora_production_csid_env(const FatooraProductionCsid *self,
    FatooraEnvironment *out,
    FatooraError **error);
```

### `fatoora_production_csid_request_id`

```c
FatooraStatus fatoora_production_csid_request_id(const FatooraProductionCsid *self,
    char **out,
    FatooraError **error);
```

### `fatoora_production_csid_binary_security_token`

```c
FatooraStatus fatoora_production_csid_binary_security_token(const FatooraProductionCsid *self,
    char **out,
    FatooraError **error);
```

### `fatoora_production_csid_secret`

```c
FatooraStatus fatoora_production_csid_secret(const FatooraProductionCsid *self,
    char **out,
    FatooraError **error);
```

### `fatoora_production_csid_certificate`

```c
FatooraStatus fatoora_production_csid_certificate(const FatooraProductionCsid *self,
    FatooraCertificate **out,
    FatooraError **error);
```

The certificate in the binary security token, to sign invoices with or to check its expiry.

### `fatoora_production_csid_free`

```c
void fatoora_production_csid_free(FatooraProductionCsid *self);
```

Free the handle. Accepts `NULL`.
