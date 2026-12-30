[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraPendingInvoiceSignature

Source: https://docs.fatoority.com/c/reference/api/FatooraPendingInvoiceSignature/

An invoice waiting for an external signature.

```c
typedef struct FatooraPendingInvoiceSignature FatooraPendingInvoiceSignature
```

## Methods

### `fatoora_pending_invoice_signature_prehash`

```c
FatooraStatus fatoora_pending_invoice_signature_prehash(const FatooraPendingInvoiceSignature *self,
    FatooraBytesView *out,
    FatooraError **error);
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `fatoora_pending_invoice_signature_finish_der`

```c
FatooraStatus fatoora_pending_invoice_signature_finish_der(FatooraPendingInvoiceSignature *self,
    const uint8_t *signature,
    size_t signature_len,
    FatooraSignedInvoice **out,
    FatooraError **error);
```

Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.

### `fatoora_pending_invoice_signature_finish_raw`

```c
FatooraStatus fatoora_pending_invoice_signature_finish_raw(FatooraPendingInvoiceSignature *self,
    const uint8_t *signature,
    size_t signature_len,
    FatooraSignedInvoice **out,
    FatooraError **error);
```

Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.

### `fatoora_pending_invoice_signature_free`

```c
void fatoora_pending_invoice_signature_free(FatooraPendingInvoiceSignature *self);
```

Free the handle. Accepts `NULL`.
