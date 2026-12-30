[All types](https://docs.fatoority.com/csharp/reference/api/)

# InvoiceSigner

Source: https://docs.fatoority.com/csharp/reference/api/InvoiceSigner/

Signs invoices with a certificate and its matching private key.

```csharp
public class InvoiceSigner : IDisposable
```

## Create

### `FromPem`

```csharp
static InvoiceSigner FromPem(string certPem, string keyPem)
```

### `FromDer`

```csharp
static InvoiceSigner FromDer(byte[] certDer, byte[] keyDer)
```

### `Create`

```csharp
static InvoiceSigner Create(Certificate certificate, SigningKey key)
```

Combine a certificate with its private key; rejects a key that does not match.

## Methods

### `Certificate`

```csharp
Certificate Certificate()
```

The signing certificate.

### `Sign`

```csharp
SignedInvoice Sign(FinalizedInvoice invoice)
```

### `SignXml`

```csharp
string SignXml(string xml)
```

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.

### `SignAt`

```csharp
SignedInvoice SignAt(FinalizedInvoice invoice, DateTimeOffset signingTime)
```

Signs at a time that you give, instead of the time of the system clock.

For an application that decides with another clock, such as its database, and for tests. It uses up the invoice, like `Sign`.

Throws `FatooraException` when the certificate is not valid then, or as `Sign`.

### `SignXmlAt`

```csharp
string SignXmlAt(string xml, DateTimeOffset signingTime)
```

Signs invoice XML at a time that you give: see `SignAt`.

Throws `FatooraException` when the certificate is not valid then, or as `SignXml`.
