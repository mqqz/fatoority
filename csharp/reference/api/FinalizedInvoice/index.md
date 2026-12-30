[All types](https://docs.fatoority.com/csharp/reference/api/)

# FinalizedInvoice

Source: https://docs.fatoority.com/csharp/reference/api/FinalizedInvoice/

A built, unsigned invoice with calculated totals.

```csharp
public class FinalizedInvoice : IDisposable
```

## Create

### `FromXml`

```csharp
static FinalizedInvoice FromXml(string value)
```

### `FromFile`

```csharp
static FinalizedInvoice FromFile(string value)
```

## Properties

| Property |
| --- |
| `string Hash { get; }` Deprecated: renamed to `ComputeInvoiceHash`. |
| `string Xml { get; }` |

## Methods

### `Data`

```csharp
InvoiceData Data()
```

### `Totals`

```csharp
InvoiceTotals Totals()
```

### `EnsureChainPosition`

```csharp
void EnsureChainPosition(ChainPosition position)
```

Fail unless the invoice has the position's counter and previous hash.

The error has an issue for each value that differs. Nothing else is checked.

### `ComputeInvoiceHash`

```csharp
string ComputeInvoiceHash()
```

The Base64 invoice hash of this invoice's XML, calculated on each call. Signing does not change it. For an invoice read from XML, this is the hash of the XML written again, which can differ from the hash of the source text.

### `BeginSigning`

```csharp
PendingInvoiceSignature BeginSigning(Certificate certificate)
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.

### `BeginSigningAt`

```csharp
PendingInvoiceSignature BeginSigningAt(
    Certificate certificate,
    DateTimeOffset signingTime
)
```

Prepares the invoice for a signature from your own signer, at a time that you give: see `InvoiceSigner.SignAt`.

Throws `FatooraException` when the certificate is not valid then, or as `BeginSigning`.
