[All types](https://docs.fatoority.com/kotlin/reference/api/)

# Csr

Source: https://docs.fatoority.com/kotlin/reference/api/Csr/

A certificate signing request.

```kotlin
class Csr : AutoCloseable
```

## Create

### `fromDer`

```kotlin
fun fromDer(der: ByteArray): Csr
```

### `fromPem`

```kotlin
fun fromPem(pem: String): Csr
```

Read a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`).

## Properties

| Property |
| --- |
| `subjectString: String` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `toDer`

```kotlin
fun toDer(): Bytes
```

### `toPem`

```kotlin
fun toPem(): String
```

### `toBase64`

```kotlin
fun toBase64(): String
```

### `toPemBase64`

```kotlin
fun toPemBase64(): String
```

### `extensionValuesDer`

```kotlin
fun extensionValuesDer(): BytesList
```

### `publicKey`

```kotlin
fun publicKey(): PublicKey
```

The public key that the request asks a certificate for. Compare it with the public key of your signing key before you send a request that you saved: a one-time password is used up by the request. An error if it is not a secp256k1 key.

### `verify`

```kotlin
fun verify()
```

Checks that the request is signed by the private key of its public key. Reading a request from DER or PEM does not check this. An error if the request was changed, cut or signed with another key. It does not check the fields.
