[All types](https://docs.fatoority.com/csharp/reference/api/)

# SigningKey

Source: https://docs.fatoority.com/csharp/reference/api/SigningKey/

A secp256k1 private key.

```csharp
public class SigningKey : IDisposable
```

## Create

### `Generate`

```csharp
static SigningKey Generate()
```

### `FromPem`

```csharp
static SigningKey FromPem(string pem)
```

### `FromDer`

```csharp
static SigningKey FromDer(byte[] der)
```

## Methods

### `ToPem`

```csharp
string ToPem()
```

### `ToDer`

```csharp
Bytes ToDer()
```

### `PublicKey`

```csharp
PublicKey PublicKey()
```

The public key of this private key. It is not secret. Compare it with the public key of a certificate request or of a certificate to see that they belong to this key: two keys are the same when their DER bytes are.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
