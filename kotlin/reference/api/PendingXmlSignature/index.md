[All types](https://docs.fatoority.com/kotlin/reference/api/)

# PendingXmlSignature

Source: https://docs.fatoority.com/kotlin/reference/api/PendingXmlSignature/

Invoice XML prepared for an external signer. Sign `prehash` as-is, then finish.

```kotlin
class PendingXmlSignature : AutoCloseable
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
fun finishDer(signature: ByteArray): String
```

Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.

### `finishRaw`

```kotlin
fun finishRaw(signature: ByteArray): String
```

Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.
