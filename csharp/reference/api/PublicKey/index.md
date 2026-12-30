[All types](https://docs.fatoority.com/csharp/reference/api/)

# PublicKey

Source: https://docs.fatoority.com/csharp/reference/api/PublicKey/

A secp256k1 public key, from a certificate or for a key held in an HSM or KMS.

```csharp
public class PublicKey : IDisposable
```

## Create

### `FromSpkiDer`

```csharp
static PublicKey FromSpkiDer(byte[] der)
```

DER `SubjectPublicKeyInfo`, as returned by AWS KMS.

### `FromSpkiPem`

```csharp
static PublicKey FromSpkiPem(string pem)
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `FromSec1`

```csharp
static PublicKey FromSec1(byte[] point)
```

SEC1 point, uncompressed (65 bytes) or compressed (33 bytes).

## Methods

### `ToSpkiDer`

```csharp
Bytes ToSpkiDer()
```

DER `SubjectPublicKeyInfo`. Two keys are the same when these bytes are.

### `ToSpkiPem`

```csharp
string ToSpkiPem()
```

PEM `SubjectPublicKeyInfo` (`BEGIN PUBLIC KEY`).

### `ToSec1`

```csharp
Bytes ToSec1()
```

Uncompressed SEC1 point: the byte 4, then X and Y (65 bytes).

### `Dispose`

```csharp
void Dispose()
```

Release the native object. Safe to call twice; `using` calls it for you.
