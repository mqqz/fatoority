[All types](https://docs.fatoority.com/java/reference/api/)

# InvoiceSigner

Source: https://docs.fatoority.com/java/reference/api/InvoiceSigner/

Signs invoices with a certificate and its matching private key.

```java
class InvoiceSigner implements AutoCloseable
```

## Create

### `fromPem`

```java
static InvoiceSigner fromPem(String certPem, String keyPem)
```

### `fromDer`

```java
static InvoiceSigner fromDer(byte[] certDer, byte[] keyDer)
```

### `create`

```java
static InvoiceSigner create(Certificate certificate, SigningKey key)
```

Combine a certificate with its private key; rejects a key that does not match.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `certificate`

```java
Certificate certificate()
```

The signing certificate.

### `sign`

```java
SignedInvoice sign(FinalizedInvoice invoice)
```

### `signAt`

```java
SignedInvoice signAt(FinalizedInvoice invoice, OffsetDateTime signingTime)
```

`sign` at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

- `signingTime`: The certificate must be valid then, and it is the signing time in the
  invoice, which states it in UTC and whole seconds.

Throws `FatooraException` if the certificate is not valid at `signingTime`, and as `sign`.

### `signXml`

```java
String signXml(String xml)
```

### `signXmlAt`

```java
String signXmlAt(String xml, OffsetDateTime signingTime)
```

`signXml` at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

- `signingTime`: The certificate must be valid then, and it is the signing time in the
  invoice, which states it in UTC and whole seconds.

Throws `FatooraException` if the certificate is not valid at `signingTime`, and as `signXml`.
