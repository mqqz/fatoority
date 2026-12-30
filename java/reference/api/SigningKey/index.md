[All types](https://docs.fatoority.com/java/reference/api/)

# SigningKey

Source: https://docs.fatoority.com/java/reference/api/SigningKey/

A secp256k1 private key.

```java
class SigningKey implements AutoCloseable
```

## Create

### `generate`

```java
static SigningKey generate()
```

### `fromPem`

```java
static SigningKey fromPem(String pem)
```

### `fromDer`

```java
static SigningKey fromDer(byte[] der)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `toPem`

```java
String toPem()
```

### `toDer`

```java
Bytes toDer()
```

### `publicKey`

```java
PublicKey publicKey()
```

The public key of this private key. It is not secret. Compare it with the public key of a certificate request or of a certificate to see that they belong to this key: two keys are the same when their DER bytes are.
