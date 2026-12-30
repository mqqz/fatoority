[All types](https://docs.fatoority.com/csharp/reference/api/)

# ChainPosition

Source: https://docs.fatoority.com/csharp/reference/api/ChainPosition/

The invoice counter and previous invoice hash that an invoice must have.

```csharp
public class ChainPosition : IDisposable
```

## Create

### `First`

```csharp
static ChainPosition First()
```

The position of a device's first invoice: counter 1 and the fixed initial hash.

### `After`

```csharp
static ChainPosition After(ulong previousCounter, string previousHash)
```

The position after the invoice with this counter and hash.

Pass the last invoice the device issued, even if it was rejected. Fails if the counter is zero or has no successor, or if the hash is not the Base64 of a 32-byte SHA-256 digest.

### `AfterInvoice`

```csharp
static ChainPosition AfterInvoice(SignedInvoice previous)
```

The position after a signed invoice.

Fails if its counter is zero or has no successor.

## Properties

| Property | Description |
| --- | --- |
| `ulong InvoiceCounter { get; }` | The invoice counter value (ICV) of the invoice at this position. |
| `string PreviousInvoiceHash { get; }` | The previous invoice hash (PIH) of the invoice at this position. |

## Methods

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
