[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraPublicKey

Source: https://docs.fatoority.com/c/reference/api/FatooraPublicKey/

A secp256k1 public key, from a certificate or for a key held in an HSM or KMS.

```c
typedef struct FatooraPublicKey FatooraPublicKey
```

## Create

### `fatoora_public_key_from_spki_der`

```c
FatooraStatus fatoora_public_key_from_spki_der(const uint8_t *der,
    size_t der_len,
    FatooraPublicKey **out,
    FatooraError **error);
```

DER `SubjectPublicKeyInfo`, as returned by AWS KMS.

### `fatoora_public_key_from_spki_pem`

```c
FatooraStatus fatoora_public_key_from_spki_pem(const char *pem,
    FatooraPublicKey **out,
    FatooraError **error);
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `fatoora_public_key_from_sec1`

```c
FatooraStatus fatoora_public_key_from_sec1(const uint8_t *point,
    size_t point_len,
    FatooraPublicKey **out,
    FatooraError **error);
```

SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).

## Methods

### `fatoora_public_key_to_spki_der`

```c
FatooraStatus fatoora_public_key_to_spki_der(const FatooraPublicKey *self,
    FatooraBytes **out,
    FatooraError **error);
```

DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.

### `fatoora_public_key_to_spki_pem`

```c
FatooraStatus fatoora_public_key_to_spki_pem(const FatooraPublicKey *self,
    char **out,
    FatooraError **error);
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `fatoora_public_key_to_sec1`

```c
FatooraStatus fatoora_public_key_to_sec1(const FatooraPublicKey *self,
    FatooraBytes **out,
    FatooraError **error);
```

Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).

### `fatoora_public_key_free`

```c
void fatoora_public_key_free(FatooraPublicKey *self);
```

Free the handle. Accepts `NULL`.
