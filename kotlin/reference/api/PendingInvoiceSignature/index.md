[All types](https://docs.fatoority.com/kotlin/reference/api/)

# PendingInvoiceSignature

Source: https://docs.fatoority.com/kotlin/reference/api/PendingInvoiceSignature/

An invoice prepared for an external signer. Sign `prehash` as-is, then finish.

```kotlin
class PendingInvoiceSignature : AutoCloseable
```

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `prehash`

```kotlin
fun prehash(): ByteArray
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `finishDer`

```kotlin
fun finishDer(signature: ByteArray): SignedInvoice
```

Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.

### `finishRaw`

```kotlin
fun finishRaw(signature: ByteArray): SignedInvoice
```

Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
