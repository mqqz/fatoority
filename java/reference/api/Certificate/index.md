[All types](https://docs.fatoority.com/java/reference/api/)

# Certificate

Source: https://docs.fatoority.com/java/reference/api/Certificate/

One X.509 certificate, such as a ZATCA CSID.

```java
class Certificate implements AutoCloseable
```

## Create

### `fromPem`

```java
static Certificate fromPem(String pem)
```

### `fromDer`

```java
static Certificate fromDer(byte[] der)
```

### `fromBinarySecurityToken`

```java
static Certificate fromBinarySecurityToken(String token)
```

Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in Base64 twice. Any other form is an error. With credentials, use their `certificate`.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getSubject`

```java
String getSubject()
```

Subject distinguished name (RFC 4514).

### `getIssuer`

```java
String getIssuer()
```

Issuer distinguished name (RFC 4514).

### `getSerialNumber`

```java
String getSerialNumber()
```

Serial number in decimal.

### `getNotBefore`

```java
String getNotBefore()
```

Start of the validity period, RFC 3339 in UTC.

### `getNotAfter`

```java
String getNotAfter()
```

End of the validity period (inclusive), RFC 3339 in UTC.

### `getVatNumber`

```java
String getVatNumber()
```

VAT registration number from the SAN directory name `UID`, if present.

### `getInvoiceTypes`

```java
String getInvoiceTypes()
```

Invoice-type flags from the SAN directory name `title`, such as `1100`, if present.

### `getPermitsStandardInvoices`

```java
boolean getPermitsStandardInvoices()
```

### `getPermitsSimplifiedInvoices`

```java
boolean getPermitsSimplifiedInvoices()
```

### `toDer`

```java
Bytes toDer()
```

### `toPem`

```java
String toPem()
```

### `publicKeySpkiDer`

```java
Bytes publicKeySpkiDer()
```

The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two certificates have the same key when these bytes are the same. `public_key` only reads a secp256k1 key; the certificate on a cleared invoice can have another kind.

### `publicKey`

```java
PublicKey publicKey()
```

The public key. An error if it is not a secp256k1 key.
