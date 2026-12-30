[All types](https://docs.fatoority.com/kotlin/reference/api/)

# FinalizedInvoice

Source: https://docs.fatoority.com/kotlin/reference/api/FinalizedInvoice/

A built, unsigned invoice with calculated totals.

```kotlin
class FinalizedInvoice : AutoCloseable
```

## Create

### `fromXml`

```kotlin
fun fromXml(value: String): FinalizedInvoice
```

### `fromFile`

```kotlin
fun fromFile(value: String): FinalizedInvoice
```

## Properties

| Property |
| --- |
| `hash: String` The former name of `computeInvoiceHash`. |
| `xml: String` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.

### `data`

```kotlin
fun data(): InvoiceData
```

### `totals`

```kotlin
fun totals(): InvoiceTotals
```

### `ensureChainPosition`

```kotlin
fun ensureChainPosition(position: ChainPosition)
```

Fail unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else is checked.

### `computeInvoiceHash`

```kotlin
fun computeInvoiceHash(): String
```

The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does not change it. For an invoice read from XML, this is the hash of the XML written again, which can differ from the hash of the source text.

### `beginSigning`

```kotlin
fun beginSigning(certificate: Certificate): PendingInvoiceSignature
```

Prepare the invoice for an external signer (HSM, KMS, ...). The invoice stays usable.

### `beginSigningAt`

```kotlin
fun beginSigningAt(
    certificate: Certificate,
    signingTime: OffsetDateTime
): PendingInvoiceSignature
```

`beginSigning` at a time that you give instead of the time of the system clock, for an
application that decides with another clock, such as its database, and for tests.

- `signingTime`: The certificate must be valid then, and it is the signing time in the
  invoice, which states it in UTC and whole seconds.

Throws `FatooraException` if the certificate is not valid at `signingTime`, and as `beginSigning`.
