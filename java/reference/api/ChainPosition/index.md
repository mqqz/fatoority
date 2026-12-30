[All types](https://docs.fatoority.com/java/reference/api/)

# ChainPosition

Source: https://docs.fatoority.com/java/reference/api/ChainPosition/

The invoice counter and previous invoice hash that an invoice must have.

Each device numbers its invoices from 1 and puts the hash of the invoice before into every new one. All its documents share this chain, credit and debit notes too, and a rejected document keeps its place.

Nothing is stored here: save the counter and hash of each invoice you issue, and lock them while you issue the next one.

```java
class ChainPosition implements AutoCloseable
```

## Create

### `first`

```java
static ChainPosition first()
```

The position of a device's first invoice: counter 1 and the fixed initial hash.

### `after`

```java
static ChainPosition after(BigInteger previousCounter, String previousHash)
```

The position after the invoice with this counter and hash.

Pass the last invoice the device issued, even if it was rejected. Fails if the counter is zero or has no successor, or if the hash is not the Base64 of a 32-byte SHA-256 digest.

### `afterInvoice`

```java
static ChainPosition afterInvoice(SignedInvoice previous)
```

The position after a signed invoice.

Fails if its counter is zero or has no successor.

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getInvoiceCounter`

```java
BigInteger getInvoiceCounter()
```

The invoice counter value (ICV) of the invoice at this position.

### `getPreviousInvoiceHash`

```java
String getPreviousInvoiceHash()
```

The previous invoice hash (PIH) of the invoice at this position.
