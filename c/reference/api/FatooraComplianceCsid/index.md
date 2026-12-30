[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraComplianceCsid

Source: https://docs.fatoority.com/c/reference/api/FatooraComplianceCsid/

Compliance credentials, used only for ZATCA's onboarding checks.

```c
typedef struct FatooraComplianceCsid FatooraComplianceCsid
```

## Create

### `fatoora_compliance_csid_new`

```c
FatooraStatus fatoora_compliance_csid_new(FatooraEnvironment environment,
    const char *request_id,
    const char *token,
    const char *secret,
    FatooraComplianceCsid **out,
    FatooraError **error);
```

### `fatoora_compliance_csid_decode_response`

```c
FatooraStatus fatoora_compliance_csid_decode_response(FatooraEnvironment environment,
    const FatooraHttpResponse *response,
    FatooraComplianceCsid **out,
    FatooraError **error);
```

Decode the response to a compliance credential request, for example one stored before a restart. `environment` is the one the request went to: the response does not say it. An error status is read from the status alone if the body is not complete. The body has the token and secret, so protect it like the credentials.

## Methods

### `fatoora_compliance_csid_env`

```c
FatooraStatus fatoora_compliance_csid_env(const FatooraComplianceCsid *self,
    FatooraEnvironment *out,
    FatooraError **error);
```

### `fatoora_compliance_csid_request_id`

```c
FatooraStatus fatoora_compliance_csid_request_id(const FatooraComplianceCsid *self,
    char **out,
    FatooraError **error);
```

### `fatoora_compliance_csid_binary_security_token`

```c
FatooraStatus fatoora_compliance_csid_binary_security_token(const FatooraComplianceCsid *self,
    char **out,
    FatooraError **error);
```

### `fatoora_compliance_csid_secret`

```c
FatooraStatus fatoora_compliance_csid_secret(const FatooraComplianceCsid *self,
    char **out,
    FatooraError **error);
```

### `fatoora_compliance_csid_certificate`

```c
FatooraStatus fatoora_compliance_csid_certificate(const FatooraComplianceCsid *self,
    FatooraCertificate **out,
    FatooraError **error);
```

The certificate in the binary security token, to sign invoices with or to check its expiry.

### `fatoora_compliance_csid_free`

```c
void fatoora_compliance_csid_free(FatooraComplianceCsid *self);
```

Free the handle. Accepts `NULL`.
