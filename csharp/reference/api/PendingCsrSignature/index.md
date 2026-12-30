[All types](https://docs.fatoority.com/csharp/reference/api/)

# PendingCsrSignature

Source: https://docs.fatoority.com/csharp/reference/api/PendingCsrSignature/

A certificate request waiting for an external signature.

```csharp
public class PendingCsrSignature : IDisposable
```

## Methods

### `Prehash`

```csharp
byte[] Prehash()
```

The exact 32 bytes to sign with ECDSA secp256k1. Do not hash them again.

### `FinishDer`

```csharp
Csr FinishDer(byte[] signature)
```

Finish with a DER ECDSA signature. Consumes the pending signature, even on failure.

### `FinishRaw`

```csharp
Csr FinishRaw(byte[] signature)
```

Finish with a raw 64-byte `r ‖ s` signature. Consumes the pending signature, even on failure.

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
