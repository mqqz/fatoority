[All types](https://docs.fatoority.com/csharp/reference/api/)

# PendingXmlSignature

Source: https://docs.fatoority.com/csharp/reference/api/PendingXmlSignature/

Invoice XML waiting for an external signature.

```csharp
public class PendingXmlSignature : IDisposable
```

## Methods

### `Prehash`

```csharp
byte[] Prehash()
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `FinishDer`

```csharp
string FinishDer(byte[] signature)
```

Finish with a DER ECDSA signature and return the signed XML. Consumes the pending signature.

### `FinishRaw`

```csharp
string FinishRaw(byte[] signature)
```

Finish with a raw 64-byte `r ‖ s` signature and return the signed XML. Consumes the pending signature.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
