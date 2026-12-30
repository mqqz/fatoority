[All types](https://docs.fatoority.com/python/reference/api/)

# ChainPosition

Source: https://docs.fatoority.com/python/reference/api/ChainPosition/

The invoice counter (ICV) and previous invoice hash (PIH) that an invoice must have.

Each device numbers its invoices from 1 and puts the hash of the invoice before into every new one. All its documents share this chain, credit and debit notes too, and a rejected document keeps its place.

Nothing is stored here: save the counter and hash of each invoice you issue, and lock them while you issue the next one.

## Create

### `first`

```python
first() -> ChainPosition
```

The position of a device's first invoice: counter 1 and the fixed initial hash.

### `after`

```python
after(previous_counter: int, previous_hash: str) -> ChainPosition
```

The position after the invoice with this counter and hash.

Pass the last invoice the device issued, even if it was rejected. Raises `ValidationError` if the counter is zero or has no successor, or if the hash is not the Base64 of a 32-byte SHA-256 digest.

### `after_invoice`

```python
after_invoice(previous: SignedInvoice) -> ChainPosition
```

The position after a signed invoice, whose counter must not be zero.

## Properties

| Property | Description |
| --- | --- |
| `invoice_counter: int` | The invoice counter value (ICV) of the invoice at this position. |
| `previous_invoice_hash: str` | The previous invoice hash (PIH) of the invoice at this position. |

## Methods

### `close`

```python
close() -> None
```

Release the native object. Safe to call twice; `with` calls it for you.
