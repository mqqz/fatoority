[All types](https://docs.fatoority.com/java/reference/api/)

# PendingInvoiceSignature

Source: https://docs.fatoority.com/java/reference/api/PendingInvoiceSignature/

An invoice prepared for an external signer. Sign `prehash` as-is, then finish.

```java
class PendingInvoiceSignature implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `prehash`

```java
byte[] prehash()
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `finishDer`

```java
SignedInvoice finishDer(byte[] signature)
```

Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.

### `finishRaw`

```java
SignedInvoice finishRaw(byte[] signature)
```

Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.
