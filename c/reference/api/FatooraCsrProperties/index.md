[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraCsrProperties

Source: https://docs.fatoority.com/c/reference/api/FatooraCsrProperties/

The device and organization details that go into a certificate request.

```c
typedef struct FatooraCsrProperties FatooraCsrProperties
```

## Create

### `fatoora_csr_properties_new`

```c
FatooraStatus fatoora_csr_properties_new(const FatooraCsrOptions *options,
    FatooraCsrProperties **out,
    FatooraError **error);
```

### `fatoora_csr_properties_from_str`

```c
FatooraStatus fatoora_csr_properties_from_str(const char *properties,
    FatooraCsrProperties **out,
    FatooraError **error);
```

Parse `csr.*` properties text.

### `fatoora_csr_properties_from_file`

```c
FatooraStatus fatoora_csr_properties_from_file(const char *path,
    FatooraCsrProperties **out,
    FatooraError **error);
```

## Methods

### `fatoora_csr_properties_build`

```c
FatooraStatus fatoora_csr_properties_build(const FatooraCsrProperties *self,
    const FatooraSigningKey *key,
    FatooraEnvironment env,
    FatooraCsr **out,
    FatooraError **error);
```

### `fatoora_csr_properties_begin_signing`

```c
FatooraStatus fatoora_csr_properties_begin_signing(const FatooraCsrProperties *self,
    const FatooraPublicKey *public_key,
    FatooraEnvironment env,
    FatooraPendingCsrSignature **out,
    FatooraError **error);
```

Prepare a CSR for a key held by an external signer (HSM, KMS, ...).

### `fatoora_csr_properties_free`

```c
void fatoora_csr_properties_free(FatooraCsrProperties *self);
```

Free the handle. Accepts `NULL`.
