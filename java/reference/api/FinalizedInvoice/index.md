[All types](https://docs.fatoority.com/java/reference/api/)

# FinalizedInvoice

Source: https://docs.fatoority.com/java/reference/api/FinalizedInvoice/

A built, unsigned invoice with calculated totals.

```java
class FinalizedInvoice implements AutoCloseable
```

## Create

### `fromXml`

```java
static FinalizedInvoice fromXml(String value)
```

### `fromFile`

```java
static FinalizedInvoice fromFile(String value)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getHash`

```java
String getHash()
```

The former name of `computeInvoiceHash`.

### `getXml`

```java
String getXml()
```

### `data`

```java
InvoiceData data()
```

### `totals`

```java
InvoiceTotals totals()
```

### `ensureChainPosition`

```java
void ensureChainPosition(ChainPosition position)
```

Fail unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else is checked.

### `computeInvoiceHash`

```java
String computeInvoiceHash()
```

The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does not change it. For an invoice read from XML, this is the hash of the XML written again, which can differ from the hash of the source text.

### `beginSigning`

```java
PendingInvoiceSignature beginSigning(Certificate certificate)
```

Prepare the invoice for an external signer (HSM, KMS, ...). The invoice stays usable.

### `beginSigningAt`

```java
PendingInvoiceSignature beginSigningAt(
    Certificate certificate,
    OffsetDateTime signingTime
)
```

`beginSigning` at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

- `signingTime`: The certificate must be valid then, and it is the signing time in the
  invoice, which states it in UTC and whole seconds.

Throws `FatooraException` if the certificate is not valid at `signingTime`, and as `beginSigning`.
