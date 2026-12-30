[All types](https://docs.fatoority.com/kotlin/reference/api/)

# InvoiceSigner

Source: https://docs.fatoority.com/kotlin/reference/api/InvoiceSigner/

Signs invoices with a certificate and its matching private key.

```kotlin
class InvoiceSigner : AutoCloseable
```

## Create

### `fromPem`

```kotlin
fun fromPem(certPem: String, keyPem: String): InvoiceSigner
```

### `fromDer`

```kotlin
fun fromDer(certDer: ByteArray, keyDer: ByteArray): InvoiceSigner
```

### `create`

```kotlin
fun create(certificate: Certificate, key: SigningKey): InvoiceSigner
```

Combine a certificate with its private key; rejects a key that does not match.

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `certificate`

```kotlin
fun certificate(): Certificate
```

The signing certificate.

### `sign`

```kotlin
fun sign(invoice: FinalizedInvoice): SignedInvoice
```

### `signAt`

```kotlin
fun signAt(invoice: FinalizedInvoice, signingTime: OffsetDateTime): SignedInvoice
```

`sign` at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

- `signingTime`: The certificate must be valid then, and it is the signing time in the
  invoice, which states it in UTC and whole seconds.

Throws `FatooraException` if the certificate is not valid at `signingTime`, and as `sign`.

### `signXml`

```kotlin
fun signXml(xml: String): String
```

### `signXmlAt`

```kotlin
fun signXmlAt(xml: String, signingTime: OffsetDateTime): String
```

`signXml` at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

- `signingTime`: The certificate must be valid then, and it is the signing time in the
  invoice, which states it in UTC and whole seconds.

Throws `FatooraException` if the certificate is not valid at `signingTime`, and as `signXml`.
