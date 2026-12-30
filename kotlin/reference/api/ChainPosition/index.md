[All types](https://docs.fatoority.com/kotlin/reference/api/)

# ChainPosition

Source: https://docs.fatoority.com/kotlin/reference/api/ChainPosition/

The invoice counter and previous invoice hash that an invoice must have.

Each device numbers its invoices from 1 and puts the hash of the invoice before into every new one. All its documents share this chain, credit and debit notes too, and a rejected document keeps its place.

Nothing is stored here: save the counter and hash of each invoice you issue, and lock them while you issue the next one.

```kotlin
class ChainPosition : AutoCloseable
```

## Create

### `first`

```kotlin
fun first(): ChainPosition
```

The position of a device's first invoice: counter 1 and the fixed initial hash.

### `after`

```kotlin
fun after(previousCounter: BigInteger, previousHash: String): ChainPosition
```

The position after the invoice with this counter and hash.

Pass the last invoice the device issued, even if it was rejected. Fails if the counter is zero or has no successor, or if the hash is not the Base64 of a 32-byte SHA-256 digest.

### `afterInvoice`

```kotlin
fun afterInvoice(previous: SignedInvoice): ChainPosition
```

The position after a signed invoice.

Fails if its counter is zero or has no successor.

## Properties

| Property | Description |
| --- | --- |
| `invoiceCounter: BigInteger` | The invoice counter value (ICV) of the invoice at this position. |
| `previousInvoiceHash: String` | The previous invoice hash (PIH) of the invoice at this position. |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
