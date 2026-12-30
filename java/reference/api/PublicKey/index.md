[All types](https://docs.fatoority.com/java/reference/api/)

# PublicKey

Source: https://docs.fatoority.com/java/reference/api/PublicKey/

A secp256k1 public key, from a certificate or for building a CSR for an external key.

```java
class PublicKey implements AutoCloseable
```

## Create

### `fromSpkiDer`

```java
static PublicKey fromSpkiDer(byte[] der)
```

DER `SubjectPublicKeyInfo`, as returned by AWS KMS.

### `fromSpkiPem`

```java
static PublicKey fromSpkiPem(String pem)
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `fromSec1`

```java
static PublicKey fromSec1(byte[] point)
```

SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `toSpkiDer`

```java
Bytes toSpkiDer()
```

DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.

### `toSpkiPem`

```java
String toSpkiPem()
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `toSec1`

```java
Bytes toSec1()
```

Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).
