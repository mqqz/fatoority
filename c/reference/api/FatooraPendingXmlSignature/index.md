[All types](https://docs.fatoority.com/c/reference/api/)

# FatooraPendingXmlSignature

Source: https://docs.fatoority.com/c/reference/api/FatooraPendingXmlSignature/

Invoice XML waiting for an external signature.

```c
typedef struct FatooraPendingXmlSignature FatooraPendingXmlSignature
```

## Methods

### `fatoora_pending_xml_signature_prehash`

```c
FatooraStatus fatoora_pending_xml_signature_prehash(const FatooraPendingXmlSignature *self,
    FatooraBytesView *out,
    FatooraError **error);
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `fatoora_pending_xml_signature_finish_der`

```c
FatooraStatus fatoora_pending_xml_signature_finish_der(FatooraPendingXmlSignature *self,
    const uint8_t *signature,
    size_t signature_len,
    char **out,
    FatooraError **error);
```

Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.

### `fatoora_pending_xml_signature_finish_raw`

```c
FatooraStatus fatoora_pending_xml_signature_finish_raw(FatooraPendingXmlSignature *self,
    const uint8_t *signature,
    size_t signature_len,
    char **out,
    FatooraError **error);
```

Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.

### `fatoora_pending_xml_signature_free`

```c
void fatoora_pending_xml_signature_free(FatooraPendingXmlSignature *self);
```

Free the handle. Accepts `NULL`.
