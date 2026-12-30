[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraCsr

Source: https://docs.fatoority.com/c/reference/api/FatooraCsr/

A certificate signing request.

```c
typedef struct FatooraCsr FatooraCsr
```

## Create

### `fatoora_csr_from_der`

```c
FatooraStatus fatoora_csr_from_der(const uint8_t *der,
    size_t der_len,
    FatooraCsr **out,
    FatooraError **error);
```

### `fatoora_csr_from_pem`

```c
FatooraStatus fatoora_csr_from_pem(const char *pem,
    FatooraCsr **out,
    FatooraError **error);
```

Read a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`).

## Methods

### `fatoora_csr_to_der`

```c
FatooraStatus fatoora_csr_to_der(const FatooraCsr *self,
    FatooraBytes **out,
    FatooraError **error);
```

### `fatoora_csr_to_pem`

```c
FatooraStatus fatoora_csr_to_pem(const FatooraCsr *self,
    char **out,
    FatooraError **error);
```

### `fatoora_csr_to_base64`

```c
FatooraStatus fatoora_csr_to_base64(const FatooraCsr *self,
    char **out,
    FatooraError **error);
```

### `fatoora_csr_to_pem_base64`

```c
FatooraStatus fatoora_csr_to_pem_base64(const FatooraCsr *self,
    char **out,
    FatooraError **error);
```

### `fatoora_csr_subject_string`

```c
FatooraStatus fatoora_csr_subject_string(const FatooraCsr *self,
    char **out,
    FatooraError **error);
```

### `fatoora_csr_extension_values_der`

```c
FatooraStatus fatoora_csr_extension_values_der(const FatooraCsr *self,
    FatooraBytesList **out,
    FatooraError **error);
```

### `fatoora_csr_public_key`

```c
FatooraStatus fatoora_csr_public_key(const FatooraCsr *self,
    FatooraPublicKey **out,
    FatooraError **error);
```

The public key that the request asks a certificate for. Compare it with the public key of your signing key before you send a request that you saved: a one-time password is used up by the request. An error if it is not a secp256k1 key.

### `fatoora_csr_verify`

```c
FatooraStatus fatoora_csr_verify(const FatooraCsr *self,
    FatooraError **error);
```

Checks that the request is signed by the private key of its public key. Reading a request from DER or PEM does not check this. An error if the request was changed, cut or signed with another key. It does not check the fields.

### `fatoora_csr_free`

```c
void fatoora_csr_free(FatooraCsr *self);
```

Free the handle. Accepts `NULL`.
