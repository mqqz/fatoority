[All types](https://docs.fatoority.com/kotlin/reference/api/)

# Certificate

Source: https://docs.fatoority.com/kotlin/reference/api/Certificate/

One X.509 certificate, such as a ZATCA CSID.

```kotlin
class Certificate : AutoCloseable
```

## Create

### `fromPem`

```kotlin
fun fromPem(pem: String): Certificate
```

### `fromDer`

```kotlin
fun fromDer(der: ByteArray): Certificate
```

### `fromBinarySecurityToken`

```kotlin
fun fromBinarySecurityToken(token: String): Certificate
```

Read the certificate in a stored `binarySecurityToken`, which ZATCA encodes in Base64 twice. Any other form is an error. With credentials, use their `certificate`.

## Properties

| Property | Description |
| --- | --- |
| `subject: String` | Subject distinguished name (RFC 4514). |
| `issuer: String` | Issuer distinguished name (RFC 4514). |
| `serialNumber: String` | Serial number in decimal. |
| `notBefore: String` | Start of the validity period, RFC 3339 in UTC. |
| `notAfter: String` | End of the validity period (inclusive), RFC 3339 in UTC. |
| `vatNumber: String?` | VAT registration number from the SAN directory name `UID`, if present. |
| `invoiceTypes: String?` | Invoice-type flags from the SAN directory name `title`, such as `1100`, if present. |
| `permitsStandardInvoices: Boolean` |  |
| `permitsSimplifiedInvoices: Boolean` |  |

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

### `publicKeySpkiDer`

```kotlin
fun publicKeySpkiDer(): Bytes
```

The DER `SubjectPublicKeyInfo` of the key, whatever kind of key it is. Two certificates have the same key when these bytes are the same. `public_key` only reads a secp256k1 key; the certificate on a cleared invoice can have another kind.

### `publicKey`

```kotlin
fun publicKey(): PublicKey
```

The public key. An error if it is not a secp256k1 key.
