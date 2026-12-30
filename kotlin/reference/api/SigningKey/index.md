[All types](https://docs.fatoority.com/kotlin/reference/api/)

# SigningKey

Source: https://docs.fatoority.com/kotlin/reference/api/SigningKey/

A secp256k1 private key.

```kotlin
class SigningKey : AutoCloseable
```

## Create

### `generate`

```kotlin
fun generate(): SigningKey
```

### `fromPem`

```kotlin
fun fromPem(pem: String): SigningKey
```

### `fromDer`

```kotlin
fun fromDer(der: ByteArray): SigningKey
```

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `toPem`

```kotlin
fun toPem(): String
```

### `toDer`

```kotlin
fun toDer(): Bytes
```

### `publicKey`

```kotlin
fun publicKey(): PublicKey
```

The public key of this private key. It is not secret. Compare it with the public key of a certificate request or of a certificate to see that they belong to this key: two keys are the same when their DER bytes are.
