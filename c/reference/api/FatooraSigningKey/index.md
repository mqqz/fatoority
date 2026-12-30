[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraSigningKey

Source: https://docs.fatoority.com/c/reference/api/FatooraSigningKey/

A secp256k1 private key.

```c
typedef struct FatooraSigningKey FatooraSigningKey
```

## Create

### `fatoora_signing_key_generate`

```c
FatooraStatus fatoora_signing_key_generate(FatooraSigningKey **out,
    FatooraError **error);
```

### `fatoora_signing_key_from_pem`

```c
FatooraStatus fatoora_signing_key_from_pem(const char *pem,
    FatooraSigningKey **out,
    FatooraError **error);
```

### `fatoora_signing_key_from_der`

```c
FatooraStatus fatoora_signing_key_from_der(const uint8_t *der,
    size_t der_len,
    FatooraSigningKey **out,
    FatooraError **error);
```

## Methods

### `fatoora_signing_key_to_pem`

```c
FatooraStatus fatoora_signing_key_to_pem(const FatooraSigningKey *self,
    char **out,
    FatooraError **error);
```

### `fatoora_signing_key_to_der`

```c
FatooraStatus fatoora_signing_key_to_der(const FatooraSigningKey *self,
    FatooraBytes **out,
    FatooraError **error);
```

### `fatoora_signing_key_public_key`

```c
FatooraStatus fatoora_signing_key_public_key(const FatooraSigningKey *self,
    FatooraPublicKey **out,
    FatooraError **error);
```

The public key of this private key. It is not secret. Compare it with the public key of a certificate request or of a certificate to see that they belong to this key: two keys are the same when their DER bytes are.

### `fatoora_signing_key_free`

```c
void fatoora_signing_key_free(FatooraSigningKey *self);
```

Free the handle. Accepts `NULL`.
