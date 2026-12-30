[All types](https://docs.fatoority.com/java/reference/api/)

# PendingXmlSignature

Source: https://docs.fatoority.com/java/reference/api/PendingXmlSignature/

Invoice XML prepared for an external signer. Sign `prehash` as-is, then finish.

```java
class PendingXmlSignature implements AutoCloseable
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
String finishDer(byte[] signature)
```

Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.

### `finishRaw`

```java
String finishRaw(byte[] signature)
```

Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.
