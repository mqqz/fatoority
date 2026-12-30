[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraPendingCsrSignature

Source: https://docs.fatoority.com/c/reference/api/FatooraPendingCsrSignature/

A certificate request waiting for an external signature.

```c
typedef struct FatooraPendingCsrSignature FatooraPendingCsrSignature
```

## Methods

### `fatoora_pending_csr_signature_prehash`

```c
FatooraStatus fatoora_pending_csr_signature_prehash(const FatooraPendingCsrSignature *self,
    FatooraBytesView *out,
    FatooraError **error);
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `fatoora_pending_csr_signature_finish_der`

```c
FatooraStatus fatoora_pending_csr_signature_finish_der(FatooraPendingCsrSignature *self,
    const uint8_t *signature,
    size_t signature_len,
    FatooraCsr **out,
    FatooraError **error);
```

Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.

### `fatoora_pending_csr_signature_finish_raw`

```c
FatooraStatus fatoora_pending_csr_signature_finish_raw(FatooraPendingCsrSignature *self,
    const uint8_t *signature,
    size_t signature_len,
    FatooraCsr **out,
    FatooraError **error);
```

Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.

### `fatoora_pending_csr_signature_free`

```c
void fatoora_pending_csr_signature_free(FatooraPendingCsrSignature *self);
```

Free the handle. Accepts `NULL`.
