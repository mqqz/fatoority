[All types](https://docs.fatoority.com/kotlin/reference/api/)

# PublicKey

Source: https://docs.fatoority.com/kotlin/reference/api/PublicKey/

A secp256k1 public key, from a certificate or for building a CSR for an external key.

```kotlin
class PublicKey : AutoCloseable
```

## Create

### `fromSpkiDer`

```kotlin
fun fromSpkiDer(der: ByteArray): PublicKey
```

DER `SubjectPublicKeyInfo`, as returned by AWS KMS.

### `fromSpkiPem`

```kotlin
fun fromSpkiPem(pem: String): PublicKey
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `fromSec1`

```kotlin
fun fromSec1(point: ByteArray): PublicKey
```

SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `toSpkiDer`

```kotlin
fun toSpkiDer(): Bytes
```

DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.

### `toSpkiPem`

```kotlin
fun toSpkiPem(): String
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `toSec1`

```kotlin
fun toSec1(): Bytes
```

Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).
