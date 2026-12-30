[All types](https://docs.fatoority.com/java/reference/api/)

# Csr

Source: https://docs.fatoority.com/java/reference/api/Csr/

A certificate signing request.

```java
class Csr implements AutoCloseable
```

## Create

### `fromDer`

```java
static Csr fromDer(byte[] der)
```

### `fromPem`

```java
static Csr fromPem(String pem)
```

Read a certificate request from PEM text (`BEGIN CERTIFICATE REQUEST`).

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getSubjectString`

```java
String getSubjectString()
```

### `toDer`

```java
Bytes toDer()
```

### `toPem`

```java
String toPem()
```

### `toBase64`

```java
String toBase64()
```

### `toPemBase64`

```java
String toPemBase64()
```

### `extensionValuesDer`

```java
BytesList extensionValuesDer()
```

### `publicKey`

```java
PublicKey publicKey()
```

The public key that the request asks a certificate for. Compare it with the public key of your signing key before you send a request that you saved: a one-time password is used up by the request. An error if it is not a secp256k1 key.

### `verify`

```java
void verify()
```

Checks that the request is signed by the private key of its public key. Reading a request from DER or PEM does not check this. An error if the request was changed, cut or signed with another key. It does not check the fields.
